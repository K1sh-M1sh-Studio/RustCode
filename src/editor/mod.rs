/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

//! Редактор: клавиатурный ввод, автодополнение, отрисовка и контекстное меню (ПКМ).
//! Модули не зависят от структуры `App` - работают с `egui::Context` и текстом вкладки.

pub mod autocomplete;
pub mod context_menu;
pub mod keys;
pub mod paint;

pub use autocomplete::Autocomplete;
pub use context_menu::EditAction;
