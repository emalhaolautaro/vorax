use crate::app::{ConfigMsg, Message, ThresholdId};
use crate::config::VoraxConfig;
use crate::i18n;
use cosmic::iced::{Alignment, Length};
use cosmic::widget::{Column, Row, Space, button, text};
use cosmic::{Element, font};

pub fn view<'a>(config: &VoraxConfig) -> Element<'a, Message> {
    let lang = config.display.language;
    let t = &config.thresholds;
    let unit = config.display.temp_unit;

    let col_left = Column::new()
        .spacing(6)
        .width(Length::FillPortion(1))
        .push(stepper(
            i18n::lbl_thr_cpu(lang),
            format!("{:.0}%", t.cpu_scared),
            ThresholdId::CpuScared,
            5,
        ))
        .push(stepper(
            i18n::lbl_thr_ram(lang),
            format!("{:.0}%", t.ram_dizzy),
            ThresholdId::RamDizzy,
            5,
        ))
        .push(stepper(
            i18n::lbl_thr_temp(lang),
            unit.format(t.temp_melted_c),
            ThresholdId::TempMelted,
            2,
        ));

    let col_right = Column::new()
        .spacing(6)
        .width(Length::FillPortion(1))
        .push(stepper(
            i18n::lbl_thr_bat_low(lang),
            format!("{}%", t.battery_tired),
            ThresholdId::BatteryTired,
            5,
        ))
        .push(stepper(
            i18n::lbl_thr_bat_crit(lang),
            format!("{}%", t.battery_scared),
            ThresholdId::BatteryScared,
            5,
        ))
        .push(stepper(
            i18n::lbl_thr_uptime(lang),
            format!("{}h", t.uptime_tired_hours),
            ThresholdId::UptimeTired,
            1,
        ));

    Row::new()
        .spacing(16)
        .width(Length::Fill)
        .push(col_left)
        .push(col_right)
        .into()
}

fn stepper<'a>(label: &'static str, value: String, id: ThresholdId, step: i32) -> Element<'a, Message> {
    Row::new()
        .spacing(6)
        .align_y(Alignment::Center)
        .width(Length::Fill)
        .push(text::body(label).size(14).font(font::bold()))
        .push(Space::new().width(Length::Fill))
        .push(button::standard("−").on_press(Message::Config(ConfigMsg::AdjustThreshold(id, -step))))
        .push(text::body(value).size(14).font(font::bold()))
        .push(button::standard("+").on_press(Message::Config(ConfigMsg::AdjustThreshold(id, step))))
        .into()
}
