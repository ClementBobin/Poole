use iced::widget::{button, text, Button};
use iced::Length;

/// Main action; disabled when `on` is None.
pub fn action<'a, M: Clone + 'a>(label: &'a str, on: Option<M>) -> Button<'a, M> {
    button(text(label)).style(button::primary).on_press_maybe(on)
}
/// Sidebar entry.
pub fn nav<'a, M: Clone + 'a>(label: &'a str, active: bool, on: M) -> Button<'a, M> {
    button(text(label)).width(Length::Fill).style(if active { button::primary } else { button::text }).on_press(on)
}
/// Small command button, green once it ran.
pub fn chip<'a, M: Clone + 'a>(label: String, done: bool, on: M) -> Button<'a, M> {
    button(text(label).size(13)).style(if done { button::success } else { button::secondary }).on_press(on)
}
