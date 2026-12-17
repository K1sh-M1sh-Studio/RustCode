/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

//! Различия между ПК и Android: папки приложения, лимиты, экранная клавиатура, сенсорный стиль.

#![allow(dead_code)]

use eframe::egui;
use std::path::PathBuf;
use std::sync::OnceLock;

pub const IS_ANDROID: bool = cfg!(target_os = "android");

/// Окно уже этого (в точках) считается телефонным: компактное меню, панель на весь экран.
pub const COMPACT_MAX_WIDTH: f32 = 600.0;
/// Если меньшая сторона экрана меньше этого значения, показывается предупреждение «Экран маленький».
pub const SMALL_SCREEN_MIN_SIDE: f32 = 320.0;

/// Самый большой файл, который можно открыть (на телефоне меньше).
pub const MAX_FILE_BYTES: u64 = if IS_ANDROID { 5 * 1024 * 1024 } else { 20 * 1024 * 1024 };
/// Файлы больше этого размера показываются без подсветки синтаксиса (она самая тяжёлая часть).
pub const MAX_HIGHLIGHT_BYTES: usize = if IS_ANDROID { 400_000 } else { 1_500_000 };

struct Dirs {
    internal: Option<PathBuf>,
    external: Option<PathBuf>,
}

static DIRS: OnceLock<Dirs> = OnceLock::new();

/// Папки приложения, которые сообщает Android (вызывается из `android_main`).
pub fn set_app_dirs(internal: Option<PathBuf>, external: Option<PathBuf>) {
    let _ = DIRS.set(Dirs { internal, external });
}

/// Закрытая папка приложения: настройки, сессия, доверенные папки.
pub fn android_data_dir() -> Option<PathBuf> {
    DIRS.get().and_then(|d| d.internal.clone().or_else(|| d.external.clone()))
}

/// Папка проектов на Android; её видно в файловых менеджерах.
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

/// Показывает экранную клавиатуру, когда фокус в поле ввода, и прячет её, когда фокус ушёл.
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

/// Крупные элементы и отсутствие анимаций: удобнее для пальца и меньше нагрузка на процессор.
pub fn touch_style(s: &mut egui::Style) {
    s.spacing.item_spacing = egui::vec2(8.0, 8.0);
    s.spacing.button_padding = egui::vec2(10.0, 8.0);
    s.spacing.interact_size = egui::vec2(40.0, 36.0);
    s.spacing.scroll = egui::style::ScrollStyle { bar_width: 12.0, ..egui::style::ScrollStyle::solid() };
    s.interaction.interact_radius = 8.0;
    s.animation_time = 0.0;
}
