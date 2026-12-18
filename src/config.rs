//! Files under ~/.config/poole: profiles, one token per profile, follow/seen state per profile.
use crate::types::Profile;
use anyhow::{bail, Context, Result};
use serde_json::{json, Value};
use std::{collections::BTreeMap, fs, io::Write, os::unix::fs::OpenOptionsExt, path::PathBuf};

pub type State = BTreeMap<String, String>;
/// Built-in profiles and the market, edit presets.json to change them.
const PRESETS: &str = include_str!("../presets.json");

pub fn dir() -> Result<PathBuf> {
    let d = dirs::config_dir().context("no config dir")?.join("poole");
    fs::create_dir_all(&d)?;
    Ok(d)
}
pub fn valid_slug(s: &str) -> bool {
    !s.is_empty() && s.len() <= 32 && s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

// ---- profiles
fn parse(v: &Value) -> Option<Profile> {
    let g = |k: &str| v[k].as_str().unwrap_or_default().to_string();
    let p = Profile { slug: g("slug"), label: g("label"), org: g("org"), client_id: g("client_id"), builtin: v["builtin"] == true };
    (!p.slug.is_empty() && !p.org.is_empty()).then_some(p)
}
fn presets() -> Vec<Profile> {
    serde_json::from_str::<Vec<Value>>(PRESETS).unwrap_or_default().iter().filter_map(parse).collect()
}
fn store() -> Value {
    dir().ok().and_then(|d| fs::read_to_string(d.join("profiles.json")).ok()).and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(json!({}))
}
fn save_store(v: &Value) -> Result<()> { Ok(fs::write(dir()?.join("profiles.json"), serde_json::to_string_pretty(v)?)?) }

/// Apps that can be installed with your own client ID.
pub fn market() -> Vec<Profile> { presets().into_iter().filter(|p| !p.builtin).collect() }

/// Built-in profiles first, then the ones you added.
pub fn profiles() -> Vec<Profile> {
    let fallback = std::env::var("POOLE_CLIENT_ID").ok().or(option_env!("POOLE_CLIENT_ID").map(String::from)).unwrap_or_default();
    let mut out: Vec<Profile> = presets().into_iter().filter(|p| p.builtin)
        .map(|mut p| { if p.client_id.is_empty() { p.client_id = fallback.clone() } p }).collect();
    for (slug, v) in store()["profiles"].as_object().into_iter().flatten() {
        let mut v = v.clone();
        v["slug"] = json!(slug);
        if let Some(p) = parse(&v) { out.retain(|o| o.slug != p.slug); out.push(p) }
    }
    out
}
pub fn add_profile(p: &Profile) -> Result<()> {
    if !valid_slug(&p.slug) { bail!("slug must be 1-32 characters: a-z, 0-9 and -") }
    if p.org.is_empty() || !p.org.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') { bail!("invalid organisation name") }
    if p.client_id.is_empty() { bail!("an OAuth client ID is required") }
    if profiles().iter().any(|x| x.builtin && x.slug == p.slug) { bail!("`{}` is a built-in profile", p.slug) }
    let mut s = store();
    s["profiles"][&p.slug] = json!({ "label": p.label, "org": p.org, "client_id": p.client_id });
    save_store(&s)
}
pub fn remove_profile(slug: &str) -> Result<()> {
    let mut s = store();
    if let Some(m) = s["profiles"].as_object_mut() { m.remove(slug); }
    if s["active"] == slug { s["active"] = Value::Null }
    save_store(&s)?;
    let _ = fs::remove_file(token_path(slug)?);
    let _ = fs::remove_file(dir()?.join(format!("state-{slug}.json")));
    Ok(())
}
pub fn active() -> Option<String> { store()["active"].as_str().map(String::from) }
pub fn set_active(slug: &str) -> Result<()> {
    if !profiles().iter().any(|p| p.slug == slug) { bail!("unknown profile `{slug}`") }
    let mut s = store();
    s["active"] = json!(slug);
    save_store(&s)
}
/// `--profile`, then $POOLE_PROFILE, then the active one, then the first available.
pub fn resolve(slug: Option<String>) -> Result<Profile> {
    let all = profiles();
    match slug.or_else(|| std::env::var("POOLE_PROFILE").ok()).or_else(active) {
        Some(w) => all.into_iter().find(|p| p.slug == w).with_context(|| format!("unknown profile `{w}`")),
        None => all.into_iter().next().context("no profile yet: run `poole profile add <slug> --org <org> --client-id <id>`"),
    }
}

// ---- tokens and state, one per profile
fn token_path(slug: &str) -> Result<PathBuf> {
    if !valid_slug(slug) { bail!("bad profile slug") }
    let d = dir()?.join("tokens");
    fs::create_dir_all(&d)?;
    Ok(d.join(slug))
}
pub fn load_token(slug: &str) -> Result<String> {
    fs::read_to_string(token_path(slug)?).map(|t| t.trim().into()).with_context(|| format!("not logged in to `{slug}`, run `poole login -p {slug}`"))
}
pub fn save_token(slug: &str, token: &str) -> Result<()> {
    let mut f = fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(token_path(slug)?)?;
    Ok(f.write_all(token.as_bytes())?)
}
pub fn load_state(slug: &str) -> State {
    dir().ok().and_then(|d| fs::read_to_string(d.join(format!("state-{slug}.json"))).ok()).and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}
pub fn save_state(slug: &str, st: &State) -> Result<()> { Ok(fs::write(dir()?.join(format!("state-{slug}.json")), serde_json::to_string(st)?)?) }
