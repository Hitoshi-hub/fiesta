use iced::widget::{button, column, text};
use iced::{Element, Length};

use crate::message::{Message, Page};

// navigation buttons template
fn navbutton(
    label: &str, 
    page: Page, 
    current: Page) -> Element<'_, Message>{
        button(text(label))
            .width(Length::Fill)
            .padding(20)
            .style(if page == current {
                button::primary
            } else {
                button::text
            })
            .on_press(Message::ChangePage(page))
            .into()
}

pub fn view(current: Page) -> Element<'static, Message>{
    column![
        text("Fiesta").size(28),

        navbutton("System", Page::Systeminfo, current),
        navbutton("Wi-fi", Page::Wifi, current),
        navbutton("Bluetooth", Page::Bluetooth, current),
        navbutton("Display", Page::Display, current),
        navbutton("Sound", Page::Sound, current),
    ]
    .spacing(8)
    .padding(15)
    .width(220)
    .height(Length::Fill)
    .into()

}
