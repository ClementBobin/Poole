use super::heading::caption;
use iced::widget::{button, column, text, Button};
use iced::Length;

/// List entry: `repo#number` over the title.
pub fn entry<'a, M: Clone + 'a>(tag: String, title: &'a str, selected: bool, on: M) -> Button<'a, M> {
    button(column![caption(tag), text(title)])
        .width(Length::Fill)
        .style(if selected { button::primary } else { button::secondary })
        .on_press(on)
}
/// Full-width text line that can open something.
pub fn link<'a, M: Clone + 'a>(label: &'a str, on: Option<M>) -> Button<'a, M> {
    button(text(label)).width(Length::Fill).style(button::secondary).on_press_maybe(on)
}
