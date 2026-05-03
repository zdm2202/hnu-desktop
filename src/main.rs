mod app;
mod login;
mod main_screen;
mod session;
mod tasks;

use app::App;

pub fn main() -> iced::Result {
    iced::application(App::new, App::update, App::view)
        .title("HNU Desktop")
        .run()
}
