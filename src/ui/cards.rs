use crate::app::Message;
use crate::ui::detail::DetailModule;
use crate::ui::sparkline::Sparkline;
use cosmic::iced::{Alignment, Border, Color, Length};
use cosmic::widget::{Column, Row, Space, button, container, icon, text};
use cosmic::{Element, Theme, theme};

pub const CARD_HEIGHT: f32 = 86.0;

pub fn card_button_style(t: &Theme, highlighted: bool) -> cosmic::widget::button::Style {
    let c = t.cosmic();
    let mut bg: Color = c.primary_container_color().into();
    let mut border_col: Color = c.on_bg_color().into();

    if highlighted {
        let accent: Color = c.accent_color().into();
        border_col = accent;
        border_col.a = 0.65;
        bg.a = (bg.a + 0.08).min(1.0);
    } else {
        border_col.a = 0.14;
    }

    cosmic::widget::button::Style {
        background: Some(bg.into()),
        border_radius: 12.0.into(),
        border_width: 1.0,
        border_color: border_col,
        text_color: Some(c.on_bg_color().into()),
        icon_color: Some(c.on_bg_color().into()),
        ..Default::default()
    }
}

fn card_button_class() -> theme::Button {
    theme::Button::Custom {
        active: Box::new(|_, t| card_button_style(t, false)),
        disabled: Box::new(|t| card_button_style(t, false)),
        hovered: Box::new(|_, t| card_button_style(t, true)),
        pressed: Box::new(|_, t| card_button_style(t, true)),
    }
}

pub fn accent_bar<'a>(fraction: f32) -> Element<'a, Message> {
    let frac = fraction.clamp(0.0, 1.0);
    let fill_portion = ((frac * 100.0).round() as u16).max(if frac > 0.0 { 2 } else { 0 });
    let empty_portion = 100u16.saturating_sub(fill_portion);

    let mut bar_row = Row::new().height(Length::Fixed(6.0));
    if fill_portion > 0 {
        bar_row = bar_row.push(
            container(Space::new().height(Length::Fill))
                .width(Length::FillPortion(fill_portion))
                .height(Length::Fill)
                .class(theme::Container::custom(|t| {
                    let accent: Color = t.cosmic().accent_color().into();
                    cosmic::iced::widget::container::Style {
                        background: Some(accent.into()),
                        border: Border {
                            radius: 4.0.into(),
                            ..Default::default()
                        },
                        ..Default::default()
                    }
                })),
        );
    }
    if empty_portion > 0 {
        bar_row = bar_row.push(Space::new().width(Length::FillPortion(empty_portion)));
    }

    container(bar_row)
        .width(Length::Fill)
        .height(Length::Fixed(6.0))
        .class(theme::Container::custom(|t| {
            let mut track: Color = t.cosmic().on_bg_color().into();
            track.a = 0.14;
            cosmic::iced::widget::container::Style {
                background: Some(track.into()),
                border: Border {
                    radius: 4.0.into(),
                    ..Default::default()
                },
                ..Default::default()
            }
        }))
        .into()
}

pub fn bar_card<'a>(
    module: DetailModule,
    ic: icon::Handle,
    title: &'static str,
    primary_value: String,
    right_value: String,
    subtitle: Option<String>,
    fraction: f32,
) -> Element<'a, Message> {
    let mut val_row = Row::new()
        .align_y(Alignment::Center)
        .push(text::body(primary_value).size(15));
    if !right_value.is_empty() {
        val_row = val_row
            .push(Space::new().width(Length::Fill))
            .push(text::caption(right_value));
    }

    let text_col = Column::new()
        .spacing(2)
        .width(Length::Fill)
        .push(text::caption(title))
        .push(val_row);

    let top_row = Row::new()
        .spacing(8)
        .align_y(Alignment::Center)
        .push(icon::icon(ic).size(20))
        .push(text_col);

    let mut body = Column::new()
        .spacing(5)
        .width(Length::Fill)
        .push(top_row)
        .push(accent_bar(fraction));

    if let Some(sub) = subtitle {
        body = body.push(text::caption(sub));
    }

    button::custom(body)
        .padding([8, 10])
        .width(Length::FillPortion(1))
        .height(Length::Fixed(CARD_HEIGHT))
        .class(card_button_class())
        .on_press(Message::OpenDetail(module))
        .into()
}

pub fn spark_card<'a>(
    module: DetailModule,
    ic: icon::Handle,
    title: &'static str,
    left_rate: String,
    right_rate: String,
    subtitle: Option<String>,
    points: Vec<f32>,
    use_accent: bool,
) -> Element<'a, Message> {
    let rates_row = Row::new()
        .width(Length::Fill)
        .push(text::caption(left_rate))
        .push(Space::new().width(Length::Fill))
        .push(text::caption(right_rate));

    let mut title_row = Row::new()
        .width(Length::Fill)
        .push(text::caption(title));
    if let Some(sub) = subtitle {
        title_row = title_row
            .push(Space::new().width(Length::Fill))
            .push(text::caption(sub));
    }

    let text_col = Column::new()
        .spacing(2)
        .width(Length::Fill)
        .push(title_row)
        .push(rates_row);

    let top_row = Row::new()
        .spacing(8)
        .align_y(Alignment::Center)
        .push(icon::icon(ic).size(20))
        .push(text_col);

    let body = Column::new()
        .spacing(4)
        .width(Length::Fill)
        .push(top_row)
        .push(Sparkline::view(points, use_accent));

    button::custom(body)
        .padding([8, 10])
        .width(Length::FillPortion(1))
        .height(Length::Fixed(CARD_HEIGHT))
        .class(card_button_class())
        .on_press(Message::OpenDetail(module))
        .into()
}
