//! Colors and sizes.
use iced::{theme::Palette, Color, Theme};

pub const SIDEBAR_W: f32 = 190.0;
pub const PAD: u16 = 20;
pub const GAP: u16 = 10;
pub const MUTED: Color = Color::from_rgb(0.6, 0.62, 0.72);

pub fn theme() -> Theme {
    Theme::custom("Hyde".to_string(), Palette {
        background: Color::from_rgb8(0x14, 0x13, 0x19),
        text: Color::from_rgb8(0xec, 0xec, 0xf3),
        primary: Color::from_rgb8(0x7c, 0x5c, 0xff),
        success: Color::from_rgb8(0x2e, 0xa0, 0x43),
        danger: Color::from_rgb8(0xe5, 0x48, 0x4d),
    })
}
