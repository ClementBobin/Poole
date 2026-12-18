use anyhow::{bail, Context, Result};
use clap::{Parser, Subcommand};
use hydereport::system::{desktop, shell};
use hydereport::{auth, backend::Client, config, types::{insert, Item}, ORG};
use std::{fs, io::Write, process::Command};

#[derive(Parser)]
#[command(name = "hr", about = "Report and follow Hydenix issues")]
struct Cli { #[command(subcommand)] cmd: Cmd }

#[derive(Subcommand)]
enum Cmd {
    Login,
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
    Check { #[arg(long)] notify: bool },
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
    let cmd = Cli::parse().cmd;
    if let Cmd::Login = cmd {
        let d = auth::login_start()?;
        println!("Open {} and enter {}", d.url, d.code);
        auth::login_wait(&d)?;
        println!("Logged in.");
        return Ok(());
    }
    let gh = Client::load()?;
    match cmd {
        Cmd::Login => {}
        Cmd::Repos => println!("{}", gh.repos()?.join("\n")),
        Cmd::Report { repo, kind, extra } => report(gh, repo, kind, extra)?,
        Cmd::List { repo, mine } => {
            let mut q = String::from("is:open");
            if let Some(r) = repo { q += &format!(" repo:{ORG}/{r}") }
            if mine { q += " author:@me" }
            show(gh.issues(&q)?)
        }
        Cmd::View { repo, number } => println!("{}", gh.view(&repo, number)?),
        Cmd::Follow { repo, number } => gh.follow(&repo, number, true)?,
        Cmd::Unfollow { repo, number } => gh.follow(&repo, number, false)?,
        Cmd::Discussions => show(gh.discussions()?),
        Cmd::Discussion { repo, number } => println!("{}", gh.discussion(&repo, number)?),
        Cmd::Check { notify } => {
            for n in gh.check()? {
                println!("{n}");
                if notify { desktop::notify(&n) }
            }
        }
    }
    Ok(())
}
