//! GitHub OAuth device flow: no token to paste, only a code to enter in the browser.
use crate::backend::{http, s, Client};
use crate::config;
use anyhow::{bail, Context, Result};
use serde_json::Value;
use std::{thread, time::Duration};

#[derive(Clone)]
pub struct Device { pub code: String, pub url: String, device: String, interval: u64 }
impl std::fmt::Debug for Device {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { f.write_str("Device") }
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
            config::save_token(token)?;
            return Client::new(token);
        }
        match v["error"].as_str() {
            Some("authorization_pending") => {}
            Some("slow_down") => wait += 5,
            e => bail!("login failed: {}", e.unwrap_or("unknown")),
        }
    }
}
