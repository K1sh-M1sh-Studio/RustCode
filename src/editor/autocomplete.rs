/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

//! Автодополнение слов в редакторе.

use crate::util::{byte_idx, cursor_range, replace_range};
use eframe::egui::{self, Key, Modifiers};
use std::time::Instant;

#[derive(Default)]
pub struct Autocomplete {
    pub open: bool,
    pub idx: usize,
    pub suggestions: Vec<String>,
    pub start_char: usize,
}

impl Autocomplete {
    /// Пересчитывает подсказки для слова под курсором после изменения текста.
    pub fn refresh(&mut self, all: &[String], text: &str, cursor_char: usize) {
        let byte_a = byte_idx(text, cursor_char);
        let text_before = &text[..byte_a];
        let byte_start = text_before
            .char_indices()
            .rev()
            .find(|&(_, c)| !c.is_alphanumeric() && c != '_')
            .map(|(i, c)| i + c.len_utf8())
            .unwrap_or(0);

        let current_word = &text[byte_start..byte_a];
        if current_word.len() >= 3 {
            self.suggestions = all
                .iter()
                .filter(|s| s.starts_with(current_word) && s.as_str() != current_word)
                .cloned()
                .collect();
            if !self.suggestions.is_empty() {
                self.open = true;
                self.idx = 0;
                self.start_char = text[..byte_start].chars().count();
            } else {
                self.open = false;
            }
        } else {
            self.open = false;
        }
    }

    /// Стрелки вверх/вниз, Enter/Tab (принять), Esc (закрыть).
    pub fn handle_keys(
        &mut self,
        ctx: &egui::Context,
        id: egui::Id,
        text: &mut String,
        dirty: &mut bool,
        last_edit: &mut Instant,
    ) {
        if !self.open || self.suggestions.is_empty() {
            return;
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowDown)) {
            self.idx = (self.idx + 1) % self.suggestions.len();
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowUp)) {
            if self.idx == 0 {
                self.idx = self.suggestions.len() - 1;
            } else {
                self.idx -= 1;
            }
        }
        let accept = ctx.input_mut(|i| {
            i.consume_key(Modifiers::NONE, Key::Enter) || i.consume_key(Modifiers::NONE, Key::Tab)
        });
        if accept {
            if let Some(sug) = self.suggestions.get(self.idx) {
                if let Some((a, _b)) = cursor_range(ctx, id) {
                    replace_range(ctx, id, text, self.start_char, a, sug);
                    *dirty = true;
                    *last_edit = Instant::now();
                }
            }
            self.open = false;
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            self.open = false;
        }
    }

    /// Всплывающее окно со списком подсказок.
    pub fn popup(
        &mut self,
        ctx: &egui::Context,
        id: egui::Id,
        text: &mut String,
        dirty: &mut bool,
        last_edit: &mut Instant,
    ) {
        if !self.open || self.suggestions.is_empty() {
            return;
        }
        let Some((a, _)) = cursor_range(ctx, id) else { return };
        let mut selected_sug = None;
        egui::Area::new("autocomplete_popup".into())
            .fixed_pos(
                ctx.memory(|m| m.data.get_temp::<egui::Pos2>(id.with("cursor_pos")).unwrap_or(egui::Pos2::ZERO)),
            )
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                egui::Frame::popup(ui.style()).show(ui, |ui| {
                    ui.set_max_width(200.0);
                    ui.set_max_height(150.0);
                    egui::ScrollArea::vertical().max_height(150.0).show(ui, |ui| {
                        for (i, sug) in self.suggestions.iter().enumerate() {
                            if ui.selectable_label(i == self.idx, sug).clicked() {
                                selected_sug = Some(sug.clone());
                            }
                        }
                    });
                });
            });

        if let Some(sug) = selected_sug {
            replace_range(ctx, id, text, self.start_char, a, &sug);
            *dirty = true;
            *last_edit = Instant::now();
            self.open = false;
        }
    }
}
