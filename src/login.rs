use iced::widget::{button, column, container, text, text_input};
use iced::{Alignment, Color, Element, Length, Task};

use crate::session::Session;
use crate::tasks::{self, LoginSuccess};

// ── State ────────────────────────────────────────────────────

pub struct LoginState {
    pub stu_id: String,
    pub password: String,
    pub error: Option<String>,
    pub is_loading: bool,
}

impl Default for LoginState {
    fn default() -> Self {
        Self {
            stu_id: String::new(),
            password: String::new(),
            error: None,
            is_loading: false,
        }
    }
}

// ── Message ──────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub enum Message {
    StuIdChanged(String),
    PasswordChanged(String),
    Login,
    LoginResult(Result<LoginSuccess, String>),
}

// ── Action (communicates with parent) ─────────────────────────

pub enum Action {
    None,
    Task(Task<Message>),
    /// 登录成功，携带 Session 通知父级切换到主界面
    LoginSuccess(Session),
}

// ── update / view ────────────────────────────────────────────

impl LoginState {
    pub fn update(&mut self, message: Message) -> Action {
        match message {
            Message::StuIdChanged(id) => {
                self.stu_id = id;
                Action::None
            }
            Message::PasswordChanged(pw) => {
                self.password = pw;
                Action::None
            }
            Message::Login => {
                if self.stu_id.is_empty() || self.password.is_empty() {
                    self.error = Some("请输入学号和密码".to_string());
                    return Action::None;
                }
                self.is_loading = true;
                self.error = None;

                let stu_id = self.stu_id.clone();
                let password = self.password.clone();
                let task =
                    Task::perform(tasks::do_login(stu_id, password), Message::LoginResult);
                Action::Task(task)
            }
            Message::LoginResult(Ok(success)) => {
                Action::LoginSuccess(Session {
                    stu_id: success.stu_id,
                    cas_token: success.cas_token,
                })
            }
            Message::LoginResult(Err(err)) => {
                self.is_loading = false;
                self.error = Some(err);
                Action::None
            }
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        let title = text("🏫 HNU Desktop").size(32);

        let subtitle = text("湖南大学统一认证桌面客户端").size(14);

        let stu_id_input = text_input("学号", &self.stu_id)
            .on_input(Message::StuIdChanged)
            .padding(10)
            .width(300);

        let password_input = text_input("密码", &self.password)
            .on_input(Message::PasswordChanged)
            .secure(true)
            .on_submit(Message::Login)
            .padding(10)
            .width(300);

        let login_button = if self.is_loading {
            button(text("正在登录...").size(14))
                .padding(10)
                .width(300)
        } else {
            button(text("统一认证登录").size(14))
                .on_press(Message::Login)
                .padding(10)
                .width(300)
        };

        let mut col =
            column![title, subtitle, stu_id_input, password_input, login_button]
                .spacing(16)
                .align_x(Alignment::Center);

        if let Some(error) = &self.error {
            col = col.push(text(error).color(Color::from_rgb(0.9, 0.2, 0.2)));
        }

        container(col)
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .into()
    }
}
