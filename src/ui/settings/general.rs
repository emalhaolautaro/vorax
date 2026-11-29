use crate::app::{ConfigMsg, Message};
use crate::config::VoraxConfig;
use crate::config::display::{Language, TempUnit};
use crate::i18n;
use cosmic::iced::{Alignment, Length};
use cosmic::widget::{Column, Row, Space, button, text};
use cosmic::{Element, font};

const IDLE_OPTIONS: [u64; 5] = [1, 3, 5, 10, 30];
const POPUP_OPTIONS: [u64; 4] = [1, 2, 3, 5];

fn setting_label<'a>(s: &'static str) -> Element<'a, Message> {
    text::body(s).size(14).font(font::bold()).into()
}

pub fn view<'a>(config: &VoraxConfig) -> Element<'a, Message> {
    let lang = config.display.language;

    // 1. Idioma
    let lang_es = pick_btn("Español", lang == Language::Es, ConfigMsg::SetLanguage(Language::Es));
    let lang_en = pick_btn("English", lang == Language::En, ConfigMsg::SetLanguage(Language::En));
    let lang_row = Row::new()
        .spacing(6)
        .align_y(Alignment::Center)
        .push(setting_label(i18n::lbl_language(lang)))
        .push(Space::new().width(Length::Fill))
        .push(lang_es)
        .push(lang_en);

    // 2. Unidad de temperatura
    let unit_c = pick_btn(
        "°C",
        config.display.temp_unit == TempUnit::Celsius,
        ConfigMsg::SetTempUnit(TempUnit::Celsius),
    );
    let unit_f = pick_btn(
        "°F",
        config.display.temp_unit == TempUnit::Fahrenheit,
        ConfigMsg::SetTempUnit(TempUnit::Fahrenheit),
    );
    let unit_row = Row::new()
        .spacing(6)
        .align_y(Alignment::Center)
        .push(setting_label(i18n::lbl_temp_unit(lang)))
        .push(Space::new().width(Length::Fill))
        .push(unit_c)
        .push(unit_f);

    // 3. Intervalo en reposo (popup cerrado)
    let mut idle_row = Row::new()
        .spacing(6)
        .align_y(Alignment::Center)
        .push(setting_label(i18n::lbl_idle_interval(lang)))
        .push(Space::new().width(Length::Fill));
    for secs in IDLE_OPTIONS {
        idle_row = idle_row.push(pick_btn(
            format!("{secs}s"),
            config.polling.idle_secs == secs,
            ConfigMsg::SetIdleSecs(secs),
        ));
    }

    // 4. Intervalo con popup abierto
    let mut popup_row = Row::new()
        .spacing(6)
        .align_y(Alignment::Center)
        .push(setting_label(i18n::lbl_popup_interval(lang)))
        .push(Space::new().width(Length::Fill));
    for secs in POPUP_OPTIONS {
        popup_row = popup_row.push(pick_btn(
            format!("{secs}s"),
            config.polling.popup_secs == secs,
            ConfigMsg::SetPopupSecs(secs),
        ));
    }

    Column::new()
        .spacing(8)
        .push(lang_row)
        .push(unit_row)
        .push(idle_row)
        .push(popup_row)
        .into()
}

fn pick_btn<'a>(label: impl Into<String>, active: bool, msg: ConfigMsg) -> Element<'a, Message> {
    let text_str = label.into();
    let b = if active {
        button::suggested(text_str)
    } else {
        button::standard(text_str)
    };
    b.on_press(Message::Config(msg)).into()
}
