use crate::app::{App, Msg, TABS};
use crate::{theme, ui::{button, heading}};
use iced::widget::{column, container};
use iced::{Element, Length};

pub fn view(app: &App) -> Element<'_, Msg> {
    let tabs = TABS.iter().fold(column![heading::title("Hydereport")].spacing(6), |c, (t, n)| {
        c.push(button::nav(n, app.tab == *t, Msg::Tab(*t)))
    });
    container(tabs.width(Length::Fixed(theme::SIDEBAR_W))).padding(16).into()
}
