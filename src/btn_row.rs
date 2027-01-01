use iced::{
    Length,
    widget::{Row, row},
};

use crate::message::Message;

pub fn btn_row<'a>(
    items: impl IntoIterator<Item = iced::widget::Button<'a, Message>>,
) -> Row<'a, Message> {
    row(items.into_iter().map(Into::into))
        .height(Length::Fill)
        .spacing(6)
}
