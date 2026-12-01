mod app;
mod composure;
mod config;
mod i18n;
mod icons;
mod mood;
mod sprites;
mod system;
mod ui;

fn main() -> cosmic::iced::Result {
    // `cosmic::applet::run` reemplaza a `cosmic::app::run` para applets de panel:
    // - Lee automáticamente las variables COSMIC_PANEL_* (tamaño, ancla, fondo, etc.)
    // - Conecta el applet al compositor Wayland anidado de `cosmic-panel` (WAYLAND_SOCKET)
    // - Arranca el ciclo de vida Elm (init -> update -> view / view_window) de `VoraxApplet`
    cosmic::applet::run::<app::VoraxApplet>(())
}
