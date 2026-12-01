use crate::app::Message;
use crate::config::display::Language;
use crate::i18n;
use crate::system::CpuDetail;
use cosmic::iced::{Alignment, Border, Color, Length};
use cosmic::widget::{Column, Row, Space, container, divider, text};
use cosmic::{Element, font, theme};

const BAR_HEIGHT: f32 = 42.0;
const BAR_WIDTH: f32 = 10.0;
const MAX_CORES_PER_ROW: usize = 16;

/// Vista expandida de CPU: barras verticales por hilo (en filas de hasta 16) + Top 5 procesos.
pub fn view<'a>(lang: Language, detail: Option<&CpuDetail>) -> Element<'a, Message> {
    let Some(detail) = detail else {
        return text::caption(i18n::lbl_loading(lang)).into();
    };

    // Padding derecho extra (16px) para que la barra de scroll nunca tape la última columna ni el %.
    let mut content = Column::new()
        .spacing(10)
        .padding([2, 16, 4, 4])
        .width(Length::Fill);

    // 1. Barras verticales por hilo/núcleo
    content = content.push(
        text::caption(format!(
            "{} ({})",
            i18n::lbl_cpu_threads(lang),
            detail.per_core.len()
        ))
        .font(font::bold()),
    );

    for (chunk_idx, chunk) in detail.per_core.chunks(MAX_CORES_PER_ROW).enumerate() {
        let mut bar_row = Row::new().spacing(6).width(Length::Fill);
        for (i, &pct) in chunk.iter().enumerate() {
            let core_id = chunk_idx * MAX_CORES_PER_ROW + i;
            bar_row = bar_row.push(vertical_core_bar(core_id, pct));
        }
        content = content.push(bar_row);
    }

    // 2. Top 5 procesos por CPU
    content = content
        .push(divider::horizontal::default())
        .push(text::caption(i18n::lbl_top_cpu_procs(lang)).font(font::bold()));

    if detail.top_procs.is_empty() {
        content = content.push(text::caption("—"));
    } else {
        for p in &detail.top_procs {
            let row = Row::new()
                .spacing(8)
                .align_y(Alignment::Center)
                .width(Length::Fill)
                .push(text::caption(format!("{:>6}", p.pid)))
                .push(text::body(p.name.clone()).size(13))
                .push(Space::new().width(Length::Fill))
                .push(text::body(format!("{:.1}%", p.cpu_percent)).size(13).font(font::semibold()));
            content = content.push(row);
        }
    }

    content.into()
}

fn vertical_core_bar<'a>(core_id: usize, pct: f32) -> Element<'a, Message> {
    let frac = (pct / 100.0).clamp(0.0, 1.0);
    let fill_portion = ((frac * 100.0).round() as u16).max(if frac > 0.01 { 4 } else { 0 });
    let empty_portion = 100u16.saturating_sub(fill_portion);

    let mut track_col = Column::new()
        .width(Length::Fixed(BAR_WIDTH))
        .height(Length::Fixed(BAR_HEIGHT));
    if empty_portion > 0 {
        track_col = track_col.push(Space::new().height(Length::FillPortion(empty_portion)));
    }
    if fill_portion > 0 {
        track_col = track_col.push(
            container(Space::new().width(Length::Fill))
                .width(Length::Fill)
                .height(Length::FillPortion(fill_portion))
                .class(theme::Container::custom(|t| {
                    let accent: Color = t.cosmic().accent_color().into();
                    cosmic::iced::widget::container::Style {
                        background: Some(accent.into()),
                        border: Border {
                            radius: 3.0.into(),
                            ..Default::default()
                        },
                        ..Default::default()
                    }
                })),
        );
    }

    let bar = container(track_col)
        .width(Length::Fixed(BAR_WIDTH))
        .height(Length::Fixed(BAR_HEIGHT))
        .class(theme::Container::custom(|t| {
            let mut track: Color = t.cosmic().on_bg_color().into();
            track.a = 0.14;
            cosmic::iced::widget::container::Style {
                background: Some(track.into()),
                border: Border {
                    radius: 3.0.into(),
                    ..Default::default()
                },
                ..Default::default()
            }
        }));

    Column::new()
        .spacing(2)
        .align_x(Alignment::Center)
        .width(Length::FillPortion(1))
        .push(bar)
        .push(text::caption(format!("{core_id}")))
        .into()
}
