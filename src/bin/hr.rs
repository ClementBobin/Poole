use anyhow::{bail, Context, Result};
use clap::{Parser, Subcommand};
use poole::system::{desktop, shell};
use poole::{auth, backend::Client, config, types::{insert, Item, Profile}};
use std::{fs, io::Write, process::Command};

#[derive(Parser)]
#[command(name = "poole", about = "Report and follow GitHub issues across organisations")]
struct Cli {
    /// Profile slug (default: the active one, or $POOLE_PROFILE)
    #[arg(short, long, global = true)]
    profile: Option<String>,
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    Login,
    /// Manage profiles: an organisation plus its OAuth client ID
    Profile { #[command(subcommand)] cmd: ProfileCmd },
    Repos,
    /// Create an issue from the repo's templates
    Report {
        repo: String,
        #[arg(short = 't', long = "type")] kind: Option<String>,
        /// Extra command whose output is attached (repeatable)
        #[arg(long = "cmd")] extra: Vec<String>,
    },
    List { repo: Option<String>, #[arg(long)] mine: bool },
    View { repo: String, number: u64 },
    Follow { repo: String, number: u64 },
    Unfollow { repo: String, number: u64 },
    Discussions,
    Discussion { repo: String, number: u64 },
    Check {
        #[arg(long)] notify: bool,
        /// Check every logged-in profile
        #[arg(long)] all: bool,
    },
}

#[derive(Subcommand)]
enum ProfileCmd {
    List,
    /// Apps you can install with your own client ID
    Market,
    Add {
        slug: String,
        /// Start from a market entry
        #[arg(long)] from: Option<String>,
        #[arg(long)] org: Option<String>,
        #[arg(long)] client_id: Option<String>,
    },
    Use { slug: String },
    Remove { slug: String },
}

fn ask(q: &str) -> Result<String> {
    print!("{q} ");
    std::io::stdout().flush()?;
    let mut a = String::new();
    std::io::stdin().read_line(&mut a)?;
    Ok(a.trim().into())
}
fn yes(q: &str) -> Result<bool> { Ok(ask(&format!("{q} [y/N]"))?.eq_ignore_ascii_case("y")) }
fn show(items: Vec<Item>) {
    for i in items { println!("{}#{}  {}  ({})", i.repo, i.number, i.title, i.updated) }
}

fn profile(cmd: ProfileCmd) -> Result<()> {
    match cmd {
        ProfileCmd::List => {
            let active = config::resolve(None).ok().map(|p| p.slug);
            for p in config::profiles() {
                println!("{} {}  {}{}", if active.as_ref() == Some(&p.slug) { "*" } else { " " }, p.slug, p.org, if p.builtin { "  (built in)" } else { "" })
            }
        }
        ProfileCmd::Market => for p in config::market() { println!("{}  {}  {}", p.slug, p.org, p.label) },
        ProfileCmd::Add { slug, from, org, client_id } => {
            let base = match from {
                Some(f) => Some(config::market().into_iter().find(|p| p.slug == f).context("not in the market, see `poole profile market`")?),
                None => None,
            };
            let org = org.or(base.as_ref().map(|b| b.org.clone())).context("--org or --from is required")?;
            let client_id = match client_id.or(base.as_ref().map(|b| b.client_id.clone()).filter(|c| !c.is_empty())) {
                Some(c) => c,
                None => ask("OAuth client ID:")?,
            };
            let label = base.map(|b| b.label).unwrap_or(org.clone());
            config::add_profile(&Profile { slug: slug.clone(), label, org, client_id, builtin: false })?;
            println!("Added `{slug}`. Next: poole login -p {slug}");
        }
        ProfileCmd::Use { slug } => config::set_active(&slug)?,
        ProfileCmd::Remove { slug } => config::remove_profile(&slug)?,
    }
    Ok(())
}

fn check_all(notify: bool) -> Result<()> {
    for p in config::profiles() {
        let Ok(gh) = Client::load(&p) else { continue };
        for n in gh.check()? {
            let line = format!("[{}] {n}", p.slug);
            println!("{line}");
            if notify { desktop::notify(&line) }
        }
    }
    Ok(())
}

fn report(gh: Client, repo: String, kind: Option<String>, extra: Vec<String>) -> Result<()> {
    let mut all = gh.templates(&repo)?;
    let idx = match kind {
        Some(k) => all.iter().position(|t| t.name.to_lowercase().contains(&k.to_lowercase())).context("no such type")?,
        None => {
            for (i, t) in all.iter().enumerate() { println!("{}. {}", i + 1, t.name) }
            ask("Type number:")?.parse::<usize>()?.checked_sub(1).filter(|i| *i < all.len()).context("bad number")?
        }
    };
    let t = all.swap_remove(idx);
    let title = format!("{}{}", t.title, ask(&format!("Title: {}", t.title))?);
    let mut body = t.body.clone();
    for c in t.commands() {
        if yes(&format!("Run `{c}`?"))? { body = insert(&body, &c, &shell::run(&c)) }
    }
    for c in extra {
        if yes(&format!("Run `{c}`?"))? { body += &format!("\n\n<details><summary>{c}</summary>\n\n```\n{}\n```\n</details>", shell::run(&c)) }
    }
    let draft = config::dir()?.join("draft.md");
    fs::write(&draft, body)?;
    let editor = std::env::var("EDITOR").unwrap_or("nano".into());
    let mut parts = editor.split_whitespace();
    let ok = Command::new(parts.next().context("empty EDITOR")?).args(parts).arg(&draft).status()?.success();
    if !ok { bail!("editor failed, draft kept at {}", draft.display()) }
    if yes("Check logs for private data. Submit publicly?")? {
        println!("{}", gh.create(&repo, &title, &fs::read_to_string(&draft)?, &t.labels)?);
    } else {
        println!("Draft kept at {}", draft.display());
    }
    Ok(())
}

fn main() -> Result<()> {
    let Cli { profile: slug, cmd } = Cli::parse();
    match cmd {
        Cmd::Profile { cmd } => return profile(cmd),
        Cmd::Check { notify, all: true } => return check_all(notify),
        _ => {}
    }
    let p = config::resolve(slug)?;
    if let Cmd::Login = cmd {
        let d = auth::login_start(&p)?;
        println!("[{}] Open {} and enter {}", p.slug, d.url, d.code);
        auth::login_wait(&d)?;
        println!("Logged in.");
        return Ok(());
    }
    let gh = Client::load(&p)?;
    match cmd {
        Cmd::Login | Cmd::Profile { .. } => {}
        Cmd::Repos => println!("{}", gh.repos()?.join("\n")),
        Cmd::Report { repo, kind, extra } => report(gh, repo, kind, extra)?,
        Cmd::List { repo, mine } => {
            let mut q = String::from("is:open");
            if let Some(r) = repo { q += &format!(" repo:{}/{r}", gh.org()) }
            if mine { q += " author:@me" }
            show(gh.issues(&q)?)
        }
        Cmd::View { repo, number } => println!("{}", gh.view(&repo, number)?),
        Cmd::Follow { repo, number } => gh.follow(&repo, number, true)?,
        Cmd::Unfollow { repo, number } => gh.follow(&repo, number, false)?,
        Cmd::Discussions => show(gh.discussions()?),
        Cmd::Discussion { repo, number } => println!("{}", gh.discussion(&repo, number)?),
        Cmd::Check { notify, .. } => {
            for n in gh.check()? {
                println!("{n}");
                if notify { desktop::notify(&n) }
            }
        }
    }
    Ok(())
}
