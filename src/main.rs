/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

#[cfg(not(target_os = "android"))]
fn main() -> eframe::Result<()> {
    rustcode::run_desktop()
}

// На Android точка входа - `android_main` в lib.rs
#[cfg(target_os = "android")]
fn main() {}
