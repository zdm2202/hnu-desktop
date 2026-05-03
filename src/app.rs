use iced::{Element, Task};

use crate::login::{self, LoginState};
use crate::main_screen::{self, MainState};
use crate::session::Session;

// ── App ──────────────────────────────────────────────────────

pub struct App {
    pub screen: Screen,
    pub session: Option<Session>,
}

pub enum Screen {
    Login(LoginState),
    Main(MainState),
}

#[derive(Debug, Clone)]
pub enum Message {
    Login(login::Message),
    Main(main_screen::Message),
}

impl App {
    pub fn new() -> (Self, Task<Message>) {
        (
            Self {
                screen: Screen::Login(LoginState::default()),
                session: None,
            },
            Task::none(),
        )
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Login(msg) => {
                if let Screen::Login(state) = &mut self.screen {
                    match state.update(msg) {
                        login::Action::None => Task::none(),
                        login::Action::Task(task) => task.map(Message::Login),
                        login::Action::LoginSuccess(session) => {
                            self.session = Some(session);
                            self.screen = Screen::Main(MainState::default());
                            Task::none()
                        }
                    }
                } else {
                    Task::none()
                }
            }
            Message::Main(msg) => {
                if let Screen::Main(state) = &mut self.screen {
                    match state.update(msg, self.session.as_ref().unwrap()) {
                        main_screen::Action::None => Task::none(),
                        main_screen::Action::Task(task) => task.map(Message::Main),
                        main_screen::Action::Logout => {
                            self.session = None;
                            self.screen = Screen::Login(LoginState::default());
                            Task::none()
                        }
                    }
                } else {
                    Task::none()
                }
            }
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        match &self.screen {
            Screen::Login(state) => state.view().map(Message::Login),
            Screen::Main(state) => {
                state
                    .view(self.session.as_ref().unwrap())
                    .map(Message::Main)
            }
        }
    }
}
