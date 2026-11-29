use crate::config::VoraxConfig;
use crate::i18n;
use crate::mood::{Mood, evaluate_mood};
use crate::sprites::SpriteSet;
use crate::system::{SystemMonitor, SystemStats};
use crate::ui;
use cosmic::app::{Core, Task};
use cosmic::iced::platform_specific::shell::wayland::commands::popup::{destroy_popup, get_popup};
use cosmic::iced::{Limits, Subscription, time, window};
use cosmic::{Application, Element};
use std::time::Duration;

/// Todos los eventos que pueden ocurrir en el applet (arquitectura Elm).
#[derive(Debug, Clone)]
pub enum Message {
    TogglePopup,
    ClosePopup,
    PopupClosed(window::Id),
    ToggleSettings,
    Tick,
    SetManualMood(Option<Mood>),
}

/// Estado completo del applet en memoria.
pub struct VoraxApplet {
    core: Core,
    config: VoraxConfig,
    popup: Option<window::Id>,
    show_settings: bool,
    sprites: SpriteSet,
    monitor: SystemMonitor,
    stats: SystemStats,
    auto_mood: Mood,
    auto_reason: String,
    manual_mood: Option<Mood>,
}

impl VoraxApplet {
    fn active_mood(&self) -> Mood {
        self.manual_mood.unwrap_or(self.auto_mood)
    }

    fn active_reason(&self) -> String {
        if let Some(m) = self.manual_mood {
            i18n::manual_reason(self.config.display.language, m)
        } else {
            self.auto_reason.clone()
        }
    }

    fn refresh_stats(&mut self) {
        let popup_open = self.popup.is_some();
        self.stats = self.monitor.sample(popup_open, &self.config.metrics);
        let (mood, reason) =
            evaluate_mood(&self.stats, &self.config.thresholds, &self.config.display);
        self.auto_mood = mood;
        self.auto_reason = reason;
    }
}

impl Application for VoraxApplet {
    type Executor = cosmic::SingleThreadExecutor;
    type Flags = ();
    type Message = Message;

    const APP_ID: &'static str = "io.github.emalhaolautaro.Vorax";

    fn core(&self) -> &Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut Core {
        &mut self.core
    }

    fn init(core: Core, _flags: Self::Flags) -> (Self, Task<Self::Message>) {
        let config = VoraxConfig::load();
        let mut monitor = SystemMonitor::new();
        let stats = monitor.sample(false, &config.metrics);
        let (auto_mood, auto_reason) = evaluate_mood(&stats, &config.thresholds, &config.display);

        let app = Self {
            core,
            config,
            popup: None,
            show_settings: false,
            sprites: SpriteSet::load(),
            monitor,
            stats,
            auto_mood,
            auto_reason,
            manual_mood: None,
        };
        (app, Task::none())
    }

    fn on_close_requested(&self, id: window::Id) -> Option<Self::Message> {
        Some(Message::PopupClosed(id))
    }

    fn subscription(&self) -> Subscription<Self::Message> {
        let secs = if self.popup.is_some() {
            self.config.polling.effective_popup_secs()
        } else {
            self.config.polling.effective_idle_secs()
        };
        time::every(Duration::from_secs(secs)).map(|_| Message::Tick)
    }

    fn update(&mut self, message: Self::Message) -> Task<Self::Message> {
        match message {
            Message::TogglePopup => {
                if let Some(id) = self.popup.take() {
                    self.show_settings = false;
                    return destroy_popup(id);
                }

                let new_id = window::Id::unique();
                self.popup.replace(new_id);
                self.refresh_stats();

                let mut popup_settings = self.core.applet.get_popup_settings(
                    self.core.main_window_id().unwrap(),
                    new_id,
                    None,
                    None,
                    None,
                );
                popup_settings.positioner.size_limits = Limits::NONE
                    .min_width(680.0)
                    .max_width(680.0)
                    .min_height(260.0)
                    .max_height(560.0);

                get_popup(popup_settings)
            }
            Message::ClosePopup => {
                self.show_settings = false;
                if let Some(id) = self.popup.take() {
                    return destroy_popup(id);
                }
                Task::none()
            }
            Message::PopupClosed(id) => {
                if self.popup.as_ref() == Some(&id) {
                    self.popup = None;
                    self.show_settings = false;
                }
                Task::none()
            }
            Message::ToggleSettings => {
                self.show_settings = !self.show_settings;
                Task::none()
            }
            Message::Tick => {
                self.refresh_stats();
                Task::none()
            }
            Message::SetManualMood(mood) => {
                self.manual_mood = mood;
                Task::none()
            }
        }
    }

    fn view(&self) -> Element<'_, Self::Message> {
        ui::panel_button(&self.core, &self.sprites, self.active_mood())
    }

    fn view_window(&self, _id: window::Id) -> Element<'_, Self::Message> {
        ui::popup(
            &self.core,
            &self.sprites,
            &self.config,
            &self.stats,
            self.active_mood(),
            self.active_reason(),
            self.manual_mood,
            self.show_settings,
        )
    }

    fn style(&self) -> Option<cosmic::iced::theme::Style> {
        Some(cosmic::applet::style())
    }
}
