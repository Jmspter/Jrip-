use std::{fs, path::{PathBuf}, process::Command};

use iced::{
    Border, Element,
    Length::Fill,
    Shadow, Task,
    widget::{button, column, horizontal_rule, row, text},
    window,
};

#[derive(Debug)]
struct AppState {
    current_dir: PathBuf,
    current_files: Vec<(String, bool)>,
    popup: Option<String>
}

impl Default for AppState {
    fn default() -> Self {
        let current_dir = std::env::current_dir().unwrap();
        let current_files: Vec<(String, bool)> = get_files(&current_dir);
        AppState {
            current_dir,
            current_files,
            popup: None,
        }
    }
}

#[derive(Debug, Clone)]
enum Message {
    Exit,
    CD(PathBuf),
    JRIP(PathBuf),
    ClosePopup,
}

fn update(state: &mut AppState, message: Message) -> Task<Message> {
    match message {
        Message::Exit => window::get_latest().and_then(window::close),
        Message::CD(path_buf) => {
            state.current_dir = path_buf;
            state.current_files = get_files(&state.current_dir);
            Task::none()
        }
        Message::JRIP(path_buf) => {
            if let Some(parent) = path_buf.parent() {
                let mut new_file = parent.to_path_buf();
                new_file.push("output.mp3");

                if let Ok(output) = Command::new("ffmpeg")
                    .args([
                        "-i",
                        path_buf.to_str().unwrap_or("/home"),
                        "-y",
                        new_file.to_str().unwrap_or("/home"),
                    ])
                    .status()
                {
                    if output.success() {
                        state.popup = Some(String::from("Audio extracted successfully!"));
                    } else {
                        state.popup = Some(String::from("Failed to extract audio."));
                    }
                }
            }
            Task::none()
        }
        Message::ClosePopup => {
            state.popup = None;
            Task::none()
        }
    }
}

fn view(state: &AppState) -> Element<Message> {
    let mut content = column![
        row![
            text(state.current_dir.to_str().unwrap_or("unknown directory"))
                .size(20)
                .width(Fill),
            button(text("Up").size(14))
                .padding([6, 12])
                .style(macos_button_style)
                .on_press(Message::CD(
                (state
                    .current_dir
                    .parent()
                    .unwrap_or(&state.current_dir)
                    .to_path_buf())
            )),
            button(text("Exit").size(14))
                .padding([6, 12])
                .style(macos_button_style)
                .on_press(Message::Exit)
        ]
        .align_y(iced::Alignment::Center)
        .spacing(12)
    ]
    .spacing(10)
    .padding(20);

    content = content.push(horizontal_rule(1));

    if let Some(pat) = &state.popup {
        content = content.push(
            row![
                text(pat).width(Fill).size(14),
                button(text("Close").size(14))
                    .padding([6, 12])
                    .style(macos_button_style)
                    .on_press(Message::ClosePopup)
            ]
            .align_y(iced::Alignment::Center)
            .spacing(12)
            .padding(10)
        );
        content = content.push(horizontal_rule(1));
    }

    let mut files_col = column![].spacing(4);

    for file in &state.current_files {
        let file_name = text(&file.0).size(14);
        let mut file_path = state.current_dir.clone();
        file_path.push(&file.0);
        
        if file.1 {
            files_col = files_col.push(
                button(row![text(">").size(16), file_name].spacing(8))
                    .width(Fill)
                    .padding(8)
                    .style(dir_button_style)
                    .on_press(Message::CD(file_path)),
            );
        } else {
            files_col = files_col.push(
                row![
                    row![text("-").size(16), file_name].spacing(8).width(Fill),
                    button(text("Jrip").size(12))
                        .padding([4, 10])
                        .style(macos_primary_button_style)
                        .on_press(Message::JRIP(file_path))
                ]
                .align_y(iced::Alignment::Center)
                .padding(8)
            );
        }
    }
    
    content = content.push(iced::widget::scrollable(files_col));
    content.into()
}

fn dir_button_style(theme: &iced::Theme, status: button::Status) -> button::Style {
    match status {
        button::Status::Hovered => button::Style {
            background: Some(iced::Background::Color(iced::Color::from_rgba(0.0, 0.0, 0.0, 0.05))),
            text_color: iced::Color::BLACK,
            border: Border {
                radius: 6.0.into(),
                ..Border::default()
            },
            ..button::Style::default()
        },
        _ => button::Style {
            background: None,
            text_color: iced::Color::BLACK,
            border: Border::default(),
            shadow: Shadow::default(),
        },
    }
}

fn macos_button_style(_theme: &iced::Theme, status: button::Status) -> button::Style {
    let base = button::Style {
        background: Some(iced::Background::Color(iced::Color::WHITE)),
        text_color: iced::Color::BLACK,
        border: Border {
            radius: 6.0.into(),
            width: 1.0,
            color: iced::Color::from_rgb(0.85, 0.85, 0.85),
        },
        shadow: Shadow {
            color: iced::Color::from_rgba(0.0, 0.0, 0.0, 0.05),
            offset: iced::Vector::new(0.0, 1.0),
            blur_radius: 2.0,
        },
    };
    
    match status {
        button::Status::Hovered => button::Style {
            background: Some(iced::Background::Color(iced::Color::from_rgb(0.98, 0.98, 0.98))),
            border: Border {
                color: iced::Color::from_rgb(0.8, 0.8, 0.8),
                ..base.border
            },
            ..base
        },
        button::Status::Pressed => button::Style {
            background: Some(iced::Background::Color(iced::Color::from_rgb(0.95, 0.95, 0.95))),
            ..base
        },
        _ => base,
    }
}

fn macos_primary_button_style(_theme: &iced::Theme, status: button::Status) -> button::Style {
    let blue = iced::Color::from_rgb(0.0, 0.48, 1.0);
    let base = button::Style {
        background: Some(iced::Background::Color(blue)),
        text_color: iced::Color::WHITE,
        border: Border {
            radius: 6.0.into(),
            ..Border::default()
        },
        shadow: Shadow::default(),
    };

    match status {
        button::Status::Hovered => button::Style {
            background: Some(iced::Background::Color(iced::Color::from_rgb(0.1, 0.5, 1.0))),
            ..base
        },
        button::Status::Pressed => button::Style {
            background: Some(iced::Background::Color(iced::Color::from_rgb(0.0, 0.4, 0.9))),
            ..base
        },
        _ => base,
    }
}

fn main() -> iced::Result {
    iced::application("Jrip", update, view)
        .theme(|_s| iced::Theme::Light)
        .run()
}

fn get_files(path: &PathBuf) -> Vec<(String, bool)> {
    let mut dirs = Vec::default();
    let mut files = Vec::default();

    if let Ok(read_dir) = fs::read_dir(path) {
        for read in read_dir {
            if let Ok(dir_entry) = read {
                if let Some(name) = dir_entry.file_name().to_str() {
                    if dir_entry.path().is_dir() {
                        dirs.push((name.to_string(), true));
                    } else {
                        if name.ends_with("mkv") {
                            files.push((name.to_string(), false));
                        }
                    }
                }
            }
        }
    }

    dirs.append(&mut files);
    dirs
}
