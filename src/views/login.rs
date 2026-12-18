use crate::app::{App, Msg};
use crate::ui::{button, heading};
use iced::alignment::Horizontal;
use iced::widget::{column, container, text};
use iced::{Element, Length};

pub fn view(app: &App) -> Element<'_, Msg> {
    let name = app.profile.as_ref().map(|p| format!("{} ({})", p.slug, p.org)).unwrap_or("No profile yet, add one in Profiles".into());
    let mut c = column![heading::title(name), button::action("Connect to GitHub", app.profile.as_ref().map(|_| Msg::Login))]
        .spacing(14).align_x(Horizontal::Center);
    if let Some((code, url)) = &app.code { c = c.push(text(format!("Enter {code} at {url}"))) }
    container(c).center(Length::Fill).into()
}
