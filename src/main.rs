use iced::keyboard::{self, key};
use iced::widget::{button, column, text};
use iced::{window, Size};
use iced::{Element, Subscription, Task};

mod wayland_adapter;
use wayland_adapter::WaylandAdapter;

const ROW_HEIGHT: f32 = 50.0;
const ROW_WIDTH: f32 = 420.0;
const ROW_SPACING: f32 = 4.0;
const WINDOW_PADDING: f32 = 12.0;

struct Switcher {
    wayland: WaylandAdapter,
    selected: usize,
}

#[derive(Debug, Clone)]
enum Message {
    Activate(usize),
    Tab { backwards: bool },
    Exit,
}

pub fn main() -> iced::Result {
    let switcher = move || Switcher {
        wayland: WaylandAdapter::connect(),
        selected: 0,
    };

    let count = switcher().wayland.windows().len();
    let height = if count == 0 {
        WINDOW_PADDING * 2.0
    } else {
        count as f32 * ROW_HEIGHT + (count - 1) as f32 * ROW_SPACING + WINDOW_PADDING * 2.0
    };

    iced::application(switcher, Switcher::update, Switcher::view)
        .subscription(Switcher::subscription)
        .window(window::Settings {
            decorations: false,
            resizable: false,
            size: Size::new(ROW_WIDTH, height),
            ..Default::default()
        })
        .run()
}

impl Switcher {
    fn subscription(&self) -> Subscription<Message> {
        keyboard::listen().filter_map(|event| match event {
            keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(key::Named::Tab),
                modifiers,
                ..
            } => Some(Message::Tab {
                backwards: modifiers.shift(),
            }),

            keyboard::Event::KeyReleased { key, .. }
                if key == keyboard::Key::Named(key::Named::Alt) =>
            {
                Some(Message::Exit)
            }
            _ => None,
        })
    }

    fn update(switcher: &mut Switcher, message: Message) -> Task<Message> {
        match message {
            Message::Activate(index) => {
                switcher.wayland.activate(index);
                Task::none()
            }
            Message::Tab { backwards } => {
                let count = switcher.wayland.windows().len();

                switcher.selected = if backwards {
                    switcher.selected.checked_sub(1).unwrap_or(count - 1)
                } else {
                    (switcher.selected + 1) % count
                };

                Task::none()
            }
            Message::Exit => {
                switcher.wayland.activate(switcher.selected);
                window::latest().and_then(window::close)
            }
        }
    }

    fn view(switcher: &Switcher) -> Element<'_, Message> {
        let window_rows = switcher
            .wayland
            .windows()
            .iter()
            .enumerate()
            .map(|(index, (_, w))| {
                let marker = if index == switcher.selected {
                    "▶ "
                } else {
                    "  "
                };

                button(text(format!("{marker}{} — {}", w.app_id, w.title)))
                    .on_press(Message::Activate(index))
                    .width(iced::Length::Fill)
                    .height(ROW_HEIGHT)
                    .padding([4, 8])
                    .into()
            });

        column![column(window_rows).spacing(ROW_SPACING)]
            .padding(WINDOW_PADDING)
            .into()
    }
}
