use std::process::{Command, Stdio};

/// Runs a command through bash and keeps the last 100 lines (issue bodies are size limited).
pub fn run(cmd: &str) -> String {
    let text = match Command::new("bash").args(["-c", cmd]).stdin(Stdio::null()).output() {
        Ok(o) => format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr)),
        Err(e) => e.to_string(),
    };
    let lines: Vec<&str> = text.lines().collect();
    lines[lines.len().saturating_sub(100)..].join("\n").chars().take(15_000).collect()
}
/// Same, for apps without a terminal: `sudo` becomes `pkexec`.
pub fn run_gui(cmd: &str) -> String { run(&cmd.replace("sudo ", "pkexec ")) }
