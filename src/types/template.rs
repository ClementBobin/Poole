/// A GitHub issue template (markdown with optional front matter).
#[derive(Clone, Debug)]
pub struct Template { pub name: String, pub title: String, pub body: String, pub labels: Vec<String> }

impl Template {
    pub fn parse(file: &str, raw: &str) -> Self {
        let raw = raw.replace("\r\n", "\n");
        let (meta, body) = raw.strip_prefix("---\n").and_then(|r| r.split_once("\n---\n")).unwrap_or(("", raw.as_str()));
        let field = |k: &str| meta.lines().find_map(|l| l.strip_prefix(k)?.strip_prefix(':'))
            .map(|v| v.trim().trim_matches(['\'', '"']).to_string()).unwrap_or_default();
        let name = Some(field("name")).filter(|n| !n.is_empty()).unwrap_or(file.into());
        let labels = field("labels").split(',').map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect();
        Self { name, title: field("title"), labels, body: body.into() }
    }
    /// Commands found in the ```bash blocks of the body.
    pub fn commands(&self) -> Vec<String> {
        let (mut inside, mut out) = (false, vec![]);
        for l in self.body.lines() {
            if l.trim().starts_with("```") { inside = !inside && l.trim() == "```bash"; }
            else if inside { out.extend(command(l).map(String::from)) }
        }
        out
    }
}

fn command(line: &str) -> Option<&str> {
    let c = line.split(" #").next()?.trim();
    (!c.is_empty() && !c.starts_with('#')).then_some(c)
}

/// Replaces the line holding `cmd` with the command and its output.
pub fn insert(body: &str, cmd: &str, output: &str) -> String {
    let mut done = false;
    body.lines().map(|l| {
        if !done && command(l) == Some(cmd) { done = true; format!("$ {cmd}\n{output}") } else { l.into() }
    }).collect::<Vec<_>>().join("\n")
}
