use iced::widget::{text, column, row, container};
use iced::{Element, Length, Theme};

use crate::message::Message;

fn info_box<'a>(
    title: &'a str,
    value: &'a str,
    ) -> Element<'a, Message>{
        container(column![
            text(title).size(18),
            text(value).size(16)
        ].padding(8))
        .padding(8)
        .width(Length::Fill)
        .height(110)
        .style(|theme: &Theme|{
            let palette = theme.extended_palette();

            container::Style {
                background: Some(
                    palette.background.weak.color.into()
                ),
                
                border: iced::Border {
                    radius: 12.0.into(),
                    ..Default::default()
                },
                ..Default::default()
            }
        }).into()
}


pub fn view() -> Element<'static, Message>{
    column![
        text("About system").size(28),
        text("todo").size(30),
        row![info_box("Distribution:", "Arch Linux")]
    ].spacing(18).into()
    
    
    
}