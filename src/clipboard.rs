/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

//! Чтение текста из системного буфера обмена (для пункта "Вставить" в меню ПКМ).
//! Запись идёт через `egui::Context::copy_text`.

pub fn get_text() -> Option<String> {
    let mut cb = arboard::Clipboard::new().ok()?;
    cb.get_text().ok()
}
