/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

//! Чтение текста из системного буфера обмена (для пункта "Вставить" в меню ПКМ).
//! Запись идёт через `egui::Context::copy_text`.

#[cfg(not(target_os = "android"))]
pub fn get_text() -> Option<String> {
    let mut cb = arboard::Clipboard::new().ok()?;
    cb.get_text().ok()
}

/// На Android вставку из буфера обмена выполняет сам egui.
#[cfg(target_os = "android")]
pub fn get_text() -> Option<String> {
    None
}
