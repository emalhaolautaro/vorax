use crate::app::Message;
use crate::composure::Composure;
use crate::config::display::Language;
use crate::i18n;
use crate::system::RamDetail;
use crate::ui::cards::accent_bar;
use cosmic::iced::{Alignment, Length};
use cosmic::widget::{Column, Row, Space, divider, text};
use cosmic::{Element, font};

/// Vista expandida de RAM / Swap: desglose Activa / Caché / Swap + Top 5 procesos por RSS.
pub fn view<'a>(
    lang: Language,
    composure: &Composure,
    detail: Option<&RamDetail>,
) -> Element<'a, Message> {
    let Some(detail) = detail else {
        return text::caption(i18n::lbl_loading(lang)).into();
    };

    let mut content = Column::new()
        .spacing(8)
        .padding([2, 16, 4, 4])
        .width(Length::Fill);

    // 1. Desglose Activa / Caché / Swap en 3 columnas compactas
    let total = detail.total_gb.max(0.1);
    let mut breakdown = Row::new()
        .spacing(12)
        .width(Length::Fill)
        .push(stat_segment(
            i18n::lbl_ram_active(lang),
            format!("{:.1} / {:.0} GB", detail.active_gb, detail.total_gb),
            detail.active_gb / total,
        ))
        .push(stat_segment(
            i18n::lbl_ram_cached(lang),
            format!("{:.1} GB", detail.cached_gb),
            detail.cached_gb / total,
        ));

    if composure.has_swap && detail.swap_total_gb > 0.05 {
        breakdown = breakdown.push(stat_segment(
            "Swap",
            format!("{:.1} / {:.0} GB", detail.swap_used_gb, detail.swap_total_gb),
            detail.swap_used_gb / detail.swap_total_gb,
        ));
    }

    content = content.push(breakdown);

    // 2. Top 5 procesos por RSS
    content = content
        .push(divider::horizontal::default())
        .push(text::caption(i18n::lbl_top_ram_procs(lang)).font(font::bold()));

    if detail.top_procs.is_empty() {
        content = content.push(text::caption("—"));
    } else {
        for p in &detail.top_procs {
            let mem_str = if p.rss_mb >= 1024.0 {
                format!("{:.2} GB", p.rss_mb / 1024.0)
            } else {
                format!("{:.0} MB", p.rss_mb)
            };
            let row = Row::new()
                .spacing(8)
                .align_y(Alignment::Center)
                .width(Length::Fill)
                .push(text::caption(format!("{:>6}", p.pid)))
                .push(text::body(p.name.clone()).size(13))
                .push(Space::new().width(Length::Fill))
                .push(text::body(mem_str).size(13).font(font::semibold()));
            content = content.push(row);
        }
    }

    content.into()
}

fn stat_segment<'a>(label: &'static str, value: String, fraction: f32) -> Element<'a, Message> {
    Column::new()
        .spacing(4)
        .width(Length::FillPortion(1))
        .push(
            Row::new()
                .width(Length::Fill)
                .push(text::caption(label).font(font::bold()))
                .push(Space::new().width(Length::Fill))
                .push(text::caption(value)),
        )
        .push(accent_bar(fraction))
        .into()
}
