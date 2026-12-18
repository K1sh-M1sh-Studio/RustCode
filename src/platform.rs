/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

//! Differences between PC and Android: app folders, limits, on‑screen keyboard, touch‑style.

#![allow(dead_code)]

use eframe::egui;
use std::path::PathBuf;
use std::sync::OnceLock;

pub const IS_ANDROID: bool = cfg!(target_os = "android");

pub const COMPACT_MAX_WIDTH: f32 = 600.0;
pub const SMALL_SCREEN_MIN_SIDE: f32 = 320.0;

pub const MAX_FILE_BYTES: u64 = if IS_ANDROID { 5 * 1024 * 1024 } else { 20 * 1024 * 1024 };
pub const MAX_HIGHLIGHT_BYTES: usize = if IS_ANDROID { 400_000 } else { 1_500_000 };

struct Dirs {
    internal: Option<PathBuf>,
    external: Option<PathBuf>,
}

static DIRS: OnceLock<Dirs> = OnceLock::new();

pub fn set_app_dirs(internal: Option<PathBuf>, external: Option<PathBuf>) {
    let _ = DIRS.set(Dirs { internal, external });
}

pub fn android_data_dir() -> Option<PathBuf> {
    DIRS.get().and_then(|d| d.internal.clone().or_else(|| d.external.clone()))
}

pub fn projects_dir() -> Option<PathBuf> {
    if !IS_ANDROID {
        return None;
    }
    let d = DIRS.get()?;
    let base = d.external.clone().or_else(|| d.internal.clone())?;
    let p = base.join("projects");
    let _ = std::fs::create_dir_all(&p);
    Some(p)
}

#[cfg(target_os = "android")]
static ANDROID_APP: OnceLock<android_activity::AndroidApp> = OnceLock::new();

#[cfg(target_os = "android")]
pub fn set_android_app(app: android_activity::AndroidApp) {
    let _ = ANDROID_APP.set(app);
}

#[cfg(target_os = "android")]
pub fn sync_soft_keyboard(ctx: &egui::Context) {
    use std::sync::atomic::{AtomicBool, Ordering};
    static SHOWN: AtomicBool = AtomicBool::new(false);
    let want = ctx.wants_keyboard_input();
    if SHOWN.swap(want, Ordering::Relaxed) != want {
        if let Some(app) = ANDROID_APP.get() {
            if want {
                app.show_soft_input(true);
            } else {
                app.hide_soft_input(true);
            }
        }
    }
}

#[cfg(not(target_os = "android"))]
pub fn sync_soft_keyboard(_ctx: &egui::Context) {}

pub fn touch_style(s: &mut egui::Style) {
    s.spacing.item_spacing = egui::vec2(8.0, 8.0);
    s.spacing.button_padding = egui::vec2(10.0, 8.0);
    s.spacing.interact_size = egui::vec2(40.0, 36.0);
    s.spacing.scroll = egui::style::ScrollStyle { bar_width: 12.0, ..egui::style::ScrollStyle::solid() };
    s.interaction.interact_radius = 8.0;
    s.animation_time = 0.0;
}

/// Opens a web page in the default browser. `open::that` does not work on Android
/// (it needs the `am` command), so the system browser is started through JNI by `webbrowser`.
#[cfg(target_os = "android")]
pub fn open_url(url: &str) -> bool {
    webbrowser::open(url).is_ok()
}

#[cfg(not(target_os = "android"))]
pub fn open_url(url: &str) -> bool {
    open::that(url).is_ok()
}

/// If Android reports a pixel density of 1.0 on a high-resolution phone screen, all text is rendered
/// at low resolution and looks pixelated. In that case the scale is derived from the screen size.
#[cfg(target_os = "android")]
pub fn fix_scale(ctx: &egui::Context) {
    use std::sync::atomic::{AtomicBool, Ordering};
    static DONE: AtomicBool = AtomicBool::new(false);
    let size = ctx.screen_rect().size();
    if size.x <= 1.0 || DONE.swap(true, Ordering::Relaxed) {
        return;
    }
    let ppp = ctx.pixels_per_point();
    let min_px = size.x.min(size.y) * ppp;
    log::info!("RustCode: pixels_per_point = {ppp}, screen = {}x{} px", size.x * ppp, size.y * ppp);
    if ppp < 1.3 && size.x.min(size.y) > 700.0 && min_px <= 1600.0 {
        ctx.set_pixels_per_point((min_px / 411.0).clamp(1.5, 3.5));
    }
}

#[cfg(not(target_os = "android"))]
pub fn fix_scale(_ctx: &egui::Context) {}
