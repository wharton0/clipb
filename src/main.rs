
//clipboard for daily use, with a simple GUI
// This is a simple clipboard manager that allows you to store and retrieve key-value pairs.
// iced 0.13.1-compatible version of the clipboard helper
// author: Wharton

use iced::widget::{button, column, container, row, scrollable, text, text_input, text_editor, Space};
use iced::{Element, Length, Task, Alignment}; // 确保导入 Alignment

use std::collections::BTreeMap;
use std::path::PathBuf;

const DATA_FILE: &str = "clipboard_data.json";

pub fn main() -> iced::Result {
    iced::application("Clipboard Assistant", ClipboardApp::update, ClipboardApp::view)
        .window_size((200.0, 700.0))
        .run_with(ClipboardApp::new)
}

struct ClipboardApp {
    entries: BTreeMap<String, String>,
    view_state: ViewState,
    error_message: Option<String>,
    clipboard: arboard::Clipboard,
    text_content: text_editor::Content,  // 单独存储text_editor内容
}

#[derive(Debug, Clone)]
enum ViewState {
    Main,
    Adding { new_key: String, new_value: String },
}

#[derive(Debug, Clone)]
enum Message {
    EntryClicked(String),
    DeleteEntry(String),
    AddClicked,
    SaveNewEntry,
    CancelAdd,
    NewKeyChanged(String),
    NewValueChanged(text_editor::Action),
    DataLoaded(Result<BTreeMap<String, String>, String>),
    DataSaved(Result<(), String>),
}

impl ClipboardApp {
    fn new() -> (Self, Task<Message>) {
        (
            Self {
                entries: BTreeMap::new(),
                view_state: ViewState::Main,
                error_message: None,
                clipboard: arboard::Clipboard::new().expect("Failed to initialize clipboard"),
                text_content: text_editor::Content::new(),
            },
            Task::perform(load_data(), Message::DataLoaded),
        )
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::EntryClicked(key) => {
                if let Some(value) = self.entries.get(&key) {
                    if let Err(e) = self.clipboard.set_text(value.clone()) {
                        self.error_message = Some(format!("Failed to copy: {}", e));
                    } else {
                        self.error_message = None;
                    }
                }
            }
            Message::DeleteEntry(key) => {
                self.entries.remove(&key);
                return Task::perform(save_data(self.entries.clone()), Message::DataSaved);
            }
            Message::AddClicked => {
                self.view_state = ViewState::Adding {
                    new_key: String::new(),
                    new_value: String::new(),
                };
                self.text_content = text_editor::Content::new();
            }
            Message::CancelAdd => {
                self.view_state = ViewState::Main;
            }
            Message::SaveNewEntry => {
                if let ViewState::Adding { new_key, new_value: _ } = &self.view_state {
                    let value_text = self.text_content.text();
                    if !new_key.trim().is_empty() && !value_text.trim().is_empty() {
                        self.entries
                            .insert(new_key.trim().to_string(), value_text.trim().to_string());
                        self.view_state = ViewState::Main;
                        return Task::perform(save_data(self.entries.clone()), Message::DataSaved);
                    }
                }
            }
            Message::NewKeyChanged(key) => {
                if let ViewState::Adding { new_key, .. } = &mut self.view_state {
                    *new_key = key;
                }
            }
            Message::NewValueChanged(action) => {
                self.text_content.perform(action);
            }
            Message::DataLoaded(Ok(entries)) => {
                self.entries = entries;
                self.error_message = None;
            }
            Message::DataLoaded(Err(e)) => {
                self.error_message = Some(format!("Failed to load data: {}", e));
            }
            Message::DataSaved(Ok(())) => {
                self.error_message = None;
            }
            Message::DataSaved(Err(e)) => {
                self.error_message = Some(format!("Failed to save data: {}", e));
            }
        }
        Task::none()
    }

    fn view(&self) -> Element<Message> {
        let mut main_content = column![].spacing(10).padding(20);

        if let Some(err) = &self.error_message {
            main_content = main_content.push(text(err).style(|_theme| iced::widget::text::Style {
                color: Some(iced::Color::from_rgb(0.8, 0.2, 0.2)),
            }));
        }

        let view_content = match &self.view_state {
            ViewState::Main => self.view_main(),
            ViewState::Adding { new_key, new_value } => self.view_adding(new_key, new_value),
        };

        main_content = main_content.push(view_content);

        // Wrap the main content in a container for layout
        let main_container = container(main_content)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill);

        // Add the author and version text at the very bottom
        let author_text = text("Author: Wharton w/ AI assist, version :0.1")
            .size(12)
            .style(|_theme| iced::widget::text::Style {
                color: Some(iced::Color::from_rgb(0.5, 0.5, 0.5)), // Grey color for less prominence
            });

        // 将作者信息包裹在 container 中并水平居中
        let centered_author_text = container(author_text)
            .width(Length::Fill) // 让容器填充可用宽度
            .align_x(Alignment::Center); // 使用 align_x 方法进行水平居中

        // Use a top-level column to arrange main_container and author_text
        column![
            main_container,
            Space::new(Length::Fill, Length::Fixed(10.0)), // Add some space above the text
            centered_author_text // 使用居中后的作者文本容器
        ]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    }

    fn view_main(&self) -> Element<Message> {
        let title = text("Daily Paras").size(18);
        let mut entries_column = column![].spacing(5);

        for key in self.entries.keys() {
            let button_text = text(key).width(Length::Fill).size(14);
            let copy_button =
                button(button_text)
                    .width(Length::Fill)
                    .on_press(Message::EntryClicked(key.clone()));
            
            let delete_button = button(text("×").size(16))
                .width(Length::Fixed(30.0))
                .on_press(Message::DeleteEntry(key.clone()))
                .style(|_theme, _status| iced::widget::button::Style {
                    background: Some(iced::Background::Color(iced::Color::from_rgb(0.8, 0.2, 0.2))),
                    text_color: iced::Color::WHITE,
                    ..Default::default()
                });

            let entry_row = row![copy_button, delete_button].spacing(5);
            entries_column = entries_column.push(entry_row);
        }

        let scroll = scrollable(entries_column);

        let add_button_text = text("+ Add New Entry").size(14);
        let add_button = button(add_button_text)
            .width(Length::Fill)
            .on_press(Message::AddClicked);

        column![
            title,
            scroll,
            Space::new(Length::Fill, Length::Fixed(0.0)),
            add_button
        ]
        .spacing(20)
        .into()
    }

    fn view_adding(&self, new_key: &str, _new_value: &str) -> Element<Message> {
        let title = text("Add New Key-Value Pair").size(24);

        let input_hint = text("Hint: For Chinese input, please type elsewhere and paste here. Value supports multiple lines.")
            .size(12)
            .style(|_theme| iced::widget::text::Style {
                color: Some(iced::Color::from_rgb(0.6, 0.6, 0.6)),
            });

        let key_input = text_input("Enter Key", new_key)
            .on_input(Message::NewKeyChanged)
            .padding(10);

        // 支持多行的值输入框
        let value_input = text_editor(&self.text_content)
            .on_action(Message::NewValueChanged)
            .placeholder("Enter Value (supports multiple lines)")
            .height(Length::Fixed(120.0));  // 设置固定高度以便多行显示

        let save_button_text = text("Save").size(14);
        let save_button = button(save_button_text).on_press(Message::SaveNewEntry);

        let cancel_button_text = text("Cancel").size(14);
        let cancel_button = button(cancel_button_text).on_press(Message::CancelAdd);

        let controls = row![cancel_button, save_button].spacing(10);

        column![title, input_hint, key_input, value_input, controls]
            .spacing(15)
            .into()
    }
}

async fn load_data() -> Result<BTreeMap<String, String>, String> {
    let path = PathBuf::from(DATA_FILE);
    if !path.exists() {
        return Ok(BTreeMap::new());
    }
    let content = tokio::fs::read_to_string(path)
        .await
        .map_err(|e| e.to_string())?;
    serde_json::from_str(&content).map_err(|e| e.to_string())
}

async fn save_data(entries: BTreeMap<String, String>) -> Result<(), String> {
    let content = serde_json::to_string_pretty(&entries).map_err(|e| e.to_string())?;
    tokio::fs::write(DATA_FILE, content)
        .await
        .map_err(|e| e.to_string())
}