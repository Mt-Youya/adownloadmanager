//! Dioxus window icon helper built from the shared ADM brand pixels.

pub fn build_window_icon() -> Option<dioxus::desktop::tao::window::Icon> {
    let (rgba, w, h) = adm_desktop_core::tray::brand_icon_rgba(64);
    dioxus::desktop::tao::window::Icon::from_rgba(rgba, w, h).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_icon_uses_official_brand_artwork() {
        assert!(build_window_icon().is_some());
    }
}
