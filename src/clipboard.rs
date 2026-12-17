/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

#[cfg(not(target_os = "android"))]
pub fn get_text() -> Option<String> {
    let mut cb = arboard::Clipboard::new().ok()?;
    cb.get_text().ok()
}

#[cfg(target_os = "android")]
pub fn get_text() -> Option<String> {
    None
}
