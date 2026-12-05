mod player_state;

use chrono::Local;
use iced::time;
use iced::widget::{column, container, mouse_area, row, text};
use iced::window;
use iced::{Alignment, Background, Color, Element, Length, Point, Size, Subscription, Theme};
use std::time::Duration;

pub fn main() -> iced::Result {
    iced::application(
        "Aurore-At a Glance",
        AtAGlance::update,
        AtAGlance::view,
    )
    .subscription(AtAGlance::subscription)
    .style(|_state, _theme| iced::application::Appearance {
        background_color: Color::TRANSPARENT,
        text_color: Color::WHITE,
    })
    .window(window::Settings {
        size: Size::new(460.0, 110.0),
        position: window::Position::Specific(Point::new(36.0, 48.0)),
        decorations: false,
        transparent: true,
        resizable: false,
        level: window::Level::AlwaysOnBottom,
        ..Default::default()
    })
    .run()
}

struct AtAGlance {
    now_date: String,
    now_time: String,
    player: Option<player_state::PlayerState>,
    show_media: bool,
}

impl Default for AtAGlance {
    fn default() -> Self {
        let (date, time) = Self::current_datetime();
        Self {
            now_date: date,
            now_time: time,
            player: player_state::read_fresh(),
            show_media: false,
        }
    }
}

#[derive(Debug, Clone)]
enum Message {
    Tick,
    ToggleView,
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let head: String = s.chars().take(max).collect();
        format!("{head}…")
    }
}

impl AtAGlance {
    fn current_datetime() -> (String, String) {
        let now = Local::now();
        let weekday = match now.format("%u").to_string().as_str() {
            "1" => "月",
            "2" => "火",
            "3" => "水",
            "4" => "木",
            "5" => "金",
            "6" => "土",
            "7" => "日",
            _ => "",
        };
        let date = format!("{} ({})", now.format("%m月%d日"), weekday);
        let time = now.format("%H:%M").to_string();
        (date, time)
    }

    fn subscription(&self) -> Subscription<Message> {
        // 1秒ごとに時刻と再生状態を読む（どちらも軽い処理）
        time::every(Duration::from_secs(1)).map(|_| Message::Tick)
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::Tick => {
                let (date, time) = Self::current_datetime();
                self.now_date = date;
                self.now_time = time;
                self.player = player_state::read_fresh();
            }
            Message::ToggleView => {
                self.show_media = !self.show_media;
            }
        }
    }

    // 2行目（メディア）: 再生中か一時停止中なら曲名と再生位置
    fn media_line(&self) -> Element<Message> {
        match &self.player {
            Some(s) if s.status != "stopped" => {
                let label = if s.status == "playing" {
                    "再生中"
                } else {
                    "一時停止"
                };
                row![
                    text("♪").size(15).color(Color::from_rgb(0.20, 0.83, 0.60)),
                    text(format!(
                        "{}  {}:{:02}  {}",
                        truncate(&s.title, 36),
                        s.elapsed_secs / 60,
                        s.elapsed_secs % 60,
                        label
                    ))
                    .size(15)
                    .color(Color::from_rgba(0.95, 0.97, 1.0, 0.92)),
                ]
                .spacing(8)
                .align_y(Alignment::Center)
                .into()
            }
            _ => row![
                text("♪").size(15).color(Color::from_rgb(0.20, 0.83, 0.60)),
                text("再生していません")
                    .size(15)
                    .color(Color::from_rgba(0.95, 0.97, 1.0, 0.60)),
            ]
            .spacing(8)
            .align_y(Alignment::Center)
            .into(),
        }
    }

    // 2行目（通常）: 天気の記号と Norrsken の名前
    fn default_line(&self) -> Element<Message> {
        row![
            text("☀").size(15).color(Color::from_rgb(0.98, 0.80, 0.25)),
            text("Norrsken Linux (A m2 T)")
                .size(15)
                .color(Color::from_rgba(0.95, 0.97, 1.0, 0.90)),
        ]
        .spacing(8)
        .align_y(Alignment::Center)
        .into()
    }

    fn view(&self) -> Element<Message> {
        // 1行目: 日付と時刻
        let primary_line = text(format!("{}  {}", self.now_date, self.now_time))
            .size(24)
            .color(Color::from_rgb(0.98, 0.99, 1.0));

        // 2行目: クリックで通常表示とメディア表示を切り替える
        let secondary_content = if self.show_media {
            self.media_line()
        } else {
            self.default_line()
        };

        let content = column![primary_line, secondary_content]
            .spacing(6)
            .align_x(Alignment::Start);

        let body = container(content)
            .padding(12)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(|_theme: &Theme| container::Style {
                background: Some(Background::Color(Color::TRANSPARENT)),
                ..Default::default()
            });

        mouse_area(body).on_press(Message::ToggleView).into()
    }
}
