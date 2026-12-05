use iced::widget::{text, column};
use iced::{Element};

use crate::message::Message;

pub fn view() -> Element<'static, Message>{
    column![
        text("bluetooth").size(28),
        text("todo").size(30),

    ].spacing(18).into()
}