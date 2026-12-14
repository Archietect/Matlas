//! Massif's icon while it runs (Settings ▸ Appearance ▸ App icon): the
//! anthracite menhir, the crème one, or the one that matches the theme,
//! anthracite in the dark and crème in the light. The window and taskbar
//! icon changes through egui on Windows and Linux, the Dock icon through
//! AppKit on macOS. Closed, Massif shows the anthracite icon of its bundle
//! and its executable.

use serde::{Deserialize, Serialize};
use std::sync::{Arc, OnceLock};

/// The icon chosen in the settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub(crate) enum AppIcon {
    #[default]
    MatchTheme,
    Anthracite,
    Creme,
}

/// One of the two finishes of the menhir.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum IconArt {
    Anthracite,
    Creme,
}

impl AppIcon {
    pub(crate) const ALL: [AppIcon; 3] = [AppIcon::MatchTheme, AppIcon::Anthracite, AppIcon::Creme];

    /// The finish shown under a dark or a light theme.
    pub(crate) fn art(self, dark: bool) -> IconArt {
        match self {
            AppIcon::MatchTheme if dark => IconArt::Anthracite,
            AppIcon::MatchTheme => IconArt::Creme,
            AppIcon::Anthracite => IconArt::Anthracite,
            AppIcon::Creme => IconArt::Creme,
        }
    }
}

fn decode(bytes: &[u8]) -> Arc<egui::IconData> {
    let image = image::load_from_memory(bytes).expect("the icon is a PNG").into_rgba8();
    let (width, height) = image.dimensions();
    Arc::new(egui::IconData { rgba: image.into_raw(), width, height })
}

/// The window icon of a finish, full bleed (decoded once).
pub(crate) fn window(art: IconArt) -> Arc<egui::IconData> {
    static ANTHRACITE: OnceLock<Arc<egui::IconData>> = OnceLock::new();
    static CREME: OnceLock<Arc<egui::IconData>> = OnceLock::new();
    match art {
        IconArt::Anthracite => ANTHRACITE.get_or_init(|| decode(include_bytes!("../assets/icon.png"))).clone(),
        IconArt::Creme => CREME.get_or_init(|| decode(include_bytes!("../assets/icon-creme.png"))).clone(),
    }
}

/// The Dock icon of a finish, with the margins macOS gives app icons.
#[cfg(target_os = "macos")]
fn dock(art: IconArt) -> Arc<egui::IconData> {
    static ANTHRACITE: OnceLock<Arc<egui::IconData>> = OnceLock::new();
    static CREME: OnceLock<Arc<egui::IconData>> = OnceLock::new();
    match art {
        IconArt::Anthracite => ANTHRACITE.get_or_init(|| decode(include_bytes!("../assets/dock-anthracite.png"))).clone(),
        IconArt::Creme => CREME.get_or_init(|| decode(include_bytes!("../assets/dock-creme.png"))).clone(),
    }
}

/// The icon the app starts with, before its settings are read: eframe
/// gives it to the Dock on macOS, so there it has the Dock's margins.
pub(crate) fn startup() -> Arc<egui::IconData> {
    #[cfg(target_os = "macos")]
    return dock(IconArt::Anthracite);
    #[cfg(not(target_os = "macos"))]
    window(IconArt::Anthracite)
}

/// Show `art` as the running app's icon.
pub(crate) fn show(ctx: &egui::Context, art: IconArt) {
    ctx.send_viewport_cmd_to(egui::ViewportId::ROOT, egui::ViewportCommand::Icon(Some(window(art))));
    #[cfg(target_os = "macos")]
    set_dock(&dock(art));
}

/// The Dock icon, as eframe sets it at the start: from raw pixels, as an
/// NSImage made from a PNG may load another libpng (egui issue 7155).
#[cfg(target_os = "macos")]
fn set_dock(icon: &egui::IconData) {
    use objc2::{AnyThread as _, MainThreadMarker};
    use objc2_app_kit::{NSApplication, NSBitmapImageRep, NSDeviceRGBColorSpace, NSImage};
    use objc2_foundation::NSSize;
    let Some(mtm) = MainThreadMarker::new() else { return };
    let (w, h) = (icon.width as isize, icon.height as isize);
    // SAFETY: null planes: the representation allocates w × h RGBA bytes of
    // its own, which the pixels are copied into.
    let Some(rep) = (unsafe {
        NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bytesPerRow_bitsPerPixel(NSBitmapImageRep::alloc(), std::ptr::null_mut(), w, h, 8, 4, true, false, NSDeviceRGBColorSpace, w * 4, 32)
    }) else {
        return;
    };
    let data = rep.bitmapData();
    if data.is_null() || icon.rgba.len() != (w * h * 4) as usize {
        return;
    }
    // SAFETY: `data` holds w × h × 4 bytes, as many as `rgba`.
    unsafe { std::ptr::copy_nonoverlapping(icon.rgba.as_ptr(), data, icon.rgba.len()) };
    let image = NSImage::initWithSize(NSImage::alloc(), NSSize::new(w as f64, h as f64));
    image.addRepresentation(&rep);
    // SAFETY: on the main thread, with an image of our own.
    unsafe { NSApplication::sharedApplication(mtm).setApplicationIconImage(Some(&image)) };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_choice_shows_its_finish_under_each_theme() {
        assert_eq!(AppIcon::default(), AppIcon::MatchTheme);
        assert_eq!(AppIcon::MatchTheme.art(true), IconArt::Anthracite);
        assert_eq!(AppIcon::MatchTheme.art(false), IconArt::Creme);
        for dark in [true, false] {
            assert_eq!(AppIcon::Anthracite.art(dark), IconArt::Anthracite);
            assert_eq!(AppIcon::Creme.art(dark), IconArt::Creme);
        }
    }

    #[test]
    fn the_icons_decode_square() {
        for art in [IconArt::Anthracite, IconArt::Creme] {
            let icon = window(art);
            assert!(icon.width == icon.height && icon.width >= 256);
        }
    }
}
