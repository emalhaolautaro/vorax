use crate::app::Message;
use crate::config::DisplayConfig;
use crate::i18n;
use crate::system::{DiskDetail, SystemStats};
use crate::ui::cards::accent_bar;
use cosmic::iced::{Alignment, Length};
use cosmic::widget::{Column, Row, Space, divider, text};
use cosmic::{Element, font};

/// Vista expandida de Disk / Storage: barra `/home` + todos los discos físicos (`/sys/block`),
/// particiones montadas y `[UNMOUNTED]` + temperatura NVMe.
pub fn view<'a>(
    display: &DisplayConfig,
    stats: &SystemStats,
    detail: Option<&DiskDetail>,
) -> Element<'a, Message> {
    let lang = display.language;
    let Some(detail) = detail else {
        return text::caption(i18n::lbl_loading(lang)).into();
    };

    let mut content = Column::new()
        .spacing(8)
        .padding([2, 16, 4, 4])
        .width(Length::Fill);

    // 1. Resumen /home con barra de uso
    if stats.storage_total_gb > 0.1 {
        let home_header = Row::new()
            .width(Length::Fill)
            .push(text::caption("STORAGE (/home)").font(font::bold()))
            .push(Space::new().width(Length::Fill))
            .push(text::caption(format!(
                "{:.0} / {:.0} GB ({:.0}%)",
                stats.storage_used_gb, stats.storage_total_gb, stats.storage_percent
            )));
        content = content
            .push(home_header)
            .push(accent_bar(stats.storage_percent / 100.0))
            .push(divider::horizontal::default());
    }

    // 2. Discos físicos y sus particiones
    content = content.push(text::caption(i18n::lbl_physical_disks(lang)).font(font::bold()));

    if detail.disks.is_empty() {
        content = content.push(text::caption("—"));
    } else {
        for disk in &detail.disks {
            let mut d_row = Row::new()
                .spacing(8)
                .align_y(Alignment::Center)
                .width(Length::Fill)
                .push(
                    text::body(format!("{} ({})", disk.model, disk.name))
                        .size(13)
                        .font(font::bold()),
                )
                .push(Space::new().width(Length::Fill))
                .push(text::caption(format!("{:.0} GB", disk.size_gb)));

            if let Some(t) = disk.temp_c {
                d_row = d_row.push(text::caption(display.temp_unit.format(t)).font(font::semibold()));
            }
            content = content.push(d_row);

            for part in &disk.partitions {
                let mount_str = match &part.mountpoint {
                    Some(mp) => mp.clone(),
                    None => "[UNMOUNTED]".to_string(),
                };
                let size_str = if part.size_gb >= 1.0 {
                    format!("{:.0} GB", part.size_gb)
                } else {
                    format!("{:.0} MB", part.size_gb * 1024.0)
                };
                let p_row = Row::new()
                    .spacing(8)
                    .align_y(Alignment::Center)
                    .width(Length::Fill)
                    .push(text::caption(format!("  └ {}", part.name)))
                    .push(text::caption(mount_str))
                    .push(Space::new().width(Length::Fill))
                    .push(text::caption(size_str));
                content = content.push(p_row);
            }
        }
    }

    content.into()
}
