use anyhow::{bail, Context, Result};
use serde_json::{json, Value};
use std::{collections::BTreeMap, fs, io::Write, os::unix::fs::OpenOptionsExt, path::PathBuf, process::{Command, Stdio}, thread, time::Duration};

pub const ORG: &str = "Hydenix";
const API: &str = "https://api.github.com";

#[derive(Clone)]
pub struct Client { http: reqwest::blocking::Client, token: String }
#[derive(Clone)]
pub struct Template { pub name: String, pub title: String, pub body: String, pub labels: Vec<String> }
pub struct Item { pub repo: String, pub number: u64, pub title: String, pub updated: String, pub url: String }
pub struct Device { pub code: String, pub url: String, device: String, interval: u64 }

pub fn dir() -> Result<PathBuf> {
    let d = dirs::config_dir().context("no config dir")?.join("hydereport");
    fs::create_dir_all(&d)?;
    Ok(d)
}
fn s(v: &Value) -> String { v.as_str().unwrap_or_default().to_string() }
fn http() -> Result<reqwest::blocking::Client> {
    Ok(reqwest::blocking::Client::builder().user_agent("hydereport").timeout(Duration::from_secs(30)).build()?)
}
fn client_id() -> Result<String> {
    std::env::var("HYDEREPORT_CLIENT_ID").ok()
        .or(option_env!("HYDEREPORT_CLIENT_ID").map(String::from))
        .context("set HYDEREPORT_CLIENT_ID to your OAuth app client ID")
}
fn oauth(url: &str, form: &[(&str, &str)]) -> Result<Value> {
    Ok(http()?.post(url).header("Accept", "application/json").form(form).send()?.json()?)
}
pub fn login_start() -> Result<Device> {
    let id = client_id()?;
    let v = oauth("https://github.com/login/device/code", &[("client_id", &id), ("scope", "public_repo")])?;
    if v["device_code"].is_null() { bail!("login failed: {v}") }
    Ok(Device { code: s(&v["user_code"]), url: s(&v["verification_uri"]), device: s(&v["device_code"]), interval: v["interval"].as_u64().unwrap_or(5) })
}
pub fn login_wait(d: &Device) -> Result<Client> {
    let (id, mut wait) = (client_id()?, d.interval);
    loop {
        thread::sleep(Duration::from_secs(wait));
        let v = oauth("https://github.com/login/oauth/access_token", &[("client_id", &id), ("device_code", &d.device), ("grant_type", "urn:ietf:params:oauth:grant-type:device_code")])?;
        if let Some(token) = v["access_token"].as_str() {
            let mut f = fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(dir()?.join("token"))?;
            f.write_all(token.as_bytes())?;
            return Ok(Client { http: http()?, token: token.into() });
        }
        match v["error"].as_str() {
            Some("authorization_pending") => {}
            Some("slow_down") => wait += 5,
            e => bail!("login failed: {}", e.unwrap_or("unknown")),
        }
    }
}

impl Client {
    pub fn load() -> Result<Self> {
        let token = fs::read_to_string(dir()?.join("token")).context("not logged in, run `hr login`")?;
        Ok(Self { http: http()?, token: token.trim().into() })
    }
    fn send(&self, r: reqwest::blocking::RequestBuilder) -> Result<Value> {
        let r = r.bearer_auth(&self.token).header("Accept", "application/vnd.github+json").send()?;
        let status = r.status();
        let v: Value = r.json().unwrap_or_default();
        if !status.is_success() { bail!("GitHub {status}: {}", s(&v["message"])) }
        Ok(v)
    }
    fn get(&self, path: &str) -> Result<Value> { self.send(self.http.get(format!("{API}{path}"))) }
    fn post(&self, path: &str, body: Value) -> Result<Value> { self.send(self.http.post(format!("{API}{path}")).json(&body)) }
    fn graphql(&self, query: String) -> Result<Value> {
        let v = self.post("/graphql", json!({ "query": query }))?;
        if let Some(e) = v["errors"][0]["message"].as_str() { bail!("GitHub: {e}") }
        Ok(v["data"].clone())
    }
    pub fn repos(&self) -> Result<Vec<String>> {
        let v = self.get(&format!("/orgs/{ORG}/repos?per_page=100"))?;
        Ok(v.as_array().into_iter().flatten().filter(|r| r["archived"] != true).map(|r| s(&r["name"])).collect())
    }
    /// Repo templates first, then the org-wide ones in the .github repo.
    pub fn templates(&self, repo: &str) -> Result<Vec<Template>> {
        let files = self.get(&format!("/repos/{ORG}/{repo}/contents/.github/ISSUE_TEMPLATE"))
            .or_else(|_| self.get(&format!("/repos/{ORG}/.github/contents/.github/ISSUE_TEMPLATE")))
            .unwrap_or_default();
        let mut out = vec![];
        for f in files.as_array().into_iter().flatten() {
            if !s(&f["name"]).ends_with(".md") { continue }
            let raw = self.http.get(s(&f["download_url"])).send()?.error_for_status()?.text()?;
            out.push(parse(&s(&f["name"]), &raw));
        }
        if out.is_empty() { out.push(parse("Blank", "")) }
        Ok(out)
    }
    pub fn create(&self, repo: &str, title: &str, body: &str, labels: &[String]) -> Result<String> {
        let v = self.post(&format!("/repos/{ORG}/{repo}/issues"), json!({ "title": title, "body": body, "labels": labels }))?;
        Ok(s(&v["html_url"]))
    }
    pub fn issues(&self, extra: &str) -> Result<Vec<Item>> {
        let q = format!("org:{ORG} is:issue {extra}");
        let v = self.send(self.http.get(format!("{API}/search/issues")).query(&[("q", q.as_str()), ("per_page", "50")]))?;
        Ok(v["items"].as_array().into_iter().flatten().map(|i| Item {
            repo: s(&i["repository_url"]).rsplit('/').next().unwrap_or_default().into(),
            number: i["number"].as_u64().unwrap_or(0), title: s(&i["title"]), updated: s(&i["updated_at"]), url: s(&i["html_url"]),
        }).collect())
    }
    pub fn view(&self, repo: &str, n: u64) -> Result<String> {
        let i = self.get(&format!("/repos/{ORG}/{repo}/issues/{n}"))?;
        let c = self.get(&format!("/repos/{ORG}/{repo}/issues/{n}/comments?per_page=100"))?;
        let mut out = format!("#{n} {} [{}]\n{}\n\n{}\n", s(&i["title"]), s(&i["state"]), s(&i["html_url"]), s(&i["body"]));
        for c in c.as_array().into_iter().flatten() { out += &format!("\n--- {}\n{}\n", s(&c["user"]["login"]), s(&c["body"])) }
        Ok(out)
    }
    pub fn discussions(&self) -> Result<Vec<Item>> {
        let v = self.graphql(format!(r#"{{ search(query: "org:{ORG} sort:updated-desc", type: DISCUSSION, first: 30) {{ nodes {{ ... on Discussion {{ number title url updatedAt repository {{ name }} }} }} }} }}"#))?;
        Ok(v["search"]["nodes"].as_array().into_iter().flatten().map(|d| Item {
            repo: s(&d["repository"]["name"]), number: d["number"].as_u64().unwrap_or(0), title: s(&d["title"]), updated: s(&d["updatedAt"]), url: s(&d["url"]),
        }).collect())
    }
    pub fn discussion(&self, repo: &str, n: u64) -> Result<String> {
        let repo = json!(repo);
        let v = self.graphql(format!(r#"{{ repository(owner: "{ORG}", name: {repo}) {{ discussion(number: {n}) {{ title url body comments(first: 50) {{ nodes {{ author {{ login }} body }} }} }} }} }}"#))?;
        let d = &v["repository"]["discussion"];
        let mut out = format!("{}\n{}\n\n{}\n", s(&d["title"]), s(&d["url"]), s(&d["body"]));
        for c in d["comments"]["nodes"].as_array().into_iter().flatten() { out += &format!("\n--- {}\n{}\n", s(&c["author"]["login"]), s(&c["body"])) }
        Ok(out)
    }
    pub fn follow(&self, repo: &str, n: u64, on: bool) -> Result<()> {
        let mut st = state()?;
        let key = format!("issue:{repo}#{n}");
        if on { st.insert(key, s(&self.get(&format!("/repos/{ORG}/{repo}/issues/{n}"))?["updated_at"])); } else { st.remove(&key); }
        save(&st)
    }
    /// New releases, followed issues that changed, discussion activity.
    pub fn check(&self) -> Result<Vec<String>> {
        let (mut st, mut news) = (state()?, vec![]);
        let first = !st.keys().any(|k| k.starts_with("disc:"));
        for repo in self.repos()? {
            let Ok(r) = self.get(&format!("/repos/{ORG}/{repo}/releases/latest")) else { continue };
            let tag = s(&r["tag_name"]);
            if st.insert(format!("rel:{repo}"), tag.clone()).as_ref() != Some(&tag) {
                news.push(format!("Release {repo} {tag}: {}", s(&r["html_url"])));
            }
        }
        let followed: Vec<String> = st.keys().filter_map(|k| k.strip_prefix("issue:").map(String::from)).collect();
        for key in followed {
            let Some((repo, n)) = key.split_once('#') else { continue };
            let i = self.get(&format!("/repos/{ORG}/{repo}/issues/{n}"))?;
            let at = s(&i["updated_at"]);
            if st.insert(format!("issue:{key}"), at.clone()).as_ref() != Some(&at) {
                news.push(format!("Updated {key}: {}", s(&i["html_url"])));
            }
        }
        for d in self.discussions()? {
            let old = st.insert(format!("disc:{}#{}", d.repo, d.number), d.updated.clone());
            if !first && old.as_ref() != Some(&d.updated) { news.push(format!("Discussion {}: {} {}", d.repo, d.title, d.url)) }
        }
        save(&st)?;
        Ok(news)
    }
}

fn state() -> Result<BTreeMap<String, String>> {
    Ok(fs::read_to_string(dir()?.join("state.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default())
}
fn save(st: &BTreeMap<String, String>) -> Result<()> { Ok(fs::write(dir()?.join("state.json"), serde_json::to_string(st)?)?) }

fn parse(file: &str, raw: &str) -> Template {
    let raw = raw.replace("\r\n", "\n");
    let (meta, body) = raw.strip_prefix("---\n").and_then(|r| r.split_once("\n---\n")).unwrap_or(("", raw.as_str()));
    let field = |k: &str| meta.lines().find_map(|l| l.strip_prefix(k)?.strip_prefix(':'))
        .map(|v| v.trim().trim_matches(['\'', '"']).to_string()).unwrap_or_default();
    let name = Some(field("name")).filter(|n| !n.is_empty()).unwrap_or(file.into());
    let labels = field("labels").split(',').map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect();
    Template { name, title: field("title"), labels, body: body.into() }
}
fn command(line: &str) -> Option<&str> {
    let c = line.split(" #").next()?.trim();
    (!c.is_empty() && !c.starts_with('#')).then_some(c)
}
/// Commands found in the ```bash blocks of a template.
pub fn commands(body: &str) -> Vec<String> {
    let (mut inside, mut out) = (false, vec![]);
    for l in body.lines() {
        if l.trim().starts_with("```") { inside = !inside && l.trim() == "```bash"; }
        else if inside { out.extend(command(l).map(String::from)) }
    }
    out
}
/// Replaces the line holding `cmd` with the command and its output.
pub fn insert(body: &str, cmd: &str, output: &str) -> String {
    let mut done = false;
    body.lines().map(|l| {
        if !done && command(l) == Some(cmd) { done = true; format!("$ {cmd}\n{output}") } else { l.into() }
    }).collect::<Vec<_>>().join("\n")
}
/// Runs through bash and keeps the last 100 lines (issue bodies are size limited).
pub fn run(cmd: &str) -> String {
    let text = match Command::new("bash").args(["-c", cmd]).stdin(Stdio::null()).output() {
        Ok(o) => format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr)),
        Err(e) => e.to_string(),
    };
    let lines: Vec<&str> = text.lines().collect();
    let tail = lines[lines.len().saturating_sub(100)..].join("\n");
    tail.chars().take(15_000).collect()
}
