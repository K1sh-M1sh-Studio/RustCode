/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
mod clipboard;
mod editor;
mod git;
mod highlight;
mod i18n;
mod settings;
mod terminal;
mod util;
mod version;

use app::App;
use eframe::egui;
use std::path::PathBuf;

fn main() -> eframe::Result<()> {
    println!("Version: {}", version::get_version());
    let opts = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 800.0])
            .with_decorations(false)
            .with_transparent(true)
            .with_icon(
                eframe::icon_data::from_png_bytes(include_bytes!("../images/icon.png"))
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
                let p = PathBuf::from(arg);
                if p.is_dir() { app.set_root(p); }
                else if p.is_file() { app.open_file(p); }
            }
            Ok(Box::new(app))
        }),
    )
}
