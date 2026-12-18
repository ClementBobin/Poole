use crate::app::{App, Msg, TABS};
use crate::{theme, ui::{button, heading}};
use iced::widget::{column, container, pick_list};
use iced::{Element, Length};

pub fn view(app: &App) -> Element<'_, Msg> {
    let slugs: Vec<String> = app.profiles.iter().map(|p| p.slug.clone()).collect();
    let head = column![
        heading::title("Poole"),
        pick_list(slugs, app.profile.as_ref().map(|p| p.slug.clone()), Msg::Profile).placeholder("Profile"),
    ].spacing(6);
    let tabs = TABS.iter().fold(head, |c, (t, n)| c.push(button::nav(n, app.tab == *t, Msg::Tab(*t))));
    container(tabs.width(Length::Fixed(theme::SIDEBAR_W))).padding(16).into()
}
