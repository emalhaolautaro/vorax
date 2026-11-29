mod general;
mod metrics;
mod sprites;
mod thresholds;

use crate::app::{ConfigMsg, Message};
use crate::config::VoraxConfig;
use crate::i18n;
use crate::mood::Mood;
use crate::system::SystemStats;
use cosmic::Element;
use cosmic::iced::{Alignment, Length};
use cosmic::widget::{Column, Row, Space, button, container, divider};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SettingsTab {
    #[default]
    General,
    Thresholds,
    Metrics,
    Sprites,
}

impl SettingsTab {
    const ALL: [Self; 4] = [Self::General, Self::Thresholds, Self::Metrics, Self::Sprites];
}

/// Menú de configuración con 4 pestañas + botón de restaurar valores de fábrica.
pub fn settings_drawer<'a>(
    config: &VoraxConfig,
    active_tab: SettingsTab,
    stats: &SystemStats,
    manual_mood: Option<Mood>,
) -> Element<'a, Message> {
    let lang = config.display.language;

    let mut tab_bar = Row::new().spacing(6).align_y(Alignment::Center);
    for tab in SettingsTab::ALL {
        let label = match tab {
            SettingsTab::General => i18n::tab_general(lang),
            SettingsTab::Thresholds => i18n::tab_thresholds(lang),
            SettingsTab::Metrics => i18n::tab_metrics(lang),
            SettingsTab::Sprites => i18n::tab_sprites(lang),
        };
        let b = if tab == active_tab {
            button::suggested(label)
        } else {
            button::standard(label)
        }
        .on_press(Message::SelectSettingsTab(tab));
        tab_bar = tab_bar.push(b);
    }

    let reset_btn = button::text(i18n::lbl_reset(lang))
        .on_press(Message::Config(ConfigMsg::ResetDefaults));
    tab_bar = tab_bar
        .push(Space::new().width(Length::Fill))
        .push(reset_btn);

    let body = match active_tab {
        SettingsTab::General => general::view(config),
        SettingsTab::Thresholds => thresholds::view(config),
        SettingsTab::Metrics => metrics::view(config),
        SettingsTab::Sprites => sprites::view(lang, stats, manual_mood),
    };

    // Altura fija para el cuerpo de las pestañas: evita que `Autosize` dispare
    // un resize/reposition de `xdg_popup` en Wayland al cambiar entre pestañas.
    let fixed_body = container(body)
        .width(Length::Fill)
        .height(Length::Fixed(165.0));

    Column::new()
        .spacing(10)
        .push(divider::horizontal::default())
        .push(tab_bar)
        .push(fixed_body)
        .into()
}
