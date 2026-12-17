use anyhow::Result;
use eframe::egui;
use hydereport::*;
use std::sync::mpsc::{channel, Receiver, Sender};

type Done = Box<dyn FnOnce(&mut App) + Send>;
#[derive(PartialEq, Clone, Copy, Default)]
enum Tab { #[default] Report, Issues, Discussions, News }

struct App {
    tx: Sender<Done>, rx: Receiver<Done>, gh: Option<Client>, started: bool, status: String, tab: Tab,
    login: Option<(String, String)>, repos: Vec<String>, repo: String, templates: Vec<Template>, kind: usize,
    title: String, body: String, commands: Vec<String>, reviewed: bool,
    items: Vec<Item>, selected: Option<(String, u64)>, detail: String, news: Vec<String>,
}

impl App {
    fn new() -> Self {
        let (tx, rx) = channel();
        Self {
            tx, rx, gh: Client::load().ok(), started: false, status: String::new(), tab: Tab::Report,
            login: None, repos: vec![], repo: String::new(), templates: vec![], kind: 0,
            title: String::new(), body: String::new(), commands: vec![], reviewed: false,
            items: vec![], selected: None, detail: String::new(), news: vec![],
        }
    }
    fn job<T: 'static>(&mut self, ctx: &egui::Context, work: impl FnOnce() -> Result<T> + Send + 'static, done: impl FnOnce(&mut App, T) + Send + 'static) where T: Send {
        let (tx, ctx) = (self.tx.clone(), ctx.clone());
        self.status = "Working…".into();
        std::thread::spawn(move || {
            let r = work();
            let _ = tx.send(Box::new(move |a: &mut App| match r {
                Ok(v) => { a.status.clear(); done(a, v) }
                Err(e) => a.status = e.to_string(),
            }));
            ctx.request_repaint();
        });
    }
    fn use_template(&mut self, i: usize) {
        let Some(t) = self.templates.get(i) else { return };
        (self.kind, self.title, self.body) = (i, t.title.clone(), t.body.clone());
        self.commands = commands(&self.body);
        self.reviewed = false;
    }
    fn login_ui(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
        if let Some((code, url)) = &self.login {
            ui.heading(code);
            ui.hyperlink(url);
        } else if ui.button("Connect to GitHub").clicked() {
            let (tx, c) = (self.tx.clone(), ctx.clone());
            self.job(ctx, move || {
                let d = login_start()?;
                let shown = (d.code.clone(), d.url.clone());
                let _ = tx.send(Box::new(move |a: &mut App| a.login = Some(shown)));
                c.request_repaint();
                login_wait(&d)
            }, |a, gh| { a.gh = Some(gh); a.login = None; });
        }
    }
    fn report_ui(&mut self, ctx: &egui::Context, ui: &mut egui::Ui, gh: Client) {
        let (mut repo, mut kind) = (None, None);
        egui::ComboBox::from_label("Repository").selected_text(&self.repo).show_ui(ui, |ui| {
            for r in &self.repos { if ui.selectable_label(*r == self.repo, r).clicked() { repo = Some(r.clone()) } }
        });
        let current = self.templates.get(self.kind).map(|t| t.name.clone()).unwrap_or_default();
        egui::ComboBox::from_label("Type").selected_text(current).show_ui(ui, |ui| {
            for (i, t) in self.templates.iter().enumerate() { if ui.selectable_label(i == self.kind, &t.name).clicked() { kind = Some(i) } }
        });
        if let Some(r) = repo {
            self.repo = r.clone();
            self.templates.clear(); self.title.clear(); self.body.clear(); self.commands.clear();
            let g = gh.clone();
            self.job(ctx, move || g.templates(&r), |a, t| { a.templates = t; a.use_template(0) });
        }
        if let Some(i) = kind { self.use_template(i) }
        ui.add(egui::TextEdit::singleline(&mut self.title).hint_text("Title").desired_width(f32::INFINITY));
        for c in self.commands.clone() {
            if ui.button(format!("▶ {c}")).clicked() {
                let shell = c.replace("sudo ", "pkexec ");
                self.job(ctx, move || Ok(run(&shell)), move |a, out| a.body = insert(&a.body, &c, &out));
            }
        }
        ui.checkbox(&mut self.reviewed, "I checked the text and logs for private data");
        let ready = self.reviewed && !self.repo.is_empty() && !self.title.trim().is_empty();
        if ui.add_enabled(ready, egui::Button::new("Submit publicly")).clicked() {
            self.reviewed = false;
            let (r, t, b) = (self.repo.clone(), self.title.clone(), self.body.clone());
            let labels = self.templates.get(self.kind).map(|t| t.labels.clone()).unwrap_or_default();
            self.job(ctx, move || gh.create(&r, &t, &b, &labels), |a, url| a.status = url);
        }
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.add(egui::TextEdit::multiline(&mut self.body).desired_width(f32::INFINITY).desired_rows(20));
        });
    }
    fn list_ui(&mut self, ctx: &egui::Context, ui: &mut egui::Ui, gh: Client) {
        let disc = self.tab == Tab::Discussions;
        if ui.button("Refresh").clicked() {
            let g = gh.clone();
            self.job(ctx, move || if disc { g.discussions() } else { g.issues("is:open") }, |a, v| a.items = v);
        }
        if let (false, Some((r, n))) = (disc, self.selected.clone()) {
            if ui.button(format!("Follow {r}#{n}")).clicked() {
                let g = gh.clone();
                self.job(ctx, move || g.follow(&r, n, true), |a, _| a.status = "Followed".into());
            }
        }
        let mut open = None;
        ui.columns(2, |c| {
            egui::ScrollArea::vertical().id_salt("list").show(&mut c[0], |ui| {
                for i in &self.items {
                    if ui.link(format!("{}#{} {}", i.repo, i.number, i.title)).clicked() { open = Some((i.repo.clone(), i.number)) }
                    ui.hyperlink_to("open in browser", &i.url);
                }
            });
            egui::ScrollArea::vertical().id_salt("detail").show(&mut c[1], |ui| { ui.label(&self.detail); });
        });
        if let Some((r, n)) = open {
            self.selected = Some((r.clone(), n));
            self.job(ctx, move || if disc { gh.discussion(&r, n) } else { gh.view(&r, n) }, |a, t| a.detail = t);
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        while let Ok(done) = self.rx.try_recv() { done(self) }
        if let (false, Some(g)) = (self.started, self.gh.clone()) {
            self.started = true;
            self.job(ctx, move || g.repos(), |a, r| a.repos = r);
        }
        egui::TopBottomPanel::top("top").show(ctx, |ui| {
            ui.horizontal(|ui| {
                for (t, name) in [(Tab::Report, "Report"), (Tab::Issues, "Issues"), (Tab::Discussions, "Discussions"), (Tab::News, "News")] {
                    if ui.selectable_value(&mut self.tab, t, name).clicked() {
                        self.items.clear(); self.detail.clear(); self.selected = None;
                    }
                }
            });
            ui.label(&self.status);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            let Some(gh) = self.gh.clone() else { return self.login_ui(ctx, ui) };
            match self.tab {
                Tab::Report => self.report_ui(ctx, ui, gh),
                Tab::Issues | Tab::Discussions => self.list_ui(ctx, ui, gh),
                Tab::News => {
                    if ui.button("Check now").clicked() { self.job(ctx, move || gh.check(), |a, n| a.news = n) }
                    egui::ScrollArea::vertical().show(ui, |ui| for n in &self.news { ui.label(n); });
                }
            }
        });
    }
}

fn main() -> eframe::Result<()> {
    eframe::run_native("Hydereport", Default::default(), Box::new(|_| Ok(Box::new(App::new()))))
}
