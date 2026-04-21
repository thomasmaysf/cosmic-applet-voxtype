// SPDX-License-Identifier: GPL-3.0-only

use cosmic::{
    Element, Task, app,
    iced::{self, Alignment, Length, Subscription, window},
    theme,
    widget::{button, column, container, divider, menu_button, padded_control, text},
};
use cosmic::iced::platform_specific::shell::wayland::commands::popup::{destroy_popup, get_popup};
use tokio::process::Command;
use tokio::time::Duration;

const APP_ID: &str = "dev.voxtype.CosmicAppletVoxtype";
const MIC_ICON: &str = "audio-input-microphone-symbolic";

fn main() -> cosmic::iced::Result {
    cosmic::applet::run::<VoxtypeApplet>(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum VoxtypeStatus {
    Idle,
    Recording,
    Unknown,
}

impl VoxtypeStatus {
    fn label(self) -> &'static str {
        match self {
            Self::Idle => "Idle",
            Self::Recording => "Recording",
            Self::Unknown => "Unknown",
        }
    }

    fn is_recording(self) -> bool {
        matches!(self, Self::Recording)
    }
}

#[derive(Debug, Clone)]
enum Message {
    IconClicked,
    PopupToggle,
    PopupStop,
    PollTick,
    PollFinished(Result<VoxtypeStatus, String>),
    CommandFinished(Result<(), String>),
    CloseRequested(window::Id),
}

struct VoxtypeApplet {
    core: cosmic::app::Core,
    popup: Option<window::Id>,
    status: VoxtypeStatus,
}

impl cosmic::Application for VoxtypeApplet {
    type Message = Message;
    type Executor = cosmic::SingleThreadExecutor;
    type Flags = ();

    const APP_ID: &'static str = APP_ID;

    fn init(core: cosmic::app::Core, _flags: ()) -> (Self, app::Task<Self::Message>) {
        (
            Self {
                core,
                popup: None,
                status: VoxtypeStatus::Unknown,
            },
            Task::perform(poll_status(), Message::PollFinished),
        )
    }

    fn core(&self) -> &cosmic::app::Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut cosmic::app::Core {
        &mut self.core
    }

    fn style(&self) -> Option<cosmic::iced_runtime::Appearance> {
        Some(cosmic::applet::style())
    }

    fn update(&mut self, message: Self::Message) -> app::Task<Self::Message> {
        match message {
            Message::IconClicked => {
                let mut tasks = vec![Task::perform(
                    run_voxtype_command(["record", "toggle"]),
                    Message::CommandFinished,
                )];

                if self.popup.is_none() {
                    tasks.push(self.open_popup());
                }

                Task::batch(tasks)
            }
            Message::PopupToggle => Task::perform(
                run_voxtype_command(["record", "toggle"]),
                Message::CommandFinished,
            ),
            Message::PopupStop => Task::perform(
                run_voxtype_command(["record", "cancel"]),
                Message::CommandFinished,
            ),
            Message::PollTick => Task::perform(poll_status(), Message::PollFinished),
            Message::PollFinished(result) => {
                if let Ok(status) = result {
                    self.status = status;
                } else {
                    self.status = VoxtypeStatus::Unknown;
                }
                Task::none()
            }
            Message::CommandFinished(_result) => Task::perform(poll_status(), Message::PollFinished),
            Message::CloseRequested(id) => {
                if self.popup == Some(id) {
                    self.popup = None;
                }
                Task::none()
            }
        }
    }

    fn subscription(&self) -> Subscription<Self::Message> {
        iced::time::every(Duration::from_millis(500)).map(|_| Message::PollTick)
    }

    fn view(&self) -> Element<'_, Self::Message> {
        let mut icon_button = self
            .core
            .applet
            .icon_button(MIC_ICON)
            .on_press(Message::IconClicked);

        if self.status.is_recording() {
            icon_button = icon_button.class(theme::Button::Destructive);
        }

        self.core.applet.autosize_window(icon_button).into()
    }

    fn view_window(&self, id: window::Id) -> Element<'_, Self::Message> {
        if self.popup != Some(id) {
            return container(text("")).into();
        }

        let content = column![
            padded_control(text::body(format!("Status: {}", self.status.label()))),
            padded_control(divider::horizontal::default()),
            menu_button(text::body("Toggle")).on_press(Message::PopupToggle),
            menu_button(text::body("Stop"))
                .class(theme::Button::Destructive)
                .on_press(Message::PopupStop),
        ]
        .spacing(8)
        .align_x(Alignment::Start)
        .padding([8, 0]);

        self.core.applet.popup_container(content).width(220).into()
    }

    fn on_close_requested(&self, id: window::Id) -> Option<Self::Message> {
        Some(Message::CloseRequested(id))
    }
}

impl VoxtypeApplet {
    fn open_popup(&mut self) -> app::Task<Message> {
        let popup_id = window::Id::unique();
        self.popup = Some(popup_id);

        let settings = self.core.applet.get_popup_settings(
            self.core.main_window_id().expect("main window id"),
            popup_id,
            Some((220, 120)),
            None,
            None,
        );

        get_popup(settings)
    }

    #[allow(dead_code)]
    fn close_popup(&mut self) -> app::Task<Message> {
        if let Some(popup_id) = self.popup.take() {
            destroy_popup(popup_id)
        } else {
            Task::none()
        }
    }
}

async fn run_voxtype_command<const N: usize>(args: [&str; N]) -> Result<(), String> {
    let status = Command::new("voxtype")
        .args(args)
        .status()
        .await
        .map_err(|err| format!("failed to run voxtype: {err}"))?;

    if status.success() {
        Ok(())
    } else {
        Err(format!("voxtype exited with status {status}"))
    }
}

async fn poll_status() -> Result<VoxtypeStatus, String> {
    let active_out = Command::new("systemctl")
        .args(["--user", "is-active", "voxtype"])
        .output()
        .await
        .map_err(|err| format!("failed to run systemctl: {err}"))?;

    let active = active_out.status.success()
        && String::from_utf8_lossy(&active_out.stdout).trim() == "active";

    if !active {
        return Ok(VoxtypeStatus::Idle);
    }

    let logs_out = Command::new("journalctl")
        .args(["--user", "-u", "voxtype", "-n", "5", "--no-pager"])
        .output()
        .await
        .map_err(|err| format!("failed to run journalctl: {err}"))?;

    let logs = String::from_utf8_lossy(&logs_out.stdout).to_lowercase();

    Ok(if parse_recording_state(&logs) {
        VoxtypeStatus::Recording
    } else {
        VoxtypeStatus::Idle
    })
}

fn parse_recording_state(logs: &str) -> bool {
    for line in logs.lines().rev() {
        let line = line.trim();

        if line.contains("recording")
            || line.contains("record start")
            || line.contains("start recording")
            || line.contains("ptt active")
        {
            return true;
        }

        if line.contains("idle")
            || line.contains("record stop")
            || line.contains("stopped")
            || line.contains("cancel")
        {
            return false;
        }
    }

    false
}
