mod cpu;
mod disk;
mod gpu;
mod network;
mod ram;

use crate::app::Message;
use crate::composure::{Composure, GpuBackend, PowerProfileBackend};
use crate::config::DisplayConfig;
use crate::config::display::Language;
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
        _ => {
            let summary_lines = composure_summary(module, lang, composure);
            let mut col = Column::new().spacing(6).padding([4, 2]).width(Length::Fill);
            for line in summary_lines {
                col = col.push(text::body(line).size(13));
            }
            col.into()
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

fn composure_summary(module: DetailModule, lang: Language, c: &Composure) -> Vec<String> {
    match (module, lang) {
        (DetailModule::Cpu, Language::Es) => vec![
            format!("Hilos detectados: {}", c.cpu_threads),
            format!(
                "Sensor de temperatura: {}",
                if c.has_cpu_temp { "disponible" } else { "no detectado" }
            ),
            "Próximo paso: barras por hilo + Top 5 procesos por CPU.".to_string(),
        ],
        (DetailModule::Cpu, Language::En) => vec![
            format!("Detected threads: {}", c.cpu_threads),
            format!(
                "Temperature sensor: {}",
                if c.has_cpu_temp { "available" } else { "not detected" }
            ),
            "Next step: per-thread bars + Top 5 processes by CPU.".to_string(),
        ],
        (DetailModule::Ram, Language::Es) => vec![
            format!(
                "Swap detectado: {}",
                if c.has_swap { "sí" } else { "no" }
            ),
            "Próximo paso: desglose Activa / Caché / Swap + Top 5 procesos por RSS.".to_string(),
        ],
        (DetailModule::Ram, Language::En) => vec![
            format!("Swap detected: {}", if c.has_swap { "yes" } else { "no" }),
            "Next step: Active / Cache / Swap breakdown + Top 5 processes by RSS.".to_string(),
        ],
        (DetailModule::Gpu, Language::Es) => vec![
            format!("Backend GPU detectado: {:?}", c.gpu_backend),
            if c.gpu_backend == GpuBackend::None {
                "No se detectó GPU compatible en este equipo.".to_string()
            } else {
                "Próximo paso: Watts, frecuencias, VRAM detallada y procesos usando GPU.".to_string()
            },
        ],
        (DetailModule::Gpu, Language::En) => vec![
            format!("Detected GPU backend: {:?}", c.gpu_backend),
            if c.gpu_backend == GpuBackend::None {
                "No supported GPU backend detected on this machine.".to_string()
            } else {
                "Next step: Watts, clocks, detailed VRAM and GPU processes.".to_string()
            },
        ],
        (DetailModule::Network, Language::Es) => vec![
            format!(
                "Herramienta `ss`: {}",
                if c.has_ss { "disponible" } else { "no encontrada" }
            ),
            "Próximo paso: sparkline ampliado + sockets activos (proceso → IP:puerto).".to_string(),
        ],
        (DetailModule::Network, Language::En) => vec![
            format!(
                "`ss` tool: {}",
                if c.has_ss { "available" } else { "not found" }
            ),
            "Next step: larger sparkline + active sockets (process → IP:port).".to_string(),
        ],
        (DetailModule::Disk, Language::Es) => vec![
            format!(
                "Herramienta `lsblk`: {} · Temp NVMe: {}",
                if c.has_lsblk { "sí" } else { "no" },
                if c.has_nvme_temp { "sí" } else { "no" }
            ),
            "Próximo paso: discos físicos (/sys/block, montados y [UNMOUNTED]) y temps NVMe."
                .to_string(),
        ],
        (DetailModule::Disk, Language::En) => vec![
            format!(
                "`lsblk` tool: {} · NVMe temp: {}",
                if c.has_lsblk { "yes" } else { "no" },
                if c.has_nvme_temp { "yes" } else { "no" }
            ),
            "Next step: physical disks (/sys/block, mounted & [UNMOUNTED]) and NVMe temps."
                .to_string(),
        ],
        (DetailModule::Battery, Language::Es) => vec![
            format!(
                "Batería: {} · Salud: {} · Ciclos: {}",
                if c.has_battery() { "sí" } else { "no" },
                if c.has_battery_health { "sí" } else { "no" },
                if c.has_battery_cycles { "sí" } else { "no" },
            ),
            format!(
                "Perfiles de energía: {}",
                match c.power_profiles {
                    PowerProfileBackend::System76Power => "system76-power",
                    PowerProfileBackend::PowerProfilesCtl => "powerprofilesctl",
                    PowerProfileBackend::None => "no detectado",
                }
            ),
            "Próximo paso: salud de celda, ciclos y selector de perfil de energía.".to_string(),
        ],
        (DetailModule::Battery, Language::En) => vec![
            format!(
                "Battery: {} · Health: {} · Cycles: {}",
                if c.has_battery() { "yes" } else { "no" },
                if c.has_battery_health { "yes" } else { "no" },
                if c.has_battery_cycles { "yes" } else { "no" },
            ),
            format!(
                "Power profiles: {}",
                match c.power_profiles {
                    PowerProfileBackend::System76Power => "system76-power",
                    PowerProfileBackend::PowerProfilesCtl => "powerprofilesctl",
                    PowerProfileBackend::None => "not detected",
                }
            ),
            "Next step: cell health, cycles and power profile selector.".to_string(),
        ],
    }
}
