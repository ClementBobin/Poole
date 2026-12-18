use crate::app::{App, Msg, Tab};
use crate::{theme, ui::{button, card, heading}};
use iced::widget::{column, container, row, scrollable, text, Column};
use iced::{Element, Length};

/// Issues, my issues and discussions share this master/detail layout.
pub fn view(app: &App) -> Element<'_, Msg> {
    let items = app.items.iter().enumerate().fold(Column::new().spacing(6), |c, (i, it)| {
        c.push(card::entry(format!("{}#{}", it.repo, it.number), &it.title, app.sel == Some(i), Msg::Select(i)))
    });
    let detail: Element<Msg> = match app.sel.and_then(|i| app.items.get(i)) {
        Some(it) => column![
            row![
                button::action("Open in browser", Some(Msg::Open(it.url.clone()))),
                button::action("Follow", (app.tab != Tab::Discussions).then_some(Msg::Follow)),
            ].spacing(8),
            scrollable(text(app.detail.as_str())).width(Length::Fill),
        ].spacing(theme::GAP).into(),
        None => heading::caption("Select an item").into(),
    };
    column![
        button::action("Refresh", Some(Msg::Tab(app.tab))),
        row![scrollable(items).width(Length::FillPortion(1)), container(detail).width(Length::FillPortion(2))].spacing(16),
    ].spacing(theme::GAP).into()
}
