use std::process::Command;

pub fn open_url(url: &str) {
    if url.starts_with("https://") { let _ = Command::new("xdg-open").arg(url).spawn(); }
}
pub fn notify(msg: &str) { let _ = Command::new("notify-send").args(["Hydenix", msg]).status(); }
