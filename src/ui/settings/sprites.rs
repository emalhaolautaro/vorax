use crate::app::Message;
use crate::config::display::Language;
use crate::i18n;
use crate::mood::Mood;
use crate::system::{SystemStats, format_uptime};
use cosmic::iced::{Alignment, Length};
use cosmic::widget::{Column, Row, Space, button, text};
use cosmic::{Element, font};

pub fn view<'a>(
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

    let mut mood_row = Row::new().spacing(6).width(Length::Fill);
    for m in Mood::ALL {
        let label = i18n::mood_label(lang, m);
        let b = if manual_mood == Some(m) {
            button::suggested(label)
        } else {
            button::standard(label)
        }
        .on_press(Message::SetManualMood(Some(m)));
        mood_row = mood_row.push(b);
    }

    Column::new()
        .spacing(8)
        .push(
            Row::new()
                .spacing(8)
                .align_y(Alignment::Center)
                .push(text::body(i18n::lbl_test_mood(lang)).size(14).font(font::bold()))
                .push(auto_btn)
                .push(Space::new().width(Length::Fill))
                .push(text::body(info_text).size(13).font(font::semibold())),
        )
        .push(mood_row)
        .into()
}
