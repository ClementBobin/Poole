//! Desktop app: window setup only.
mod app;
mod theme;
mod ui;
mod views;

fn main() -> iced::Result {
    iced::application("Hydereport", app::App::update, app::App::view)
        .theme(|_| theme::theme())
        .run_with(app::App::new)
}
