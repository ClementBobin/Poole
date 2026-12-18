use crate::theme;
use iced::widget::{text, Text};

pub fn title(s: impl Into<String>) -> Text<'static> { text(s.into()).size(22) }
pub fn caption(s: impl Into<String>) -> Text<'static> { text(s.into()).size(12).color(theme::MUTED) }
