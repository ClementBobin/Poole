//! GitHub OAuth device flow: no token to paste, only a code to enter in the browser.
use crate::backend::{http, s, Client};
use crate::{config, types::Profile};
use anyhow::{bail, Result};
use serde_json::Value;
use std::{thread, time::Duration};

#[derive(Clone)]
pub struct Device { pub code: String, pub url: String, pub profile: Profile, device: String, interval: u64 }
impl std::fmt::Debug for Device {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { f.write_str("Device") }
}

fn oauth(url: &str, form: &[(&str, &str)]) -> Result<Value> {
    Ok(http()?.post(url).header("Accept", "application/json").form(form).send()?.json()?)
}
pub fn login_start(p: &Profile) -> Result<Device> {
    if p.client_id.is_empty() { bail!("profile `{}` has no OAuth client ID", p.slug) }
    let v = oauth("https://github.com/login/device/code", &[("client_id", &p.client_id), ("scope", "public_repo")])?;
    if v["device_code"].is_null() { bail!("login failed: {v}") }
    Ok(Device { code: s(&v["user_code"]), url: s(&v["verification_uri"]), profile: p.clone(), device: s(&v["device_code"]), interval: v["interval"].as_u64().unwrap_or(5) })
}
pub fn login_wait(d: &Device) -> Result<Client> {
    let mut wait = d.interval;
    loop {
        thread::sleep(Duration::from_secs(wait));
        let v = oauth("https://github.com/login/oauth/access_token", &[("client_id", &d.profile.client_id), ("device_code", &d.device), ("grant_type", "urn:ietf:params:oauth:grant-type:device_code")])?;
        if let Some(token) = v["access_token"].as_str() {
            config::save_token(&d.profile.slug, token)?;
            return Client::new(&d.profile, token);
        }
        match v["error"].as_str() {
            Some("authorization_pending") => {}
            Some("slow_down") => wait += 5,
            e => bail!("login failed: {}", e.unwrap_or("unknown")),
        }
    }
}
