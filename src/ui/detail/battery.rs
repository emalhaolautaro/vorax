use crate::app::Message;
use crate::composure::{Composure, PowerProfileBackend};
use crate::config::display::Language;
use crate::i18n;
use crate::system::{BatteryDetail, PowerProfile, SystemStats};
use crate::ui::cards::accent_bar;
use cosmic::iced::{Alignment, Length};
use cosmic::widget::{Column, Row, Space, button, divider, text};
use cosmic::{Element, font};

/// Vista expandida de Battery: salud real de la celda, ciclos, voltaje y selector de perfil de energía.
pub fn view<'a>(
    lang: Language,
    composure: &Composure,
    stats: &SystemStats,
    detail: Option<&BatteryDetail>,
) -> Element<'a, Message> {
    let Some(detail) = detail else {
        return text::caption(i18n::lbl_loading(lang)).into();
    };

    let mut content = Column::new()
        .spacing(8)
        .padding([2, 16, 4, 4])
        .width(Length::Fill);

    // 1. Salud de la celda + Ciclos + Voltaje (si hay batería)
    if composure.has_battery() {
        let mut info_row = Row::new()
            .spacing(12)
            .align_y(Alignment::Center)
            .width(Length::Fill);

        if let Some(health) = detail.health_percent {
            let health_col = Column::new()
                .spacing(4)
                .width(Length::FillPortion(2))
                .push(
                    Row::new()
                        .width(Length::Fill)
                        .push(text::caption(i18n::lbl_bat_health(lang)).font(font::bold()))
                        .push(Space::new().width(Length::Fill))
                        .push(text::caption(format!("{health:.1}%"))),
                )
                .push(accent_bar(health / 100.0));
            info_row = info_row.push(health_col);
        }

        let cycles_str = detail
            .cycle_count
            .map(|c| c.to_string())
            .unwrap_or_else(|| "—".to_string());
        let volt_str = detail
            .voltage_v
            .map(|v| format!("{v:.2} V"))
            .unwrap_or_else(|| "—".to_string());
        let watts_str = stats
            .battery_watts
            .filter(|&w| w >= 0.2)
            .map(|w| format!("{w:.1} W"))
            .unwrap_or_else(|| "AC".to_string());

        let meta_col = Column::new()
            .spacing(2)
            .width(Length::FillPortion(2))
            .push(text::caption(format!(
                "{}: {}   ·   {}   ·   {}",
                i18n::lbl_bat_cycles(lang),
                cycles_str,
                volt_str,
                watts_str
            )))
            .push(text::caption(if detail.status.is_empty() {
                "—".to_string()
            } else {
                detail.status.clone()
            }));

        info_row = info_row.push(meta_col);
        content = content.push(info_row);
    } else {
        content = content.push(text::caption(i18n::lbl_bat_none(lang)));
    }

    // 2. Selector de perfil de energía (system76-power / powerprofilesctl)
    if composure.power_profiles != PowerProfileBackend::None {
        content = content
            .push(divider::horizontal::default())
            .push(text::caption(i18n::lbl_power_profile(lang)).font(font::bold()));

        let mut row = Row::new().spacing(8).width(Length::Fill);
        for prof in PowerProfile::ALL {
            let label = i18n::power_profile_label(lang, prof);
            let b = if detail.active_profile == Some(prof) {
                button::suggested(label)
            } else {
                button::standard(label)
            }
            .width(Length::FillPortion(1))
            .on_press(Message::SetPowerProfile(prof));
            row = row.push(b);
        }
        content = content.push(row);
    }

    content.into()
}
