/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

//! The terminal on Android is unavailable (no pseudo‑terminal). A stub with the same interface.

use eframe::egui;
use std::path::Path;

pub struct Terminal {
    pub title: String,
}

impl Terminal {
    pub fn spawn(_ctx: &egui::Context, _shell: &str, _cwd: &Path, _title: String) -> Result<Self, String> {
        Err("terminal is not supported on Android".to_string())
    }

    pub fn ui(&mut self, _ui: &mut egui::Ui, _font_size: f32) -> bool {
        false
    }
}
