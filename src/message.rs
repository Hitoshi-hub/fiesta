#[derive(Debug, Clone)]
pub enum Message {
    ChangePage(Page),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Page {
    #[default]
    Systeminfo,
    Wifi,
    Bluetooth,
    Display,
    Sound,
}