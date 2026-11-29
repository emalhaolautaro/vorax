use crate::mood::Mood;
use cosmic::iced::widget::image::FilterMethod;
use cosmic::iced::{ContentFit, Length};
use cosmic::widget::{Image, image};

/// Embebe los 6 sprites PNG dentro del binario y centraliza la selección y renderizado
/// del asset según el estado actual (listo para sumar frames de animación a futuro).
pub struct SpriteSet {
    idle: image::Handle,
    melted: image::Handle,
    dizzy: image::Handle,
    tired: image::Handle,
    scared: image::Handle,
    sleep: image::Handle,
}

impl SpriteSet {
    pub fn load() -> Self {
        Self {
            idle: image::Handle::from_bytes(include_bytes!("../assets/idle.png").as_slice()),
            melted: image::Handle::from_bytes(include_bytes!("../assets/melted.png").as_slice()),
            dizzy: image::Handle::from_bytes(include_bytes!("../assets/dizzy.png").as_slice()),
            tired: image::Handle::from_bytes(include_bytes!("../assets/tired.png").as_slice()),
            scared: image::Handle::from_bytes(include_bytes!("../assets/scared.png").as_slice()),
            sleep: image::Handle::from_bytes(include_bytes!("../assets/sleep.png").as_slice()),
        }
    }

    pub fn for_mood(&self, mood: Mood) -> image::Handle {
        match mood {
            Mood::Idle => self.idle.clone(),
            Mood::Melted => self.melted.clone(),
            Mood::Dizzy => self.dizzy.clone(),
            Mood::Tired => self.tired.clone(),
            Mood::Scared => self.scared.clone(),
            Mood::Sleep => self.sleep.clone(),
        }
    }

    /// Devuelve el widget `Image` ya configurado para pixel art nítido (`Nearest`) y cuadrado fijo.
    pub fn view(&self, mood: Mood, size: f32) -> Image<'_> {
        image(self.for_mood(mood))
            .width(Length::Fixed(size))
            .height(Length::Fixed(size))
            .content_fit(ContentFit::Contain)
            .filter_method(FilterMethod::Nearest)
    }
}
