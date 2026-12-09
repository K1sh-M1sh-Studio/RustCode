/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

//! Контекстное меню редактора (правая кнопка мыши):
//! отменить / повторить, вырезать, копировать, вставить, удалить, выделить всё, поиск, переход к строке.

use crate::i18n::Loc;
use crate::util::{byte_idx, cursor_range, replace_range};
use eframe::egui::text::{CCursor, CCursorRange};
use eframe::egui::{self, Key, Modifiers};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EditAction {
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    Delete,
    SelectAll,
    Find,
    GoToLine,
}

fn sel_key(id: egui::Id) -> egui::Id {
    id.with("ctx_menu_sel")
}

fn ctrl(key: &str) -> String {
    if cfg!(target_os = "macos") {
        format!("⌘{key}")
    } else {
        format!("Ctrl+{key}")
    }
}

// У K1sh-M1sh'а нет устройства на MacOS, он не может проверить(

/// Запоминает выделение в момент открытия меню (клик по пункту может увести фокус из редактора).
pub fn remember_selection(ctx: &egui::Context, id: egui::Id) {
    let sel = cursor_range(ctx, id);
    ctx.data_mut(|d| d.insert_temp::<Option<(usize, usize)>>(sel_key(id), sel));
}

/// Выделение (в символах), с которым работает меню: запомненное или текущее.
pub fn selection(ctx: &egui::Context, id: egui::Id) -> Option<(usize, usize)> {
    ctx.data(|d| d.get_temp::<Option<(usize, usize)>>(sel_key(id)))
        .flatten()
        .or_else(|| cursor_range(ctx, id))
}

/// Показывает меню по ПКМ на `resp` и возвращает выбранное действие.
pub fn show(resp: &egui::Response, loc: &Loc, readonly: bool, has_selection: bool) -> Option<EditAction> {
    let mut picked: Option<EditAction> = None;
    let _ = resp.context_menu(|ui| {
        ui.set_min_width(220.0);
        let mut item = |ui: &mut egui::Ui, enabled: bool, label: &str, shortcut: String, action: EditAction| {
            let button = egui::Button::new(label).shortcut_text(shortcut);
            if ui.add_enabled(enabled, button).clicked() {
                picked = Some(action);
                ui.close_menu();
            }
        };
        item(ui, !readonly, loc.ctx_undo.as_str(), ctrl("Z"), EditAction::Undo);
        item(ui, !readonly, loc.ctx_redo.as_str(), ctrl("Shift+Z"), EditAction::Redo);
        ui.separator();
        item(ui, !readonly && has_selection, loc.ctx_cut.as_str(), ctrl("X"), EditAction::Cut);
        item(ui, has_selection, loc.ctx_copy.as_str(), ctrl("C"), EditAction::Copy);
        item(ui, !readonly, loc.ctx_paste.as_str(), ctrl("V"), EditAction::Paste);
        item(ui, !readonly && has_selection, loc.ctx_delete.as_str(), "Del".to_string(), EditAction::Delete);
        ui.separator();
        item(ui, true, loc.ctx_select_all.as_str(), ctrl("A"), EditAction::SelectAll);
        ui.separator();
        item(ui, true, loc.ctx_find.as_str(), ctrl("F"), EditAction::Find);
        item(ui, true, loc.ctx_go_to_line.as_str(), ctrl("G"), EditAction::GoToLine);
    });
    picked
}

/// Применяет действие, меняющее текст или выделение. Возвращает `true`, если текст изменился.
/// Undo/Redo, поиск и переход к строке обрабатываются снаружи.
pub fn apply(action: EditAction, ctx: &egui::Context, id: egui::Id, text: &mut String, readonly: bool) -> bool {
    let n = text.chars().count();
    let (a, b) = selection(ctx, id).map(|(a, b)| (a.min(n), b.min(n))).unwrap_or((n, n));
    let mut changed = false;

    match action {
        EditAction::Copy => {
            if a != b {
                ctx.copy_text(text[byte_idx(text, a)..byte_idx(text, b)].to_string());
            }
        }
        EditAction::Cut if !readonly => {
            if a != b {
                ctx.copy_text(text[byte_idx(text, a)..byte_idx(text, b)].to_string());
                replace_range(ctx, id, text, a, b, "");
                changed = true;
            }
        }
        EditAction::Delete if !readonly => {
            if a != b {
                replace_range(ctx, id, text, a, b, "");
                changed = true;
            }
        }
        EditAction::Paste if !readonly => {
            if let Some(clip) = crate::clipboard::get_text() {
                let clip = clip.replace("\r\n", "\n");
                if !clip.is_empty() {
                    replace_range(ctx, id, text, a, b, &clip);
                    changed = true;
                }
            }
        }
        EditAction::SelectAll => {
            let mut st = egui::TextEdit::load_state(ctx, id).unwrap_or_default();
            st.cursor.set_char_range(Some(CCursorRange::two(CCursor::new(0), CCursor::new(n))));
            st.store(ctx, id);
        }
        _ => {}
    }

    ctx.memory_mut(|m| m.request_focus(id));
    changed
}

/// Отправляет в редактор Ctrl+Z / Ctrl+Shift+Z (у `TextEdit` свой стек отмены).
/// Вызывать до отрисовки `TextEdit` в кадре.
pub fn send_undo(ctx: &egui::Context, id: egui::Id, redo: bool) {
    let modifiers = if redo { Modifiers::COMMAND.plus(Modifiers::SHIFT) } else { Modifiers::COMMAND };
    ctx.memory_mut(|m| m.request_focus(id));
    ctx.input_mut(|i| {
        i.events.push(egui::Event::Key {
            key: Key::Z,
            physical_key: Some(Key::Z),
            pressed: true,
            repeat: false,
            modifiers,
        });
    });
}
