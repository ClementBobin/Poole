//! Files under ~/.config/hydereport: the OAuth token and the follow/seen state.
use anyhow::{Context, Result};
use std::{collections::BTreeMap, fs, io::Write, os::unix::fs::OpenOptionsExt, path::PathBuf};

pub type State = BTreeMap<String, String>;

pub fn dir() -> Result<PathBuf> {
    let d = dirs::config_dir().context("no config dir")?.join("hydereport");
    fs::create_dir_all(&d)?;
    Ok(d)
}
pub fn load_token() -> Result<String> {
    fs::read_to_string(dir()?.join("token")).map(|t| t.trim().into()).context("not logged in, run `hr login`")
}
pub fn save_token(token: &str) -> Result<()> {
    let mut f = fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(dir()?.join("token"))?;
    Ok(f.write_all(token.as_bytes())?)
}
pub fn load_state() -> State {
    dir().ok().and_then(|d| fs::read_to_string(d.join("state.json")).ok()).and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}
pub fn save_state(st: &State) -> Result<()> { Ok(fs::write(dir()?.join("state.json"), serde_json::to_string(st)?)?) }
