mod btn;
mod btn_row;
mod calculator;
mod format_operator;
mod message;
mod text;
use iced::Alignment;
use iced::Font;
use iced::Length;
use iced::Padding;
use iced::Size;
use iced::Theme;
use iced::color;
use iced::widget::responsive;
use iced::widget::{Column, column};
use iced::window;
use iced::window::settings::PlatformSpecific;

use crate::btn::ButtonVariant;
use crate::btn::btn;
use crate::btn_row::btn_row;
use crate::calculator::CalculatorState;
use crate::format_operator::format_operator;
use crate::message::Message;
use crate::text::selectable_text;

pub fn main() -> iced::Result {
    iced::application(
        CalculatorUI::default,
        CalculatorUI::update,
        CalculatorUI::view,
    )
    .title("Calculator")
    .font(include_bytes!("../assets/IBMPlexSans-VariableFont_wdth,wght.ttf").as_slice())
    .default_font(Font::with_name("IBM Plex Sans"))
    .theme(Theme::Light)
    .window(window::Settings {
        platform_specific: PlatformSpecific {
            application_id: String::from("iced_calculator"),
            ..Default::default()
        },
        size: iced::Size {
            width: 280.0,
            height: 400.0,
        },
        ..Default::default()
    })
    .run()
}

#[derive(Default)]
struct CalculatorUI {
    state: CalculatorState,
}

impl CalculatorUI {
    fn update(&mut self, message: Message) {
        match message {
            Message::Number(char) => {
                self.state.push_digit(char);
            }
            Message::Equal => {
                self.state.calculate();
            }
            Message::Operator(char) => {
                self.state.set_operator(char);
            }
            Message::Clear => self.state.reset(),
            Message::Pi => self.state.pi(),
            Message::Decimal => self.state.toggle_decimal(),
            Message::Sign => self.state.toggle_sign(),
        }
    }

    fn view(&self) -> Column<'_, Message> {
        let secondary_text = if let Some(pd) = &self.state.previous_decimal
            && let Some(op) = &self.state.operator
        {
            format!("{} {}", pd, format_operator(op))
        } else {
            "".to_string()
        };

        column![
            column![
                responsive(move |size| {
                    selectable_text(secondary_text.clone(), color!(0x959595))
                        .align_x(Alignment::End)
                        .width(Length::Fill)
                        .align_y(Alignment::End)
                        .size(font_size(&secondary_text, size))
                        .into()
                })
                .height(24),
                responsive(move |size| {
                    selectable_text(self.state.current_string.clone(), color!(0x000000))
                        .align_y(Alignment::End)
                        .align_x(Alignment::End)
                        .width(Length::Fill)
                        .height(Length::Fill)
                        .size(font_size(&self.state.current_string, size))
                        .into()
                })
            ]
            .spacing(4)
            .padding(Padding {
                top: 20.0,
                bottom: 4.0,
                right: 10.0,
                left: 10.0
            })
            .align_x(Alignment::End)
            .width(Length::Fill)
            .height(100),
            btn_row([
                btn("π", Message::Pi, ButtonVariant::Secondary),
                btn("xʸ", Message::Operator('^'), ButtonVariant::Secondary),
                btn("AC", Message::Clear, ButtonVariant::Secondary),
                btn("÷", Message::Operator('/'), ButtonVariant::Primary)
            ]),
            btn_row([
                btn("7", Message::Number('7'), ButtonVariant::Secondary),
                btn("8", Message::Number('8'), ButtonVariant::Secondary),
                btn("9", Message::Number('9'), ButtonVariant::Secondary),
                btn("×", Message::Operator('*'), ButtonVariant::Primary),
            ]),
            btn_row([
                btn("4", Message::Number('4'), ButtonVariant::Secondary),
                btn("5", Message::Number('5'), ButtonVariant::Secondary),
                btn("6", Message::Number('6'), ButtonVariant::Secondary),
                btn("-", Message::Operator('-'), ButtonVariant::Primary),
            ]),
            btn_row([
                btn("1", Message::Number('1'), ButtonVariant::Secondary),
                btn("2", Message::Number('2'), ButtonVariant::Secondary),
                btn("3", Message::Number('3'), ButtonVariant::Secondary),
                btn("+", Message::Operator('+'), ButtonVariant::Primary),
            ]),
            btn_row([
                btn("+/-", Message::Sign, ButtonVariant::Secondary),
                btn("0", Message::Number('0'), ButtonVariant::Secondary),
                btn(".", Message::Decimal, ButtonVariant::Secondary),
                btn("=", Message::Equal, ButtonVariant::Primary),
            ]),
        ]
        .padding(8)
        .spacing(6)
    }
}

fn font_size(text: &String, size: Size) -> f32 {
    let char_count = text.chars().count().max(1) as f32;
    let width_based = ((size.width) / char_count) * 1.7; // approximation for IBM Plex Sans
    let height_based = size.height * 0.8;

    width_based.min(height_based).max(8.0)
}
