use iced::widget::{button, column, container, row, scrollable, text};
use iced::{Alignment, Color, Element, Length, Task, Theme};

use hnu_query::hdjw::grade::Grade;

use crate::session::Session;
use crate::tasks;

// ── State ────────────────────────────────────────────────────

pub struct MainState {
    pub active_tab: Tab,
    pub grades: Option<Vec<Grade>>,
    pub error: Option<String>,
    pub is_loading: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tab {
    Dashboard,
    Grades,
}

impl Default for MainState {
    fn default() -> Self {
        Self {
            active_tab: Tab::Dashboard,
            grades: None,
            error: None,
            is_loading: false,
        }
    }
}

// ── Message ──────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub enum Message {
    SwitchTab(Tab),
    FetchGrades,
    GradesResult(Result<Vec<Grade>, String>),
    Logout,
}

// ── Action ───────────────────────────────────────────────────

pub enum Action {
    None,
    Task(Task<Message>),
    Logout,
}

// ── update / view ────────────────────────────────────────────

impl MainState {
    pub fn update(&mut self, message: Message, session: &Session) -> Action {
        match message {
            Message::SwitchTab(tab) => {
                self.active_tab = tab;
                self.error = None;
                Action::None
            }
            Message::FetchGrades => {
                self.is_loading = true;
                self.error = None;

                let cas_token = session.cas_token.clone();
                let task = Task::perform(
                    tasks::do_fetch_grades(cas_token),
                    Message::GradesResult,
                );
                Action::Task(task)
            }
            Message::GradesResult(Ok(grades)) => {
                self.is_loading = false;
                self.grades = Some(grades);
                Action::None
            }
            Message::GradesResult(Err(err)) => {
                self.is_loading = false;
                self.error = Some(err);
                Action::None
            }
            Message::Logout => Action::Logout,
        }
    }

    pub fn view<'a>(&'a self, session: &'a Session) -> Element<'a, Message> {
        let header = view_header(&session.stu_id);
        let tabs = view_tab_bar(self);
        let error_banner = self.error.as_ref().map(|e| view_error_banner(e));
        let content = view_content(self);

        let mut body = column![header, tabs].spacing(12);

        if let Some(banner) = error_banner {
            body = body.push(banner);
        }

        body = body.push(content);

        container(body)
            .padding(24)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}

// ── Header ───────────────────────────────────────────────────

fn view_header(stu_id: &str) -> Element<'_, Message> {
    let icon = text("🏫").size(24);

    let title = column![
        text("HNU Desktop").size(18),
        text(format!("当前用户：{}", stu_id))
            .size(12)
            .color(Color::from_rgb(0.5, 0.5, 0.5)),
    ]
    .spacing(2);

    let logout_btn = button("退出登录")
        .on_press(Message::Logout)
        .style(button::text)
        .padding([4, 12]);

    row![icon, title, logout_btn]
        .spacing(12)
        .align_y(Alignment::Center)
        .into()
}

// ── Tab Bar ──────────────────────────────────────────────────

fn view_tab_bar<'a>(state: &'a MainState) -> Element<'a, Message> {
    let tabs = row![
        tab_button("📊 仪表盘", Tab::Dashboard, state.active_tab == Tab::Dashboard),
        tab_button("📚 成绩查询", Tab::Grades, state.active_tab == Tab::Grades),
    ]
    .spacing(4);

    let separator = container("")
        .width(Length::Fill)
        .height(1)
        .style(|theme: &Theme| {
            container::Style::default()
                .background(theme.extended_palette().background.strong.color)
        });

    column![tabs, separator].spacing(6).into()
}

fn tab_button<'a>(label: &'a str, tab: Tab, active: bool) -> Element<'a, Message> {
    let label_widget = if active {
        text(label).size(14)
    } else {
        text(label)
            .size(14)
            .color(Color::from_rgb(0.45, 0.45, 0.45))
    };

    let btn = button(label_widget)
        .on_press(Message::SwitchTab(tab))
        .padding([6, 16]);

    if active {
        btn.style(|theme: &Theme, status| {
            let palette = theme.extended_palette();
            let base = button::primary(theme, status);
            let hovered = matches!(status, button::Status::Hovered);
            base.with_background(if hovered {
                palette.primary.strong.color
            } else {
                palette.primary.base.color
            })
        })
        .into()
    } else {
        btn.style(button::text).into()
    }
}

// ── Error Banner ─────────────────────────────────────────────

fn view_error_banner(message: &str) -> Element<'_, Message> {
    container(
        row![
            text("⚠").size(14),
            text(message)
                .size(13)
                .color(Color::from_rgb(0.85, 0.2, 0.15)),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    )
    .padding([8, 14])
    .style(|theme: &Theme| {
        let palette = theme.extended_palette();
        container::Style::default()
            .background(palette.danger.weak.color)
            .border(iced::Border {
                radius: 4.0.into(),
                width: 0.0,
                color: Color::TRANSPARENT,
            })
    })
    .width(Length::Fill)
    .into()
}

// ── Content ──────────────────────────────────────────────────

fn view_content<'a>(state: &'a MainState) -> Element<'a, Message> {
    container(match state.active_tab {
        Tab::Dashboard => view_dashboard(),
        Tab::Grades => view_grades(state),
    })
    .padding([16, 0])
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

fn view_dashboard() -> Element<'static, Message> {
    container(
        column![
            text("欢迎使用 HNU Desktop !").size(20),
            text("点击上方标签页切换功能模块。").size(14),
        ]
        .spacing(10),
    )
    .padding(20)
    .into()
}

fn view_grades<'a>(state: &'a MainState) -> Element<'a, Message> {
    if state.is_loading {
        return container(text("⏳ 正在获取成绩数据...").size(14))
            .padding(20)
            .into();
    }

    match &state.grades {
        Some(grades) => {
            if grades.is_empty() {
                container(text("📭 没有查询到成绩数据").size(14))
                    .padding(20)
                    .into()
            } else {
                let header_row = row![
                    text("课程成绩")
                        .size(18)
                        .width(Length::Fill),
                    button(text("🔄 刷新").size(13))
                        .on_press(Message::FetchGrades)
                        .style(button::text)
                        .padding([4, 8]),
                ]
                .align_y(Alignment::Center);

                let grade_rows: Vec<Element<'_, Message>> = grades
                    .iter()
                    .map(|g| {
                        let score_color = if g.score >= 90 {
                            Color::from_rgb(0.15, 0.7, 0.3)
                        } else if g.score >= 60 {
                            Color::from_rgb(0.15, 0.5, 0.8)
                        } else {
                            Color::from_rgb(0.9, 0.2, 0.2)
                        };

                        container(
                            row![
                                column![
                                    text(&g.course_name).size(14),
                                    text(format!("{} · {} 学分", g.course_type2, g.credit))
                                        .size(11)
                                        .color(Color::from_rgb(0.45, 0.45, 0.45)),
                                ]
                                .spacing(2)
                                .width(Length::Fill),
                                column![
                                    text(format!("{} 分", g.score))
                                        .size(16)
                                        .color(score_color),
                                    text(format!("绩点 {:.1}", g.gpa)).size(11),
                                ]
                                .align_x(Alignment::End)
                                .spacing(1),
                            ]
                            .align_y(Alignment::Center),
                        )
                        .padding([10, 14])
                        .style(|theme: &Theme| {
                            container::Style::default()
                                .background(
                                    theme.extended_palette().background.weak.color,
                                )
                                .border(iced::Border {
                                    radius: 6.0.into(),
                                    width: 0.0,
                                    color: Color::TRANSPARENT,
                                })
                        })
                        .width(Length::Fill)
                        .into()
                    })
                    .collect();

                scrollable(
                    container(column![header_row, column(grade_rows).spacing(8)]).padding(8),
                )
                .into()
            }
        }
        None => {
            let btn = button(
                column![
                    text("📥").size(36),
                    text("获取成绩").size(20),
                    text("点击查询本学期课程成绩")
                        .size(13)
                        .color(Color::from_rgb(0.5, 0.5, 0.5)),
                ]
                .spacing(8)
                .align_x(Alignment::Center),
            )
            .on_press(Message::FetchGrades)
            .padding([32, 56])
            .style(|theme: &Theme, status| {
                let palette = theme.extended_palette();
                let base_bg = palette.background.weak.color;
                button::Style {
                    background: Some(if matches!(status, button::Status::Hovered) {
                        palette.background.strong.color
                    } else {
                        base_bg
                    }
                    .into()),
                    text_color: palette.background.weak.text,
                    border: iced::Border {
                        radius: 12.0.into(),
                        width: 1.5,
                        color: palette.background.strong.color,
                    },
                    ..button::Style::default()
                }
            });

            container(btn)
                .center_x(Length::Fill)
                .center_y(Length::Fill)
                .padding(20)
                .into()
        },
    }
}
