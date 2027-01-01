use iced::{Color, Theme, color};
use iced_selection::text;

pub fn selectable_text<'a>(content: String, font_color: Color) -> iced_selection::Text<'a, Theme> {
    text(content).style(move |_theme: &Theme| text::Style {
        color: Some(font_color),
        selection: color!(0xD0E2FF),
    })
}
