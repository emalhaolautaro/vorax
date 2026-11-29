use crate::app::Message;
use crate::ui::sparkline::Sparkline;
use cosmic::iced::{Alignment, Border, Color, Length};
use cosmic::widget::{Column, Row, Space, container, icon, text};
use cosmic::{Element, Theme, theme};

pub fn card_style(t: &Theme) -> cosmic::iced::widget::container::Style {
    let c = t.cosmic();
    let bg: Color = c.primary_container_color().into();
    let mut border_col: Color = c.on_bg_color().into();
    border_col.a = 0.14;
    cosmic::iced::widget::container::Style {
        background: Some(bg.into()),
        border: Border {
            color: border_col,
            width: 1.0,
            radius: 12.0.into(),
        },
        ..Default::default()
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
        .spacing(6)
        .push(top_row)
        .push(accent_bar(fraction));

    if let Some(sub) = subtitle {
        body = body.push(text::caption(sub));
    }

    container(body)
        .padding([8, 10])
        .width(Length::FillPortion(1))
        .height(Length::Fixed(72.0))
        .class(theme::Container::custom(card_style))
        .into()
}

pub fn spark_card<'a>(
    ic: icon::Handle,
    title: &'static str,
    left_rate: String,
    right_rate: String,
    points: Vec<f32>,
    use_accent: bool,
) -> Element<'a, Message> {
    let rates_row = Row::new()
        .width(Length::Fill)
        .push(text::caption(left_rate))
        .push(Space::new().width(Length::Fill))
        .push(text::caption(right_rate));

    let text_col = Column::new()
        .spacing(2)
        .width(Length::Fill)
        .push(text::caption(title))
        .push(rates_row);

    let top_row = Row::new()
        .spacing(8)
        .align_y(Alignment::Center)
        .push(icon::icon(ic).size(20))
        .push(text_col);

    let body = Column::new()
        .spacing(4)
        .push(top_row)
        .push(Sparkline::view(points, use_accent));

    container(body)
        .padding([8, 10])
        .width(Length::FillPortion(1))
        .height(Length::Fixed(72.0))
        .class(theme::Container::custom(card_style))
        .into()
}
