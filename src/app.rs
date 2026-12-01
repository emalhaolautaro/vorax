use crate::composure::Composure;
use crate::config::VoraxConfig;
use crate::config::display::{Language, TempUnit};
use crate::i18n;
use crate::mood::{Mood, evaluate_mood};
use crate::sprites::SpriteSet;
use crate::system::{DetailData, PowerProfile, SystemMonitor, SystemStats, set_power_profile};
use crate::ui;
use crate::ui::detail::DetailModule;
use crate::ui::settings::SettingsTab;
use cosmic::app::{Core, Task};
use cosmic::iced::platform_specific::shell::wayland::commands::popup::{destroy_popup, get_popup};
use cosmic::iced::{Limits, Subscription, time, window};
use cosmic::{Application, Element};
use std::time::Duration;

#[derive(Debug, Clone, Copy)]
pub enum MetricId {
    Cpu,
    Ram,
    Gpu,
    Network,
    Disk,
    Battery,
}

#[derive(Debug, Clone, Copy)]
pub enum ThresholdId {
    CpuScared,
    RamDizzy,
    TempMelted,
    BatteryTired,
    BatteryScared,
    UptimeTired,
}

/// Eventos que modifican la configuración persistente (`~/.config/vorax/config.toml`).
#[derive(Debug, Clone)]
pub enum ConfigMsg {
    SetLanguage(Language),
    SetTempUnit(TempUnit),
    SetIdleSecs(u64),
    SetPopupSecs(u64),
    ToggleMetric(MetricId),
    AdjustThreshold(ThresholdId, i32),
    ResetDefaults,
}

/// Todos los eventos que pueden ocurrir en el applet (arquitectura Elm).
#[derive(Debug, Clone)]
pub enum Message {
    TogglePopup,
    ClosePopup,
    PopupClosed(window::Id),
    ToggleSettings,
    SelectSettingsTab(SettingsTab),
    OpenDetail(DetailModule),
    CloseDetail,
    SetPowerProfile(PowerProfile),
    Tick,
    SetManualMood(Option<Mood>),
    Config(ConfigMsg),
}

/// Estado completo del applet en memoria.
pub struct VoraxApplet {
    core: Core,
    config: VoraxConfig,
    composure: Composure,
    popup: Option<window::Id>,
    show_settings: bool,
    settings_tab: SettingsTab,
    active_detail: Option<DetailModule>,
    detail_data: Option<DetailData>,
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

        if popup_open {
            self.refresh_active_detail();
        }
    }

    fn refresh_active_detail(&mut self) {
        self.detail_data = match self.active_detail {
            Some(DetailModule::Cpu) => Some(DetailData::Cpu(self.monitor.sample_cpu_detail())),
            Some(DetailModule::Ram) => Some(DetailData::Ram(self.monitor.sample_ram_detail())),
            Some(DetailModule::Gpu) => {
                Some(DetailData::Gpu(self.monitor.sample_gpu_detail(&self.composure)))
            }
            Some(DetailModule::Network) => {
                Some(DetailData::Network(self.monitor.sample_net_detail(&self.composure)))
            }
            Some(DetailModule::Disk) => {
                Some(DetailData::Disk(self.monitor.sample_disk_detail(&self.composure)))
            }
            Some(DetailModule::Battery) => Some(DetailData::Battery(
                self.monitor.sample_battery_detail(&self.composure),
            )),
            None => None,
        };
    }

    fn clear_detail(&mut self) {
        self.active_detail = None;
        self.detail_data = None;
        self.monitor.reset_cpu_detail();
    }

    fn apply_config(&mut self, msg: ConfigMsg) {
        match msg {
            ConfigMsg::SetLanguage(lang) => self.config.display.language = lang,
            ConfigMsg::SetTempUnit(unit) => self.config.display.temp_unit = unit,
            ConfigMsg::SetIdleSecs(s) => self.config.polling.idle_secs = s.clamp(1, 60),
            ConfigMsg::SetPopupSecs(s) => self.config.polling.popup_secs = s.clamp(1, 30),
            ConfigMsg::ToggleMetric(id) => {
                let m = &mut self.config.metrics;
                match id {
                    MetricId::Cpu => m.cpu = !m.cpu,
                    MetricId::Ram => m.ram = !m.ram,
                    MetricId::Gpu => m.gpu = !m.gpu,
                    MetricId::Network => m.network = !m.network,
                    MetricId::Disk => m.disk = !m.disk,
                    MetricId::Battery => m.battery = !m.battery,
                }
            }
            ConfigMsg::AdjustThreshold(id, delta) => {
                let t = &mut self.config.thresholds;
                match id {
                    ThresholdId::CpuScared => {
                        t.cpu_scared = (t.cpu_scared + delta as f32).clamp(30.0, 99.0);
                    }
                    ThresholdId::RamDizzy => {
                        t.ram_dizzy = (t.ram_dizzy + delta as f32).clamp(30.0, 99.0);
                    }
                    ThresholdId::TempMelted => {
                        t.temp_melted_c = (t.temp_melted_c + delta as f32).clamp(45.0, 100.0);
                    }
                    ThresholdId::BatteryTired => {
                        let v = (t.battery_tired as i32 + delta).clamp(10, 80) as u8;
                        t.battery_tired = v.max(t.battery_scared.saturating_add(5));
                    }
                    ThresholdId::BatteryScared => {
                        let v = (t.battery_scared as i32 + delta).clamp(5, 50) as u8;
                        t.battery_scared = v.min(t.battery_tired.saturating_sub(5));
                    }
                    ThresholdId::UptimeTired => {
                        t.uptime_tired_hours =
                            (t.uptime_tired_hours as i32 + delta).clamp(1, 48) as u64;
                    }
                }
            }
            ConfigMsg::ResetDefaults => {
                self.config = VoraxConfig::default();
            }
        }
        let _ = self.config.save();
        self.refresh_stats();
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
        let composure = Composure::detect();
        let mut monitor = SystemMonitor::new();
        let stats = monitor.sample(false, &config.metrics);
        let (auto_mood, auto_reason) = evaluate_mood(&stats, &config.thresholds, &config.display);

        let app = Self {
            core,
            config,
            composure,
            popup: None,
            show_settings: false,
            settings_tab: SettingsTab::default(),
            active_detail: None,
            detail_data: None,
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
                    self.clear_detail();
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
                    .max_height(680.0);

                get_popup(popup_settings)
            }
            Message::ClosePopup => {
                self.show_settings = false;
                self.clear_detail();
                if let Some(id) = self.popup.take() {
                    return destroy_popup(id);
                }
                Task::none()
            }
            Message::PopupClosed(id) => {
                if self.popup.as_ref() == Some(&id) {
                    self.popup = None;
                    self.show_settings = false;
                    self.clear_detail();
                }
                Task::none()
            }
            Message::ToggleSettings => {
                self.show_settings = !self.show_settings;
                Task::none()
            }
            Message::SelectSettingsTab(tab) => {
                self.settings_tab = tab;
                Task::none()
            }
            Message::OpenDetail(module) => {
                self.active_detail = Some(module);
                self.refresh_active_detail();
                Task::none()
            }
            Message::CloseDetail => {
                self.clear_detail();
                Task::none()
            }
            Message::SetPowerProfile(profile) => {
                set_power_profile(self.composure.power_profiles, profile);
                self.refresh_active_detail();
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
            Message::Config(cfg_msg) => {
                self.apply_config(cfg_msg);
                Task::none()
            }
        }
    }

    fn view(&self) -> Element<'_, Self::Message> {
        ui::panel_button(&self.core, &self.sprites, self.active_mood())
    }

    fn view_window(&self, _id: window::Id) -> Element<'_, Self::Message> {
        ui::popup(ui::PopupCtx {
            core: &self.core,
            sprites: &self.sprites,
            config: &self.config,
            composure: &self.composure,
            stats: &self.stats,
            mood: self.active_mood(),
            reason: self.active_reason(),
            manual_mood: self.manual_mood,
            show_settings: self.show_settings,
            settings_tab: self.settings_tab,
            active_detail: self.active_detail,
            detail_data: self.detail_data.as_ref(),
        })
    }

    fn style(&self) -> Option<cosmic::iced::theme::Style> {
        Some(cosmic::applet::style())
    }
}
