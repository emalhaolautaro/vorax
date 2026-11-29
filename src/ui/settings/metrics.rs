use crate::app::{ConfigMsg, Message, MetricId};
use crate::config::VoraxConfig;
use crate::i18n;
use cosmic::iced::Length;
use cosmic::widget::{Column, Row, button, text};
use cosmic::{Element, font};

pub fn view<'a>(config: &VoraxConfig) -> Element<'a, Message> {
    let lang = config.display.language;
    let m = &config.metrics;

    let row1 = Row::new()
        .spacing(8)
        .width(Length::Fill)
        .push(toggle_btn("CPU", m.cpu, MetricId::Cpu))
        .push(toggle_btn("GPU", m.gpu, MetricId::Gpu))
        .push(toggle_btn("NETWORK", m.network, MetricId::Network));

    let row2 = Row::new()
        .spacing(8)
        .width(Length::Fill)
        .push(toggle_btn("RAM", m.ram, MetricId::Ram))
        .push(toggle_btn("VRAM", m.vram, MetricId::Vram))
        .push(toggle_btn("SWAP", m.swap, MetricId::Swap));

    let row3 = Row::new()
        .spacing(8)
        .width(Length::Fill)
        .push(toggle_btn("DISK", m.disk, MetricId::Disk))
        .push(toggle_btn("STORAGE", m.storage, MetricId::Storage))
        .push(toggle_btn("BATTERY", m.battery, MetricId::Battery));

    Column::new()
        .spacing(8)
        .push(text::body(i18n::lbl_metrics_hint(lang)).size(14).font(font::bold()))
        .push(row1)
        .push(row2)
        .push(row3)
        .into()
}

fn toggle_btn<'a>(label: &'static str, enabled: bool, id: MetricId) -> Element<'a, Message> {
    let text_str = if enabled {
        format!("✓ {label}")
    } else {
        format!("✕ {label}")
    };
    let b = if enabled {
        button::suggested(text_str)
    } else {
        button::standard(text_str)
    };
    b.width(Length::FillPortion(1))
        .on_press(Message::Config(ConfigMsg::ToggleMetric(id)))
        .into()
}
