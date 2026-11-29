use crate::icons;
use crate::mood::{Mood, evaluate_mood};
use crate::system::{SystemMonitor, SystemStats, format_rate, format_uptime};
use cosmic::app::{Core, Task};
use cosmic::iced::platform_specific::shell::wayland::commands::popup::{destroy_popup, get_popup};
use cosmic::iced::widget::canvas::{self, Canvas, Frame, Geometry, Path, Stroke};
use cosmic::iced::widget::image::FilterMethod;
use cosmic::iced::{
    Alignment, Border, Color, ContentFit, Length, Limits, Point, Rectangle, Subscription, time,
    window,
};
use cosmic::widget::{Column, Row, Space, button, container, divider, icon, image, text};
use cosmic::{Application, Element, Renderer, Theme, theme};
use std::time::Duration;

/// Embebemos los 6 sprites PNG directo dentro del binario al compilar.
struct SpriteSet {
    idle: image::Handle,
    melted: image::Handle,
    dizzy: image::Handle,
    tired: image::Handle,
    scared: image::Handle,
    sleep: image::Handle,
}

impl SpriteSet {
    fn load() -> Self {
        Self {
            idle: image::Handle::from_bytes(include_bytes!("../assets/idle.png").as_slice()),
            melted: image::Handle::from_bytes(include_bytes!("../assets/melted.png").as_slice()),
            dizzy: image::Handle::from_bytes(include_bytes!("../assets/dizzy.png").as_slice()),
            tired: image::Handle::from_bytes(include_bytes!("../assets/tired.png").as_slice()),
            scared: image::Handle::from_bytes(include_bytes!("../assets/scared.png").as_slice()),
            sleep: image::Handle::from_bytes(include_bytes!("../assets/sleep.png").as_slice()),
        }
    }

    fn for_mood(&self, mood: Mood) -> image::Handle {
        match mood {
            Mood::Idle => self.idle.clone(),
            Mood::Melted => self.melted.clone(),
            Mood::Dizzy => self.dizzy.clone(),
            Mood::Tired => self.tired.clone(),
            Mood::Scared => self.scared.clone(),
            Mood::Sleep => self.sleep.clone(),
        }
    }
}

/// Gráfico sparkline liviano dibujado con `iced::widget::canvas` usando el color de acento del tema.
struct Sparkline {
    points: Vec<f32>,
    use_accent: bool,
}

impl canvas::Program<Message, Theme, Renderer> for Sparkline {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        theme: &Theme,
        bounds: Rectangle,
        _cursor: cosmic::iced::mouse::Cursor,
    ) -> Vec<Geometry<Renderer>> {
        let mut frame = Frame::new(renderer, bounds.size());
        let c = theme.cosmic();

        let line_color: Color = if self.use_accent {
            c.accent_color().into()
        } else {
            let mut acc: Color = c.accent_color().into();
            // Tono ligeramente más suave para diferenciar red de disco manteniendo armonía
            acc.a = 0.72;
            acc
        };

        let n = self.points.len();
        if n >= 2 {
            let max_val = self
                .points
                .iter()
                .copied()
                .fold(0.5_f32, f32::max);
            let pad_y = 3.0;
            let usable_h = (bounds.height - pad_y * 2.0).max(1.0);
            let step_x = bounds.width / (n - 1) as f32;

            let path = Path::new(|b| {
                for (i, &val) in self.points.iter().enumerate() {
                    let x = i as f32 * step_x;
                    let norm = (val / max_val).clamp(0.0, 1.0);
                    let y = bounds.height - pad_y - norm * usable_h;
                    if i == 0 {
                        b.move_to(Point::new(x, y));
                    } else {
                        b.line_to(Point::new(x, y));
                    }
                }
            });

            frame.stroke(
                &path,
                Stroke::default()
                    .with_color(line_color)
                    .with_width(1.8),
            );
        }

        vec![frame.into_geometry()]
    }
}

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
            format!("{} (manual)", m.label())
        } else {
            self.auto_reason.clone()
        }
    }

    fn refresh_stats(&mut self) {
        let include_gpu = self.popup.is_some();
        self.stats = self.monitor.sample(include_gpu);
        let (mood, reason) = evaluate_mood(&self.stats);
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
        let mut monitor = SystemMonitor::new();
        let stats = monitor.sample(false);
        let (auto_mood, auto_reason) = evaluate_mood(&stats);

        let app = Self {
            core,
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
        // Cuando el popup está abierto refresca cada 2s para sparklines suaves; cerrado cada 3s.
        let secs = if self.popup.is_some() { 2 } else { 3 };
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
                    .min_width(430.0)
                    .max_width(430.0)
                    .min_height(320.0)
                    .max_height(600.0);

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

    /// Lo que se dibuja en el panel de COSMIC: tu sprite nítido.
    fn view(&self) -> Element<'_, Self::Message> {
        let (w, h) = self.core.applet.suggested_size(false);
        let size = w.max(h).max(20) as f32;

        let sprite = image(self.sprites.for_mood(self.active_mood()))
            .width(Length::Fixed(size))
            .height(Length::Fixed(size))
            .content_fit(ContentFit::Contain)
            .filter_method(FilterMethod::Nearest);

        let (pad_h, pad_v) = self.core.applet.suggested_padding(false);
        let btn = button::custom(sprite)
            .padding([pad_v, pad_h])
            .class(theme::Button::AppletIcon)
            .on_press(Message::TogglePopup);

        self.core.applet.autosize_window(btn).into()
    }

    /// Popup inspirado en `boceto.png`, respetando 100% los colores y acento del tema COSMIC.
    fn view_window(&self, _id: window::Id) -> Element<'_, Self::Message> {
        let mood = self.active_mood();

        // ── 1. Header: mini sprite + "VØRAX" + ⚙ + ✕ ────────────────────────
        let mini_icon = image(self.sprites.idle.clone())
            .width(Length::Fixed(20.0))
            .height(Length::Fixed(20.0))
            .content_fit(ContentFit::Contain)
            .filter_method(FilterMethod::Nearest);

        let settings_btn = button::icon(icon::from_name("emblem-system-symbolic"))
            .extra_small()
            .on_press(Message::ToggleSettings);

        let close_btn = button::icon(icon::from_name("window-close-symbolic"))
            .extra_small()
            .on_press(Message::ClosePopup);

        let header = Row::new()
            .spacing(8)
            .align_y(Alignment::Center)
            .push(mini_icon)
            .push(text::title4("VØRAX"))
            .push(Space::new().width(Length::Fill))
            .push(settings_btn)
            .push(close_btn);

        // ── 2. Hero: personaje grande + burbuja de diálogo ──────────────────
        let hero_sprite = image(self.sprites.for_mood(mood))
            .width(Length::Fixed(80.0))
            .height(Length::Fixed(80.0))
            .content_fit(ContentFit::Contain)
            .filter_method(FilterMethod::Nearest);

        let speech_bubble = container(text::body(self.active_reason()))
            .padding([10, 14])
            .width(Length::Fill)
            .class(theme::Container::custom(|t| {
                let c = t.cosmic();
                let bg: Color = c.primary_container_color().into();
                let mut border_col: Color = c.on_bg_color().into();
                border_col.a = 0.22;
                cosmic::iced::widget::container::Style {
                    background: Some(bg.into()),
                    border: Border {
                        color: border_col,
                        width: 1.0,
                        radius: 14.0.into(),
                    },
                    ..Default::default()
                }
            }));

        let hero = Row::new()
            .spacing(14)
            .padding([4, 6])
            .align_y(Alignment::Center)
            .push(hero_sprite)
            .push(speech_bubble);

        // ── 3. Grilla 2×3 de tarjetas de telemetría ─────────────────────────
        // Fila 1: CPU | RAM (+ Swap)
        let cpu_temp = self
            .stats
            .temp_celsius
            .map(|t| format!("{t:.0}°C"))
            .unwrap_or_default();
        let cpu_card = bar_card(
            icons::cpu(),
            "CPU",
            format!("{:.0}%", self.stats.cpu_percent),
            cpu_temp,
            None,
            self.stats.cpu_percent / 100.0,
        );

        let swap_line = if self.stats.swap_total_gb > 0.05 {
            Some(format!(
                "Swap {:.1} / {:.0} GB",
                self.stats.swap_used_gb, self.stats.swap_total_gb
            ))
        } else {
            None
        };
        let ram_card = bar_card(
            icons::ram(),
            "RAM",
            format!("{:.1} / {:.0} GB", self.stats.ram_used_gb, self.stats.ram_total_gb),
            String::new(),
            swap_line,
            self.stats.ram_percent / 100.0,
        );

        // Fila 2: GPU | VRAM
        let (gpu_val, gpu_right, gpu_frac) = match self.stats.gpu_percent {
            Some(pct) => (
                format!("{pct:.0}%"),
                self.stats
                    .gpu_temp_c
                    .map(|t| format!("{t:.0}°C"))
                    .unwrap_or_default(),
                pct / 100.0,
            ),
            None => ("—".to_string(), String::new(), 0.0),
        };
        let gpu_card = bar_card(icons::gpu(), "GPU", gpu_val, gpu_right, None, gpu_frac);

        let (vram_val, vram_frac) = match (self.stats.vram_used_gb, self.stats.vram_total_gb) {
            (Some(used), Some(total)) if total > 0.0 => {
                (format!("{used:.1} / {total:.0} GB"), used / total)
            }
            _ => ("—".to_string(), 0.0),
        };
        let vram_card = bar_card(
            icons::vram(),
            "VRAM",
            vram_val,
            String::new(),
            None,
            vram_frac,
        );

        // Fila 3: DISK | NETWORK con sparklines
        let disk_card = spark_card(
            icons::disk(),
            "DISK",
            format!("R {}", format_rate(self.stats.disk_read_mbs)),
            format!("W {}", format_rate(self.stats.disk_write_mbs)),
            self.stats.disk_history.clone(),
            true,
        );

        let net_card = spark_card(
            icons::net(),
            "NETWORK",
            format!("↓ {}", format_rate(self.stats.net_rx_mbs)),
            format!("↑ {}", format_rate(self.stats.net_tx_mbs)),
            self.stats.net_history.clone(),
            false,
        );

        let grid = Column::new()
            .spacing(8)
            .width(Length::Fill)
            .push(Row::new().spacing(8).width(Length::Fill).push(cpu_card).push(ram_card))
            .push(Row::new().spacing(8).width(Length::Fill).push(gpu_card).push(vram_card))
            .push(Row::new().spacing(8).width(Length::Fill).push(disk_card).push(net_card));

        let mut content = Column::new()
            .spacing(10)
            .padding(14)
            .width(Length::Fixed(430.0))
            .push(header)
            .push(divider::horizontal::default())
            .push(hero)
            .push(grid);

        // ── 4. Panel desplegable de ⚙ (probar sprites + uptime/batería) ─────
        if self.show_settings {
            let mut info_text = format!("Uptime: {}", format_uptime(self.stats.uptime_secs));
            if let Some(bat) = self.stats.battery_percent {
                let st = if self.stats.battery_charging {
                    "cargando"
                } else {
                    "batería"
                };
                info_text.push_str(&format!("   ·   Energía: {bat}% ({st})"));
            }

            let auto_btn = if self.manual_mood.is_none() {
                button::suggested("Auto")
            } else {
                button::standard("Auto")
            }
            .on_press(Message::SetManualMood(None));

            let mut row1 = Row::new().spacing(6);
            let mut row2 = Row::new().spacing(6);
            for (idx, m) in Mood::ALL.iter().copied().enumerate() {
                let b = if self.manual_mood == Some(m) {
                    button::suggested(m.label())
                } else {
                    button::standard(m.label())
                }
                .on_press(Message::SetManualMood(Some(m)));
                if idx < 3 {
                    row1 = row1.push(b);
                } else {
                    row2 = row2.push(b);
                }
            }

            let drawer = Column::new()
                .spacing(6)
                .push(divider::horizontal::default())
                .push(text::caption(info_text))
                .push(
                    Row::new()
                        .spacing(8)
                        .align_y(Alignment::Center)
                        .push(text::caption("Probar estado:"))
                        .push(auto_btn),
                )
                .push(row1)
                .push(row2);

            content = content.push(drawer);
        }

        self.core.applet.popup_container(content).into()
    }

    fn style(&self) -> Option<cosmic::iced::theme::Style> {
        Some(cosmic::applet::style())
    }
}

// ── Helpers de tarjetas siguiendo el tema nativo de COSMIC ──────────────────

fn card_style(t: &Theme) -> cosmic::iced::widget::container::Style {
    let c = t.cosmic();
    let bg: Color = c.primary_container_color().into();
    let mut border_col: Color = c.on_bg_color().into();
    border_col.a = 0.14;
    cosmic::iced::widget::container::Style {
        background: Some(bg.into()),
        border: Border {
            color: border_col,
            width: 1.0,
            radius: 12.0.into(),
        },
        ..Default::default()
    }
}

fn accent_bar<'a>(fraction: f32) -> Element<'a, Message> {
    let frac = fraction.clamp(0.0, 1.0);
    let fill_portion = ((frac * 100.0).round() as u16).max(if frac > 0.0 { 2 } else { 0 });
    let empty_portion = 100u16.saturating_sub(fill_portion);

    let mut bar_row = Row::new().height(Length::Fixed(6.0));
    if fill_portion > 0 {
        bar_row = bar_row.push(
            container(Space::new().height(Length::Fill))
                .width(Length::FillPortion(fill_portion))
                .height(Length::Fill)
                .class(theme::Container::custom(|t| {
                    let accent: Color = t.cosmic().accent_color().into();
                    cosmic::iced::widget::container::Style {
                        background: Some(accent.into()),
                        border: Border {
                            radius: 4.0.into(),
                            ..Default::default()
                        },
                        ..Default::default()
                    }
                })),
        );
    }
    if empty_portion > 0 {
        bar_row = bar_row.push(Space::new().width(Length::FillPortion(empty_portion)));
    }

    container(bar_row)
        .width(Length::Fill)
        .height(Length::Fixed(6.0))
        .class(theme::Container::custom(|t| {
            let mut track: Color = t.cosmic().on_bg_color().into();
            track.a = 0.14;
            cosmic::iced::widget::container::Style {
                background: Some(track.into()),
                border: Border {
                    radius: 4.0.into(),
                    ..Default::default()
                },
                ..Default::default()
            }
        }))
        .into()
}

fn bar_card<'a>(
    ic: icon::Handle,
    title: &'static str,
    primary_value: String,
    right_value: String,
    subtitle: Option<String>,
    fraction: f32,
) -> Element<'a, Message> {
    let mut val_row = Row::new()
        .align_y(Alignment::Center)
        .push(text::title4(primary_value));
    if !right_value.is_empty() {
        val_row = val_row
            .push(Space::new().width(Length::Fill))
            .push(text::caption(right_value));
    }

    let text_col = Column::new()
        .spacing(2)
        .width(Length::Fill)
        .push(text::caption(title))
        .push(val_row);

    let top_row = Row::new()
        .spacing(10)
        .align_y(Alignment::Center)
        .push(icon::icon(ic).size(24))
        .push(text_col);

    let mut body = Column::new()
        .spacing(8)
        .push(top_row)
        .push(accent_bar(fraction));

    if let Some(sub) = subtitle {
        body = body.push(text::caption(sub));
    }

    container(body)
        .padding(10)
        .width(Length::FillPortion(1))
        .class(theme::Container::custom(card_style))
        .into()
}

fn spark_card<'a>(
    ic: icon::Handle,
    title: &'static str,
    left_rate: String,
    right_rate: String,
    points: Vec<f32>,
    use_accent: bool,
) -> Element<'a, Message> {
    let rates_row = Row::new()
        .width(Length::Fill)
        .push(text::caption(left_rate))
        .push(Space::new().width(Length::Fill))
        .push(text::caption(right_rate));

    let text_col = Column::new()
        .spacing(2)
        .width(Length::Fill)
        .push(text::caption(title))
        .push(rates_row);

    let top_row = Row::new()
        .spacing(10)
        .align_y(Alignment::Center)
        .push(icon::icon(ic).size(24))
        .push(text_col);

    let graph: Element<'a, Message> = Canvas::new(Sparkline { points, use_accent })
        .width(Length::Fill)
        .height(Length::Fixed(22.0))
        .into();

    let body = Column::new().spacing(6).push(top_row).push(graph);

    container(body)
        .padding(10)
        .width(Length::FillPortion(1))
        .class(theme::Container::custom(card_style))
        .into()
}
