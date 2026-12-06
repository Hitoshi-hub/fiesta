use iced::Element;

use crate::message::{Message, Page};
use crate::{ui, modules};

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
    pub fn view(&self) -> Element<'_, Message> {     
        let content = match self.page{
            Page::Systeminfo => modules::systeminfo::view::view(),
            Page::Wifi => modules::wifi::view(),
            Page::Bluetooth => modules::bluetooth::view(),
            Page::Display => modules::display::view(),
            Page::Sound => modules::sound::view(),    
        };

        ui::layout::view(self.page, content)
    }
}
