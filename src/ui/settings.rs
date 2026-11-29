use crate::app::Message;
use crate::config::display::Language;
use crate::i18n;
use crate::mood::Mood;
use crate::system::{SystemStats, format_uptime};
use cosmic::Element;
use cosmic::iced::Alignment;
use cosmic::widget::{Column, Row, button, divider, text};

/// Panel desplegable del botón ⚙: muestra uptime, batería y botones para probar cada estado.
pub fn settings_drawer<'a>(
    lang: Language,
    stats: &SystemStats,
    manual_mood: Option<Mood>,
) -> Element<'a, Message> {
    let mut info_text = format!(
        "{}: {}",
        i18n::lbl_uptime(lang),
        format_uptime(stats.uptime_secs)
    );
    if let Some(bat) = stats.battery_percent {
        let st = if stats.battery_charging {
            i18n::lbl_charging(lang)
        } else {
            i18n::lbl_battery(lang)
        };
        info_text.push_str(&format!("   ·   {}: {bat}% ({st})", i18n::lbl_power(lang)));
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
        let label = i18n::mood_label(lang, m);
        let b = if manual_mood == Some(m) {
            button::suggested(label)
        } else {
            button::standard(label)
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
                .push(text::caption(i18n::lbl_test_mood(lang)))
                .push(auto_btn),
        )
        .push(row1)
        .push(row2)
        .into()
}
