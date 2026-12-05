use iced::widget::{container, row, rule};
use iced::{Element, Length};

use crate::message::{Message, Page};
use super::sidebar;

pub fn view(
    page: Page,
    content: Element<'_, Message>
) -> Element<'_, Message>{
    row![
        sidebar::view(page),
        rule::vertical(1),

        container(content)
            .padding(20)
            .width(Length::Fill)
            .height(Length::Fill)
    ].into()
}