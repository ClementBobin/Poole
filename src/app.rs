//! App state, messages, update loop and root view.
use crate::{theme, ui, views};
use hydereport::auth::{self, Device};
use hydereport::system::{desktop, shell};
use hydereport::{backend::Client, types::{insert, Item, Template}};
use iced::widget::{column, container, row, text_editor};
use iced::{Element, Length, Task};

pub type Res<T> = Result<T, String>;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tab { Report, Issues, Mine, Discussions, News }
pub const TABS: [(Tab, &str); 5] = [(Tab::Report, "Report"), (Tab::Issues, "Issues"), (Tab::Mine, "My issues"), (Tab::Discussions, "Discussions"), (Tab::News, "News")];

#[derive(Clone, Debug)]
pub enum Msg {
    Login, LoginStarted(Res<Device>), LoggedIn(Res<Client>),
    Repos(Res<Vec<String>>), Repo(String), Templates(Res<Vec<Template>>), Kind(String),
    Title(String), Edit(text_editor::Action), Run(String), Ran(String, Res<String>),
    Reviewed(bool), Submit, Created(Res<String>),
    Tab(Tab), Items(Res<Vec<Item>>), Select(usize), Detail(Res<String>), Follow, Followed(Res<()>),
    Check, News(Res<Vec<String>>), Open(String),
}

/// Runs blocking work on a plain OS thread and hands the result back as a message.
fn work<T: Send + 'static>(f: impl FnOnce() -> anyhow::Result<T> + Send + 'static, m: impl Fn(Res<T>) -> Msg + Send + 'static) -> Task<Msg> {
    let (tx, rx) = iced::futures::channel::oneshot::channel();
    std::thread::spawn(move || { let _ = tx.send(f().map_err(|e| e.to_string())); });
    Task::perform(async move { rx.await.unwrap_or_else(|_| Err("worker died".into())) }, m)
}

pub struct App {
    pub gh: Option<Client>, pub code: Option<(String, String)>, pub status: String, pub tab: Tab,
    pub repos: Vec<String>, pub repo: Option<String>, pub tpls: Vec<Template>, pub kind: Option<String>,
    pub title: String, pub body: text_editor::Content, pub cmds: Vec<String>, pub done: Vec<String>, pub reviewed: bool,
    pub items: Vec<Item>, pub sel: Option<usize>, pub detail: String, pub news: Vec<String>,
}

impl App {
    pub fn new() -> (Self, Task<Msg>) {
        let gh = Client::load().ok();
        let task = gh.clone().map(|c| work(move || c.repos(), Msg::Repos)).unwrap_or_else(Task::none);
        let app = Self {
            gh, code: None, status: String::new(), tab: Tab::Report, repos: vec![], repo: None, tpls: vec![], kind: None,
            title: String::new(), body: text_editor::Content::new(), cmds: vec![], done: vec![], reviewed: false,
            items: vec![], sel: None, detail: String::new(), news: vec![],
        };
        (app, task)
    }
    fn gh(&self) -> Client { self.gh.clone().expect("logged in") }
    fn ok<T>(&mut self, r: Res<T>) -> Option<T> {
        match r { Ok(v) => { self.status.clear(); Some(v) } Err(e) => { self.status = e; None } }
    }
    fn pick(&mut self, i: usize) {
        let Some(t) = self.tpls.get(i).cloned() else { return };
        self.cmds = t.commands();
        self.body = text_editor::Content::with_text(&t.body);
        (self.kind, self.title) = (Some(t.name), t.title);
        (self.done, self.reviewed) = (vec![], false);
    }
    fn load(&self) -> Task<Msg> {
        let (g, tab) = (self.gh(), self.tab);
        match tab {
            Tab::Issues | Tab::Mine | Tab::Discussions => work(move || match tab {
                Tab::Discussions => g.discussions(),
                Tab::Mine => g.issues("is:open author:@me"),
                _ => g.issues("is:open"),
            }, Msg::Items),
            _ => Task::none(),
        }
    }

    pub fn update(&mut self, m: Msg) -> Task<Msg> {
        match m {
            Msg::Login => return work(auth::login_start, Msg::LoginStarted),
            Msg::LoginStarted(r) => if let Some(d) = self.ok(r) {
                desktop::open_url(&d.url);
                self.code = Some((d.code.clone(), d.url.clone()));
                return work(move || auth::login_wait(&d), Msg::LoggedIn);
            },
            Msg::LoggedIn(r) => if let Some(c) = self.ok(r) {
                self.gh = Some(c.clone());
                self.code = None;
                return work(move || c.repos(), Msg::Repos);
            },
            Msg::Repos(r) => if let Some(v) = self.ok(r) { self.repos = v },
            Msg::Repo(r) => {
                self.repo = Some(r.clone());
                (self.tpls, self.cmds, self.kind) = (vec![], vec![], None);
                let g = self.gh();
                return work(move || g.templates(&r), Msg::Templates);
            }
            Msg::Templates(r) => if let Some(t) = self.ok(r) { self.tpls = t; self.pick(0) },
            Msg::Kind(k) => if let Some(i) = self.tpls.iter().position(|t| t.name == k) { self.pick(i) },
            Msg::Title(s) => self.title = s,
            Msg::Edit(a) => self.body.perform(a),
            Msg::Reviewed(b) => self.reviewed = b,
            Msg::Run(c) => {
                let cmd = c.clone();
                self.status = format!("Running {c}…");
                return work(move || Ok(shell::run_gui(&cmd)), move |r| Msg::Ran(c.clone(), r));
            }
            Msg::Ran(c, r) => if let Some(out) = self.ok(r) {
                self.body = text_editor::Content::with_text(&insert(&self.body.text(), &c, &out));
                self.done.push(c);
            },
            Msg::Submit => if let (Some(repo), true) = (self.repo.clone(), self.reviewed && !self.title.trim().is_empty()) {
                self.reviewed = false;
                let (g, t, b) = (self.gh(), self.title.clone(), self.body.text());
                let labels = self.tpls.iter().find(|x| Some(&x.name) == self.kind.as_ref()).map(|x| x.labels.clone()).unwrap_or_default();
                return work(move || g.create(&repo, &t, &b, &labels), Msg::Created);
            },
            Msg::Created(r) => if let Some(url) = self.ok(r) { desktop::open_url(&url); self.status = format!("Created {url}") },
            Msg::Tab(t) => {
                (self.tab, self.items, self.sel, self.detail) = (t, vec![], None, String::new());
                return self.load();
            }
            Msg::Items(r) => if let Some(v) = self.ok(r) { self.items = v },
            Msg::Select(i) => {
                let Some(it) = self.items.get(i) else { return Task::none() };
                let (g, r, n, disc) = (self.gh(), it.repo.clone(), it.number, self.tab == Tab::Discussions);
                (self.sel, self.detail) = (Some(i), "Loading…".into());
                return work(move || if disc { g.discussion(&r, n) } else { g.view(&r, n) }, Msg::Detail);
            }
            Msg::Detail(r) => self.detail = self.ok(r).unwrap_or_default(),
            Msg::Follow => if let Some(it) = self.sel.and_then(|i| self.items.get(i)) {
                let (g, r, n) = (self.gh(), it.repo.clone(), it.number);
                return work(move || g.follow(&r, n, true), Msg::Followed);
            },
            Msg::Followed(r) => if self.ok(r).is_some() { self.status = "Following".into() },
            Msg::Check => { let g = self.gh(); return work(move || g.check(), Msg::News) }
            Msg::News(r) => if let Some(n) = self.ok(r) { self.news = if n.is_empty() { vec!["Nothing new".into()] } else { n } },
            Msg::Open(u) => desktop::open_url(&u),
        }
        Task::none()
    }

    pub fn view(&self) -> Element<'_, Msg> {
        if self.gh.is_none() { return views::login::view(self) }
        let page = match self.tab { Tab::Report => views::report::view(self), Tab::News => views::news::view(self), _ => views::list::view(self) };
        row![
            views::sidebar::view(self),
            container(column![page, ui::heading::caption(self.status.as_str())].spacing(theme::GAP))
                .padding(theme::PAD).width(Length::Fill).height(Length::Fill),
        ].into()
    }
}
