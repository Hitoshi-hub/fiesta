mod app;
mod message;
mod ui;
mod modules;


use iced::Theme;
use app::App;

fn main(){
    let applaunch = iced::application(App::default, App::update, App::view)
        .title("Fiesta Settings Manager")
        .theme(Theme::Dark)
        .window_size((800.0, 600.0))
        .centered()
        .run();

    let _ = match applaunch {
        Ok(_) => {},
        Err(error) => panic!("Problem with creating application window: {error}") 
    };
}

