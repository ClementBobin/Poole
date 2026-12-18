use crate::app::{App, Msg};
use crate::{theme, ui::{button, card, heading}};
use iced::widget::{column, row, scrollable, text, text_input, Column};
use iced::{Element, Length};

/// Installed profiles, the market, and a form with the slug and client ID fields.
pub fn view(app: &App) -> Element<'_, Msg> {
    let active = app.profile.as_ref().map(|p| &p.slug);
    let installed = app.profiles.iter().fold(Column::new().spacing(6), |c, p| {
        let is_active = active == Some(&p.slug);
        let mut r = row![
            text(format!("{} · {}", p.slug, p.org)).width(Length::Fill),
            button::action(if is_active { "Active" } else { "Use" }, (!is_active).then(|| Msg::Profile(p.slug.clone()))),
        ].spacing(8);
        if !p.builtin { r = r.push(button::action("Remove", Some(Msg::RemoveProfile(p.slug.clone())))) }
        c.push(r)
    });
    let market = app.market.iter().enumerate().fold(Column::new().spacing(6), |c, (i, p)| c.push(card::link(&p.label, Some(Msg::Pick(i)))));
    let ready = [&app.new_slug, &app.new_org, &app.new_cid].iter().all(|s| !s.trim().is_empty());
    scrollable(column![
        heading::title("Profiles"),
        installed,
        heading::caption("Market: pick an app to prefill the form, then enter your own OAuth client ID"),
        market,
        heading::caption("Add a profile"),
        text_input("slug-name", &app.new_slug).on_input(Msg::NewSlug),
        text_input("organisation", &app.new_org).on_input(Msg::NewOrg),
        text_input("OAuth client ID", &app.new_cid).on_input(Msg::NewCid),
        button::action("Add profile", ready.then_some(Msg::AddProfile)),
    ].spacing(theme::GAP)).into()
}
