use crate::app::Message;
use cosmic::iced::widget::canvas::{self, Canvas, Frame, Geometry, Path, Stroke};
use cosmic::iced::{Color, Length, Point, Rectangle};
use cosmic::{Element, Renderer, Theme};

/// Gráfico sparkline liviano dibujado con `iced::widget::canvas` usando el color de acento del tema.
pub struct Sparkline {
    points: Vec<f32>,
    use_accent: bool,
}

impl Sparkline {
    pub fn view<'a>(points: Vec<f32>, use_accent: bool) -> Element<'a, Message> {
        Self::view_height(points, use_accent, 22.0)
    }

    pub fn view_height<'a>(points: Vec<f32>, use_accent: bool, height: f32) -> Element<'a, Message> {
        Canvas::new(Self { points, use_accent })
            .width(Length::Fill)
            .height(Length::Fixed(height))
            .into()
    }
}

impl canvas::Program<Message, Theme, Renderer> for Sparkline {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        theme: &Theme,
        bounds: Rectangle,
        _cursor: cosmic::iced::mouse::Cursor,
    ) -> Vec<Geometry<Renderer>> {
        let mut frame = Frame::new(renderer, bounds.size());
        let c = theme.cosmic();

        let line_color: Color = if self.use_accent {
            c.accent_color().into()
        } else {
            let mut acc: Color = c.accent_color().into();
            // Tono ligeramente más suave para diferenciar red de disco manteniendo armonía
            acc.a = 0.72;
            acc
        };

        let n = self.points.len();
        if n >= 2 {
            let max_val = self.points.iter().copied().fold(0.5_f32, f32::max);
            let pad_y = 3.0;
            let usable_h = (bounds.height - pad_y * 2.0).max(1.0);
            let step_x = bounds.width / (n - 1) as f32;

            let path = Path::new(|b| {
                for (i, &val) in self.points.iter().enumerate() {
                    let x = i as f32 * step_x;
                    let norm = (val / max_val).clamp(0.0, 1.0);
                    let y = bounds.height - pad_y - norm * usable_h;
                    if i == 0 {
                        b.move_to(Point::new(x, y));
                    } else {
                        b.line_to(Point::new(x, y));
                    }
                }
            });

            frame.stroke(
                &path,
                Stroke::default().with_color(line_color).with_width(1.8),
            );
        }

        vec![frame.into_geometry()]
    }
}
