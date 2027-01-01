use crate::Message;
use iced::Length;
use iced::color;
use iced::widget::button::Status::Hovered;
use iced::widget::button::Status::Pressed;
use iced::widget::{button, text};

#[derive(Clone, Copy)]
pub enum ButtonVariant {
    Primary,
    Secondary,
}

pub fn btn(
    label: &'static str,
    action: Message,
    variant: ButtonVariant,
) -> iced::widget::Button<'static, Message> {
    button(text(label).center().size(20).height(Length::Fill))
        .height(Length::Fill)
        .width(Length::Fill)
        .style(move |theme, status| {
            let mut style = button::secondary(theme, status);

            match variant {
                ButtonVariant::Primary => {
                    let background = match status {
                        Hovered => color!(0x0F5AD3),
                        Pressed => color!(0x0C48A9),
                        _ => color!(0x126CFD),
                    };

                    style.text_color = color!(0xFFFFFF);
                    style.background = Some(iced::Background::Color(background))
                }
                ButtonVariant::Secondary => {
                    let background = match status {
                        Hovered => color!(0xE0E0E0),
                        Pressed => color!(0xD0D0D0),
                        _ => color!(0xE7E7E7),
                    };
                    style.text_color = color!(0x000000);
                    style.background = Some(iced::Background::Color(background))
                }
            }

            style.border.radius = 8.0.into();
            style
        })
        .on_press(action)
}
