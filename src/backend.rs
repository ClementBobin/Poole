//! GitHub client for one profile: REST for issues and releases, GraphQL for discussions.
use crate::types::{Item, Profile, Template};
use crate::config;
use anyhow::{bail, Result};
use serde_json::{json, Value};
use std::time::Duration;

const API: &str = "https://api.github.com";

#[derive(Clone)]
pub struct Client { http: reqwest::blocking::Client, token: String, slug: String, org: String }
impl std::fmt::Debug for Client {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { f.write_str("Client") }
}

pub(crate) fn s(v: &Value) -> String { v.as_str().unwrap_or_default().to_string() }
pub(crate) fn http() -> Result<reqwest::blocking::Client> {
    Ok(reqwest::blocking::Client::builder().user_agent("poole").timeout(Duration::from_secs(30)).build()?)
}

impl Client {
    pub fn new(p: &Profile, token: &str) -> Result<Self> {
        Ok(Self { http: http()?, token: token.into(), slug: p.slug.clone(), org: p.org.clone() })
    }
    pub fn load(p: &Profile) -> Result<Self> { Self::new(p, &config::load_token(&p.slug)?) }
    pub fn org(&self) -> &str { &self.org }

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
        let org = &self.org;
        let v = self.get(&format!("/orgs/{org}/repos?per_page=100"))?;
        Ok(v.as_array().into_iter().flatten().filter(|r| r["archived"] != true).map(|r| s(&r["name"])).collect())
    }
    /// Repo templates first, then the org-wide ones in the .github repo.
    pub fn templates(&self, repo: &str) -> Result<Vec<Template>> {
        let org = &self.org;
        let files = self.get(&format!("/repos/{org}/{repo}/contents/.github/ISSUE_TEMPLATE"))
            .or_else(|_| self.get(&format!("/repos/{org}/.github/contents/.github/ISSUE_TEMPLATE")))
            .unwrap_or_default();
        let mut out = vec![];
        for f in files.as_array().into_iter().flatten() {
            if !s(&f["name"]).ends_with(".md") { continue }
            let raw = self.http.get(s(&f["download_url"])).send()?.error_for_status()?.text()?;
            out.push(Template::parse(&s(&f["name"]), &raw));
        }
        if out.is_empty() { out.push(Template::parse("Blank", "")) }
        Ok(out)
    }
    pub fn create(&self, repo: &str, title: &str, body: &str, labels: &[String]) -> Result<String> {
        let org = &self.org;
        let v = self.post(&format!("/repos/{org}/{repo}/issues"), json!({ "title": title, "body": body, "labels": labels }))?;
        Ok(s(&v["html_url"]))
    }
    pub fn issues(&self, extra: &str) -> Result<Vec<Item>> {
        let q = format!("org:{} is:issue {extra}", self.org);
        let v = self.send(self.http.get(format!("{API}/search/issues")).query(&[("q", q.as_str()), ("per_page", "50")]))?;
        Ok(v["items"].as_array().into_iter().flatten().map(|i| Item {
            repo: s(&i["repository_url"]).rsplit('/').next().unwrap_or_default().into(),
            number: i["number"].as_u64().unwrap_or(0), title: s(&i["title"]), updated: s(&i["updated_at"]), url: s(&i["html_url"]),
        }).collect())
    }
    pub fn view(&self, repo: &str, n: u64) -> Result<String> {
        let org = &self.org;
        let i = self.get(&format!("/repos/{org}/{repo}/issues/{n}"))?;
        let c = self.get(&format!("/repos/{org}/{repo}/issues/{n}/comments?per_page=100"))?;
        let mut out = format!("#{n} {} [{}]\n{}\n\n{}\n", s(&i["title"]), s(&i["state"]), s(&i["html_url"]), s(&i["body"]));
        for c in c.as_array().into_iter().flatten() { out += &format!("\n--- {}\n{}\n", s(&c["user"]["login"]), s(&c["body"])) }
        Ok(out)
    }
    pub fn discussions(&self) -> Result<Vec<Item>> {
        let org = &self.org;
        let v = self.graphql(format!(r#"{{ search(query: "org:{org} sort:updated-desc", type: DISCUSSION, first: 30) {{ nodes {{ ... on Discussion {{ number title url updatedAt repository {{ name }} }} }} }} }}"#))?;
        Ok(v["search"]["nodes"].as_array().into_iter().flatten().map(|d| Item {
            repo: s(&d["repository"]["name"]), number: d["number"].as_u64().unwrap_or(0), title: s(&d["title"]), updated: s(&d["updatedAt"]), url: s(&d["url"]),
        }).collect())
    }
    pub fn discussion(&self, repo: &str, n: u64) -> Result<String> {
        let (org, repo) = (&self.org, json!(repo));
        let v = self.graphql(format!(r#"{{ repository(owner: "{org}", name: {repo}) {{ discussion(number: {n}) {{ title url body comments(first: 50) {{ nodes {{ author {{ login }} body }} }} }} }} }}"#))?;
        let d = &v["repository"]["discussion"];
        let mut out = format!("{}\n{}\n\n{}\n", s(&d["title"]), s(&d["url"]), s(&d["body"]));
        for c in d["comments"]["nodes"].as_array().into_iter().flatten() { out += &format!("\n--- {}\n{}\n", s(&c["author"]["login"]), s(&c["body"])) }
        Ok(out)
    }
    pub fn follow(&self, repo: &str, n: u64, on: bool) -> Result<()> {
        let org = &self.org;
        let mut st = config::load_state(&self.slug);
        let key = format!("issue:{repo}#{n}");
        if on { st.insert(key, s(&self.get(&format!("/repos/{org}/{repo}/issues/{n}"))?["updated_at"])); } else { st.remove(&key); }
        config::save_state(&self.slug, &st)
    }
    /// New releases, followed issues that changed, discussion activity.
    pub fn check(&self) -> Result<Vec<String>> {
        let org = &self.org;
        let (mut st, mut news) = (config::load_state(&self.slug), vec![]);
        let first = !st.keys().any(|k| k.starts_with("disc:"));
        for repo in self.repos()? {
            let Ok(r) = self.get(&format!("/repos/{org}/{repo}/releases/latest")) else { continue };
            let tag = s(&r["tag_name"]);
            if st.insert(format!("rel:{repo}"), tag.clone()).as_ref() != Some(&tag) {
                news.push(format!("Release {repo} {tag}: {}", s(&r["html_url"])));
            }
        }
        let followed: Vec<String> = st.keys().filter_map(|k| k.strip_prefix("issue:").map(String::from)).collect();
        for key in followed {
            let Some((repo, n)) = key.split_once('#') else { continue };
            let i = self.get(&format!("/repos/{org}/{repo}/issues/{n}"))?;
            let at = s(&i["updated_at"]);
            if st.insert(format!("issue:{key}"), at.clone()).as_ref() != Some(&at) {
                news.push(format!("Updated {key}: {}", s(&i["html_url"])));
            }
        }
        for d in self.discussions()? {
            let old = st.insert(format!("disc:{}#{}", d.repo, d.number), d.updated.clone());
            if !first && old.as_ref() != Some(&d.updated) { news.push(format!("Discussion {}: {} {}", d.repo, d.title, d.url)) }
        }
        config::save_state(&self.slug, &st)?;
        Ok(news)
    }
}
