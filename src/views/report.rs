use crate::app::{App, Msg};
use crate::{theme, ui::button};
use iced::widget::{checkbox, column, pick_list, row, text_editor, text_input, Column};
use iced::{Element, Length};

pub fn view(app: &App) -> Element<'_, Msg> {
    let names: Vec<String> = app.tpls.iter().map(|t| t.name.clone()).collect();
    let ready = app.reviewed && app.repo.is_some() && !app.title.trim().is_empty();
    let cmds = app.cmds.iter().fold(Column::new().spacing(4), |c, cmd| {
        c.push(button::chip(format!("▶ {cmd}"), app.done.contains(cmd), Msg::Run(cmd.clone())))
    });
    column![
        row![
            pick_list(&app.repos[..], app.repo.clone(), Msg::Repo).placeholder("Repository"),
            pick_list(names, app.kind.clone(), Msg::Kind).placeholder("Type"),
        ].spacing(8),
        text_input("Title", &app.title).on_input(Msg::Title),
        cmds,
        text_editor(&app.body).on_action(Msg::Edit).height(Length::Fill),
        checkbox("I checked the text and logs for private data", app.reviewed).on_toggle(Msg::Reviewed),
        button::action("Submit publicly", ready.then_some(Msg::Submit)),
    ].spacing(theme::GAP).height(Length::Fill).into()
}
