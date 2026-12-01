#![allow(dead_code)]
use cosmic::widget::icon;

// Íconos SVG simbólicos minimalistas (se tiñen automáticamente con el tema de COSMIC).

const CPU_SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="6" y="6" width="12" height="12" rx="2"/><rect x="9" y="9" width="6" height="6"/><path d="M9 2v4M15 2v4M9 18v4M15 18v4M2 9h4M2 15h4M18 9h4M18 15h4"/></svg>"#;

const RAM_SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="2" y="7" width="20" height="10" rx="2"/><path d="M6 17v3M10 17v3M14 17v3M18 17v3M7 11h2M11 11h2M15 11h2"/></svg>"#;

const GPU_SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="2" y="6" width="20" height="12" rx="2"/><circle cx="9" cy="12" r="3"/><path d="M15 10h4M15 14h4M6 18v2M10 18v2"/></svg>"#;

const VRAM_SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="6" width="18" height="12" rx="2"/><path d="M7 10v4M10 10v4M14 10v4M17 10v4M7 18v2M12 18v2M17 18v2"/></svg>"#;

const SWAP_SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M7 7h11l-3-3M17 17H6l3 3"/><path d="M18 7l-3 3M6 17l3-3"/></svg>"#;

const DISK_SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><ellipse cx="12" cy="5" rx="8" ry="3"/><path d="M4 5v14c0 1.7 3.6 3 8 3s8-1.3 8-3V5"/><path d="M4 12c0 1.7 3.6 3 8 3s8-1.3 8-3"/></svg>"#;

const STORAGE_SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="5" width="18" height="14" rx="2"/><path d="M3 13h18M7 16h.01M11 16h.01"/></svg>"#;

const NET_SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3a14 14 0 0 1 0 18M12 3a14 14 0 0 0 0 18"/></svg>"#;

const BATTERY_SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="2" y="7" width="17" height="10" rx="2"/><path d="M22 11v2M10 9l-2 3h4l-2 3"/></svg>"#;

pub fn cpu() -> icon::Handle {
    icon::from_svg_bytes(CPU_SVG).symbolic(true)
}

pub fn ram() -> icon::Handle {
    icon::from_svg_bytes(RAM_SVG).symbolic(true)
}

pub fn gpu() -> icon::Handle {
    icon::from_svg_bytes(GPU_SVG).symbolic(true)
}

pub fn vram() -> icon::Handle {
    icon::from_svg_bytes(VRAM_SVG).symbolic(true)
}

pub fn swap() -> icon::Handle {
    icon::from_svg_bytes(SWAP_SVG).symbolic(true)
}

pub fn disk() -> icon::Handle {
    icon::from_svg_bytes(DISK_SVG).symbolic(true)
}

pub fn storage() -> icon::Handle {
    icon::from_svg_bytes(STORAGE_SVG).symbolic(true)
}

pub fn net() -> icon::Handle {
    icon::from_svg_bytes(NET_SVG).symbolic(true)
}

pub fn battery() -> icon::Handle {
    icon::from_svg_bytes(BATTERY_SVG).symbolic(true)
}
