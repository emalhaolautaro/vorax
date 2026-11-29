pub mod cards;
pub mod settings;
pub mod sparkline;

use crate::app::Message;
use crate::config::VoraxConfig;
use crate::icons;
use crate::mood::Mood;
use crate::sprites::SpriteSet;
use crate::system::{SystemStats, format_rate};
use cards::{bar_card, spark_card};
use cosmic::app::Core;
use cosmic::iced::{Alignment, Border, Color, Length, Limits};
use cosmic::widget::{Column, Row, Space, button, container, divider, icon, text};
use cosmic::{Element, theme};
use settings::{SettingsTab, settings_drawer};

/// Botón con tu sprite que vive directamente en el panel de COSMIC.
pub fn panel_button<'a>(core: &'a Core, sprites: &'a SpriteSet, mood: Mood) -> Element<'a, Message> {
    let (w, h) = core.applet.suggested_size(false);
    let size = w.max(h).max(20) as f32;

    let sprite = sprites.view(mood, size);
    let (pad_h, pad_v) = core.applet.suggested_padding(false);

    let btn = button::custom(sprite)
        .padding([pad_v, pad_h])
        .class(theme::Button::AppletIcon)
        .on_press(Message::TogglePopup);

    core.applet.autosize_window(btn).into()
}

/// Ventana popup principal: header, personaje + burbuja, grilla de telemetría y drawer ⚙.
#[allow(clippy::too_many_arguments)]
pub fn popup<'a>(
    core: &'a Core,
    sprites: &'a SpriteSet,
    config: &VoraxConfig,
    stats: &SystemStats,
    mood: Mood,
    reason: String,
    manual_mood: Option<Mood>,
    show_settings: bool,
    settings_tab: SettingsTab,
) -> Element<'a, Message> {
    // 1. Header: mini sprite + "VØRAX" + ⚙ + ✕
    let mini_icon = sprites.view(Mood::Idle, 20.0);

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

    // 2. Hero: personaje + burbuja de diálogo (compacto para priorizar proporción horizontal)
    let hero_sprite = sprites.view(mood, 62.0);

    let speech_bubble = container(text::body(reason))
        .padding([8, 14])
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
                    radius: 12.0.into(),
                },
                ..Default::default()
            }
        }));

    let hero = Row::new()
        .spacing(12)
        .padding([2, 4])
        .align_y(Alignment::Center)
        .push(hero_sprite)
        .push(speech_bubble);

    // 3. Grilla dinámica de hasta 3 columnas (solo dibuja las métricas activas en `config.metrics`)
    let temp_unit = config.display.temp_unit;
    let m = &config.metrics;
    let mut visible_cards: Vec<Element<'a, Message>> = Vec::with_capacity(9);

    if m.cpu {
        let cpu_temp = stats
            .temp_celsius
            .map(|t| temp_unit.format(t))
            .unwrap_or_default();
        visible_cards.push(bar_card(
            icons::cpu(),
            "CPU",
            format!("{:.0}%", stats.cpu_percent),
            cpu_temp,
            None,
            stats.cpu_percent / 100.0,
        ));
    }

    if m.gpu {
        let (gpu_val, gpu_right, gpu_frac) = match stats.gpu_percent {
            Some(pct) => (
                format!("{pct:.0}%"),
                stats
                    .gpu_temp_c
                    .map(|t| temp_unit.format(t))
                    .unwrap_or_default(),
                pct / 100.0,
            ),
            None => ("—".to_string(), String::new(), 0.0),
        };
        visible_cards.push(bar_card(
            icons::gpu(),
            "GPU",
            gpu_val,
            gpu_right,
            None,
            gpu_frac,
        ));
    }

    if m.network {
        visible_cards.push(spark_card(
            icons::net(),
            "NETWORK",
            format!("↓ {}", format_rate(stats.net_rx_mbs)),
            format!("↑ {}", format_rate(stats.net_tx_mbs)),
            stats.net_history.clone(),
            false,
        ));
    }

    if m.ram {
        visible_cards.push(bar_card(
            icons::ram(),
            "RAM",
            format!("{:.1}/{:.0} GB", stats.ram_used_gb, stats.ram_total_gb),
            String::new(),
            None,
            stats.ram_percent / 100.0,
        ));
    }

    if m.vram {
        let (vram_val, vram_frac) = match (stats.vram_used_gb, stats.vram_total_gb) {
            (Some(used), Some(total)) if total > 0.0 => {
                (format!("{used:.1}/{total:.0} GB"), used / total)
            }
            _ => ("—".to_string(), 0.0),
        };
        visible_cards.push(bar_card(
            icons::vram(),
            "VRAM",
            vram_val,
            String::new(),
            None,
            vram_frac,
        ));
    }

    if m.swap {
        let (swap_val, swap_frac) = if stats.swap_total_gb > 0.05 {
            (
                format!("{:.1}/{:.0} GB", stats.swap_used_gb, stats.swap_total_gb),
                stats.swap_used_gb / stats.swap_total_gb,
            )
        } else {
            ("Off".to_string(), 0.0)
        };
        visible_cards.push(bar_card(
            icons::swap(),
            "SWAP",
            swap_val,
            String::new(),
            None,
            swap_frac,
        ));
    }

    if m.disk {
        visible_cards.push(spark_card(
            icons::disk(),
            "DISK",
            format!("R {}", format_rate(stats.disk_read_mbs)),
            format!("W {}", format_rate(stats.disk_write_mbs)),
            stats.disk_history.clone(),
            true,
        ));
    }

    if m.storage {
        let (storage_val, storage_frac) = if stats.storage_total_gb > 0.1 {
            (
                format!(
                    "{:.0}/{:.0} GB",
                    stats.storage_used_gb, stats.storage_total_gb
                ),
                stats.storage_percent / 100.0,
            )
        } else {
            ("—".to_string(), 0.0)
        };
        visible_cards.push(bar_card(
            icons::storage(),
            "STORAGE (/home)",
            storage_val,
            String::new(),
            None,
            storage_frac,
        ));
    }

    if m.battery {
        let (bat_val, bat_right, bat_frac) = match stats.battery_percent {
            Some(pct) => {
                let right = match stats.battery_watts {
                    Some(w) if w >= 0.2 => format!("{w:.1}W"),
                    _ if stats.battery_charging => "AC".to_string(),
                    _ => String::new(),
                };
                (format!("{pct}%"), right, pct as f32 / 100.0)
            }
            None => ("AC".to_string(), String::new(), 1.0),
        };
        visible_cards.push(bar_card(
            icons::battery(),
            "BATTERY",
            bat_val,
            bat_right,
            None,
            bat_frac,
        ));
    }

    // Agrupa las tarjetas visibles en filas de a 3 (rellenando huecos con Space para alinear)
    let mut grid = Column::new().spacing(8).width(Length::Fill);
    let mut iter = visible_cards.into_iter();
    while let Some(c1) = iter.next() {
        let mut r = Row::new().spacing(8).width(Length::Fill).push(c1);
        for _ in 0..2 {
            if let Some(cx) = iter.next() {
                r = r.push(cx);
            } else {
                r = r.push(Space::new().width(Length::FillPortion(1)));
            }
        }
        grid = grid.push(r);
    }

    let mut content = Column::new()
        .spacing(8)
        .padding([10, 14])
        .width(Length::Fixed(680.0))
        .push(header)
        .push(divider::horizontal::default())
        .push(hero)
        .push(grid);

    if show_settings {
        content = content.push(settings_drawer(config, settings_tab, stats, manual_mood));
    }

    // Fondo siempre sólido respetando el tema actual de COSMIC (claro/oscuro)
    let solid_content = container(content).class(theme::Container::custom(|t| {
        let c = t.cosmic();
        let mut bg: Color = c.background(false).base.into();
        bg.a = 1.0;
        cosmic::iced::widget::container::Style {
            background: Some(bg.into()),
            border: Border {
                radius: c.corner_radii.radius_m.into(),
                ..Default::default()
            },
            ..Default::default()
        }
    }));

    core.applet
        .popup_container(solid_content)
        .limits(
            Limits::NONE
                .min_width(680.0)
                .max_width(680.0)
                .min_height(200.0)
                .max_height(800.0),
        )
        .into()
}
