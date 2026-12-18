use crate::app::{App, Msg};
use crate::ui::{button, heading};
use iced::alignment::Horizontal;
use iced::widget::{column, container, text};
use iced::{Element, Length};

pub fn view(app: &App) -> Element<'_, Msg> {
    let mut c = column![heading::title("Hydereport"), button::action("Connect to GitHub", Some(Msg::Login))]
        .spacing(14).align_x(Horizontal::Center);
    if let Some((code, url)) = &app.code { c = c.push(text(format!("Enter {code} at {url}"))) }
    c = c.push(heading::caption(app.status.as_str()));
    container(c).center(Length::Fill).into()
}
