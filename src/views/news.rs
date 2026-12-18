use crate::app::{App, Msg};
use crate::{theme, ui::{button, card}};
use iced::widget::{column, scrollable, Column};
use iced::Element;

pub fn view(app: &App) -> Element<'_, Msg> {
    let list = app.news.iter().fold(Column::new().spacing(6), |c, n| {
        let url = n.find("http").map(|p| n[p..].to_string());
        c.push(card::link(n, url.map(Msg::Open)))
    });
    column![button::action("Check now", Some(Msg::Check)), scrollable(list)].spacing(theme::GAP).into()
}
