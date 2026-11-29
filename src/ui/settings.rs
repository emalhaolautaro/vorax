use crate::app::Message;
use crate::mood::Mood;
use crate::system::{SystemStats, format_uptime};
use cosmic::Element;
use cosmic::iced::Alignment;
use cosmic::widget::{Column, Row, button, divider, text};

/// Panel desplegable del botón ⚙: muestra uptime, batería y botones para probar cada estado.
pub fn settings_drawer<'a>(
    stats: &SystemStats,
    manual_mood: Option<Mood>,
) -> Element<'a, Message> {
    let mut info_text = format!("Uptime: {}", format_uptime(stats.uptime_secs));
    if let Some(bat) = stats.battery_percent {
        let st = if stats.battery_charging {
            "cargando"
        } else {
            "batería"
        };
        info_text.push_str(&format!("   ·   Energía: {bat}% ({st})"));
    }

    let auto_btn = if manual_mood.is_none() {
        button::suggested("Auto")
    } else {
        button::standard("Auto")
    }
    .on_press(Message::SetManualMood(None));

    let mut row1 = Row::new().spacing(6);
    let mut row2 = Row::new().spacing(6);
    for (idx, m) in Mood::ALL.iter().copied().enumerate() {
        let b = if manual_mood == Some(m) {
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

    Column::new()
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
        .push(row2)
        .into()
}
