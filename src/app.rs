use iced::widget::{button, column, rule, container, row, text};
use iced::{Element, Length};

use crate::message::{Message, Page};
// use crate::{ui, modules};

#[derive(Default)]
pub struct App {
    page: Page,
}

impl App {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::ChangePage(page) => {
                self.page = page;
            }
        }
    }

    fn navbutton<'a>(&self, label: &'a str, page: Page) -> Element<'a, Message>{
        button(text(label))
            .width(Length::Fill)
            .padding(10)
            .style(if self.page == page {button::primary} else {button::text})
                .on_press(Message::ChangePage(page))
                .into()
    }
    fn sidepanel(&self) -> Element<'_, Message>{ 
        column![
            text("Fiesta").size(26),
            self.navbutton("System", Page::Systeminfo),
            self.navbutton("Wifi", Page::Wifi),
            self.navbutton("Bluetooth", Page::Bluetooth),
            self.navbutton("Display", Page::Display),
            self.navbutton("Sound", Page::Sound),
        ]
        .spacing(8)
        .padding(15)
        .width(220)
        .height(Length::Fill)
        .into()
    }

    fn content(&self) -> Element<'_, Message>{
        match self.page {
            Page::Systeminfo => text("System Information").size(28).into(),
            Page::Wifi => text("Wifi Settings").size(28).into(),
            Page::Bluetooth => text("Bluetooth settings").size(28).into(),
            Page::Display => text("Display settings").size(28).into(),
            Page::Sound => text("Sound settings").size(28).into(),
        }
    }
    pub fn view(&self) -> Element<'_, Message> {     
        row![
            self.sidepanel(),
            rule::vertical(1),
            container(self.content())
                .padding(20)
                .width(Length::Fill)
                .height(Length::Fill),
        ]
        .into()
    }
}
