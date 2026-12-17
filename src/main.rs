/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

#[cfg(not(target_os = "android"))]
fn main() -> eframe::Result<()> {
    println!("[Platform]: PC (Widows or Linux)");
    rustcode::run_desktop()
}

#[cfg(target_os = "android")]
fn main() {}
