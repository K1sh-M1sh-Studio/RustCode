/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

//! RustCode: a library with an application. On PC, it is launched by `main.rs`, on Android — by `android_main`.

mod app;
mod clipboard;
mod editor;
#[cfg(target_os = "android")]
mod fonts;
mod git;
mod highlight;
mod i18n;
mod platform;
mod settings;
#[cfg(not(target_os = "android"))]
mod terminal;
#[cfg(target_os = "android")]
#[path = "terminal_stub.rs"]
mod terminal;
mod util;
mod version;

use app::App;

#[cfg(not(target_os = "android"))]
pub fn run_desktop() -> eframe::Result<()> {
    use eframe::egui;
    use std::path::PathBuf;

    println!("Version: {}", version::get_version());
    let opts = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 800.0])
            .with_decorations(false)
            .with_transparent(true)
            .with_icon(
                eframe::icon_data::from_png_bytes(include_bytes!("../images/IconPNG/Icon 256.png"))
                    .unwrap_or_default(),
            ),
        persist_window: true,
        ..Default::default()
    };
    eframe::run_native(
        "RustCode",
        opts,
        Box::new(|cc| {
            let mut app = App::new(cc);
            if let Some(arg) = std::env::args().nth(1) {
                app.set_startup_arg(PathBuf::from(arg));
            }
            Ok(Box::new(app))
        }),
    )
}

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: android_activity::AndroidApp) {
    android_logger::init_once(android_logger::Config::default().with_max_level(log::LevelFilter::Info));
    platform::set_app_dirs(app.internal_data_path(), app.external_data_path());
    platform::set_android_app(app.clone());

    let opts = eframe::NativeOptions { android_app: Some(app), ..Default::default() };
    if let Err(e) = eframe::run_native("RustCode", opts, Box::new(|cc| Ok(Box::new(App::new(cc))))) {
        log::error!("RustCode: {e}");
    }
}
