use crate::app::Message;
use crate::composure::{Composure, GpuBackend};
use crate::config::DisplayConfig;
use crate::i18n;
use crate::system::GpuDetail;
use crate::ui::cards::accent_bar;
use cosmic::iced::{Alignment, Length};
use cosmic::widget::{Column, Row, Space, divider, text};
use cosmic::{Element, font};

/// Vista expandida de GPU / VRAM: modelo, Watts, frecuencias, VRAM detallada y procesos activos.
pub fn view<'a>(
    display: &DisplayConfig,
    composure: &Composure,
    detail: Option<&GpuDetail>,
) -> Element<'a, Message> {
    let lang = display.language;
    if composure.gpu_backend == GpuBackend::None {
        return text::body(i18n::lbl_gpu_none(lang)).size(13).into();
    }
    let Some(detail) = detail else {
        return text::caption(i18n::lbl_loading(lang)).into();
    };

    let mut content = Column::new()
        .spacing(8)
        .padding([2, 16, 4, 4])
        .width(Length::Fill);

    // 1. Nombre de la GPU + Temp + Consumo en Watts
    let mut header_row = Row::new()
        .spacing(10)
        .align_y(Alignment::Center)
        .width(Length::Fill)
        .push(
            text::body(if detail.name.is_empty() {
                "GPU".to_string()
            } else {
                detail.name.clone()
            })
            .size(13)
            .font(font::bold()),
        )
        .push(Space::new().width(Length::Fill));

    if let Some(t) = detail.temp_c {
        header_row = header_row.push(text::caption(display.temp_unit.format(t)));
    }
    if let Some(w) = detail.power_watts {
        let pwr = match detail.power_limit_watts {
            Some(lim) => format!("{w:.1} / {lim:.0} W"),
            None => format!("{w:.1} W"),
        };
        header_row = header_row.push(text::caption(pwr).font(font::semibold()));
    }
    content = content.push(header_row);

    // 2. VRAM barra + Frecuencias (Core / Mem MHz)
    let mut metrics_row = Row::new().spacing(14).width(Length::Fill);

    if let (Some(used), Some(total)) = (detail.vram_used_mb, detail.vram_total_mb)
        && total > 0.0
    {
        let frac = (used / total).clamp(0.0, 1.0);
        let vram_col = Column::new()
            .spacing(4)
            .width(Length::FillPortion(2))
            .push(
                Row::new()
                    .width(Length::Fill)
                    .push(text::caption("VRAM").font(font::bold()))
                    .push(Space::new().width(Length::Fill))
                    .push(text::caption(format!("{used:.0} / {total:.0} MiB"))),
            )
            .push(accent_bar(frac));
        metrics_row = metrics_row.push(vram_col);
    }

    if detail.core_clock_mhz.is_some() || detail.mem_clock_mhz.is_some() {
        let core_s = detail
            .core_clock_mhz
            .map(|c| format!("Core: {c} MHz"))
            .unwrap_or_default();
        let mem_s = detail
            .mem_clock_mhz
            .map(|m| format!("Mem: {m} MHz"))
            .unwrap_or_default();
        let clocks_col = Column::new()
            .spacing(2)
            .width(Length::FillPortion(1))
            .push(text::caption(i18n::lbl_gpu_clocks(lang)).font(font::bold()))
            .push(text::caption(format!("{core_s}  {mem_s}").trim().to_string()));
        metrics_row = metrics_row.push(clocks_col);
    }
    content = content.push(metrics_row);

    // 3. Procesos usando la GPU
    content = content
        .push(divider::horizontal::default())
        .push(text::caption(i18n::lbl_gpu_procs(lang)).font(font::bold()));

    if detail.procs.is_empty() {
        content = content.push(text::caption(i18n::lbl_gpu_no_procs(lang)));
    } else {
        for p in &detail.procs {
            let vram_str = p
                .vram_mb
                .map(|m| format!("{m:.0} MiB"))
                .unwrap_or_else(|| "—".to_string());
            let row = Row::new()
                .spacing(8)
                .align_y(Alignment::Center)
                .width(Length::Fill)
                .push(text::caption(format!("{:>6}", p.pid)))
                .push(text::body(p.name.clone()).size(13))
                .push(Space::new().width(Length::Fill))
                .push(text::body(vram_str).size(13).font(font::semibold()));
            content = content.push(row);
        }
    }

    content.into()
}
