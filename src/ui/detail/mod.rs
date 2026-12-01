mod battery;
mod cpu;
mod disk;
mod gpu;
mod network;
mod ram;

use crate::app::Message;
use crate::composure::Composure;
use crate::config::DisplayConfig;
use crate::i18n;
use crate::icons;
use crate::system::{DetailData, SystemStats};
use cosmic::iced::{Alignment, Border, Color, Length};
use cosmic::widget::{Column, Row, Space, button, container, divider, icon, scrollable, text};
use cosmic::{Element, font, theme};

/// Los 6 módulos expandibles al hacer clic en una tarjeta de la grilla 3×2.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DetailModule {
    Cpu,
    Ram,
    Gpu,
    Network,
    Disk,
    Battery,
}

/// Altura fija compartida entre la grilla 3×2 y la escotilla de detalle.
/// Mantener exactamente la misma altura evita cualquier resize/parpadeo de `xdg_popup` en Wayland.
pub const PANEL_BODY_HEIGHT: f32 = 180.0;

pub fn view<'a>(
    module: DetailModule,
    display: &DisplayConfig,
    composure: &Composure,
    stats: &SystemStats,
    detail_data: Option<&DetailData>,
) -> Element<'a, Message> {
    let lang = display.language;
    let (ic, title) = match module {
        DetailModule::Cpu => (icons::cpu(), "CPU"),
        DetailModule::Ram => (icons::ram(), "RAM / SWAP"),
        DetailModule::Gpu => (icons::gpu(), "GPU / VRAM"),
        DetailModule::Network => (icons::net(), "NETWORK"),
        DetailModule::Disk => (icons::disk(), "DISK / STORAGE"),
        DetailModule::Battery => (icons::battery(), "BATTERY"),
    };

    let back_btn = button::standard(i18n::lbl_back(lang)).on_press(Message::CloseDetail);

    let top_bar = Row::new()
        .spacing(10)
        .align_y(Alignment::Center)
        .width(Length::Fill)
        .push(back_btn)
        .push(icon::icon(ic).size(18))
        .push(text::body(title).size(15).font(font::bold()))
        .push(Space::new().width(Length::Fill));

    let inner: Element<'a, Message> = match module {
        DetailModule::Cpu => {
            let d = match detail_data {
                Some(DetailData::Cpu(c)) => Some(c),
                _ => None,
            };
            cpu::view(lang, d)
        }
        DetailModule::Ram => {
            let d = match detail_data {
                Some(DetailData::Ram(r)) => Some(r),
                _ => None,
            };
            ram::view(lang, composure, d)
        }
        DetailModule::Gpu => {
            let d = match detail_data {
                Some(DetailData::Gpu(g)) => Some(g),
                _ => None,
            };
            gpu::view(display, composure, d)
        }
        DetailModule::Network => {
            let d = match detail_data {
                Some(DetailData::Network(n)) => Some(n),
                _ => None,
            };
            network::view(lang, composure, stats, d)
        }
        DetailModule::Disk => {
            let d = match detail_data {
                Some(DetailData::Disk(dk)) => Some(dk),
                _ => None,
            };
            disk::view(display, stats, d)
        }
        DetailModule::Battery => {
            let d = match detail_data {
                Some(DetailData::Battery(b)) => Some(b),
                _ => None,
            };
            battery::view(lang, composure, stats, d)
        }
    };

    let scroll_body = scrollable(inner)
        .width(Length::Fill)
        .height(Length::Fill);

    let content = Column::new()
        .spacing(8)
        .width(Length::Fill)
        .height(Length::Fill)
        .push(top_bar)
        .push(divider::horizontal::default())
        .push(scroll_body);

    container(content)
        .padding([10, 12])
        .width(Length::Fill)
        .height(Length::Fixed(PANEL_BODY_HEIGHT))
        .class(theme::Container::custom(|t| {
            let c = t.cosmic();
            let bg: Color = c.primary_container_color().into();
            let mut border_col: Color = c.on_bg_color().into();
            border_col.a = 0.16;
            cosmic::iced::widget::container::Style {
                background: Some(bg.into()),
                border: Border {
                    color: border_col,
                    width: 1.0,
                    radius: 12.0.into(),
                },
                ..Default::default()
            }
        }))
        .into()
}
