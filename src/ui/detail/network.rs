use crate::app::Message;
use crate::composure::Composure;
use crate::config::display::Language;
use crate::i18n;
use crate::system::{NetDetail, SystemStats, format_rate};
use crate::ui::sparkline::Sparkline;
use cosmic::iced::{Alignment, Length};
use cosmic::widget::{Column, Row, Space, divider, text};
use cosmic::{Element, font};

/// Vista expandida de Network: sparkline ampliado + lista quieta de sockets activos.
pub fn view<'a>(
    lang: Language,
    composure: &Composure,
    stats: &SystemStats,
    detail: Option<&NetDetail>,
) -> Element<'a, Message> {
    let mut content = Column::new()
        .spacing(8)
        .padding([2, 16, 4, 4])
        .width(Length::Fill);

    // 1. Tasas actuales + Sparkline ampliado
    let rates_header = Row::new()
        .spacing(12)
        .align_y(Alignment::Center)
        .width(Length::Fill)
        .push(text::caption(i18n::lbl_net_throughput(lang)).font(font::bold()))
        .push(Space::new().width(Length::Fill))
        .push(
            text::body(format!("↓ {}", format_rate(stats.net_rx_mbs)))
                .size(13)
                .font(font::semibold()),
        )
        .push(
            text::body(format!("↑ {}", format_rate(stats.net_tx_mbs)))
                .size(13)
                .font(font::semibold()),
        );

    content = content
        .push(rates_header)
        .push(Sparkline::view_height(stats.net_history.clone(), true, 42.0))
        .push(divider::horizontal::default());

    // 2. Lista quieta de sockets activos (proceso → IP:puerto)
    content = content.push(text::caption(i18n::lbl_net_sockets(lang)).font(font::bold()));

    if !composure.has_ss {
        content = content.push(text::caption(i18n::lbl_net_no_ss(lang)));
    } else if let Some(detail) = detail {
        if detail.sockets.is_empty() {
            content = content.push(text::caption(i18n::lbl_net_no_sockets(lang)));
        } else {
            for s in &detail.sockets {
                let tag = format!("{} · {}", s.proto, s.state);
                let row = Row::new()
                    .spacing(8)
                    .align_y(Alignment::Center)
                    .width(Length::Fill)
                    .push(text::body(s.process.clone()).size(13).font(font::semibold()))
                    .push(text::caption("→"))
                    .push(text::body(s.endpoint.clone()).size(12))
                    .push(Space::new().width(Length::Fill))
                    .push(text::caption(tag));
                content = content.push(row);
            }
        }
    } else {
        content = content.push(text::caption(i18n::lbl_loading(lang)));
    }

    content.into()
}
