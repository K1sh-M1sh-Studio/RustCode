/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

//! Обработка клавиш в редакторе: автозакрытие скобок, Tab / Shift+Tab, Enter с отступом.

use crate::settings::Settings;
use crate::util::{byte_idx, cursor_range, replace_range};
use eframe::egui::text::{CCursor, CCursorRange};
use eframe::egui::{self, Key, Modifiers};
use std::time::Instant;

/// Автозакрытие скобок и кавычек. Вызывать только если редактор в фокусе и не readonly.
pub fn auto_close_brackets(ctx: &egui::Context, id: egui::Id, text: &mut String, dirty: &mut bool) {
    if let Some((a, b)) = cursor_range(ctx, id) {
        let mut consume_event = false;
        let mut insert_text = None;
        let mut move_right = false;

        ctx.input(|i| {
            for ev in &i.events {
                if let egui::Event::Text(t) = ev {
                    let next_c = text.chars().nth(a);

                    // Сначала проверяем перешагивание (только если нет выделения текста a == b)
                    let is_closing_match = a == b && match (t.as_str(), next_c) {
                        (")", Some(')'))
                        | ("}", Some('}'))
                        | ("]", Some(']'))
                        | (">", Some('>'))
                        | ("\"", Some('"'))
                        | ("'", Some('\'')) => true,
                        _ => false,
                    };

                    if is_closing_match {
                        move_right = true;
                        consume_event = true;
                    } else {
                        // Автозакрытие скобок и кавычек
                        let open = match t.as_str() {
                            "(" => Some(")"),
                            "{" => Some("}"),
                            "[" => Some("]"),
                            "<" => Some(">"),
                            "\"" => Some("\""),
                            "'" => Some("'"),
                            _ => None,
                        };

                        if let Some(close) = open {
                            insert_text = Some(format!("{}{}", t, close));
                            consume_event = true;
                        }
                    }
                }
            }
        });

        if consume_event {
            ctx.input_mut(|i| i.events.retain(|e| !matches!(e, egui::Event::Text(_))));
            if let Some(ins) = insert_text {
                replace_range(ctx, id, text, a, b, &ins);
                let mut st = egui::TextEdit::load_state(ctx, id).unwrap_or_default();
                st.cursor.set_char_range(Some(CCursorRange::one(CCursor::new(a + 1))));
                st.store(ctx, id);
                *dirty = true;
            } else if move_right {
                let mut st = egui::TextEdit::load_state(ctx, id).unwrap_or_default();
                st.cursor.set_char_range(Some(CCursorRange::one(CCursor::new(a + 1))));
                st.store(ctx, id);
            }
        }
    }
}

/// Tab / Shift+Tab (отступы) и Enter (перенос с сохранением отступа).
/// Вызывать только если редактор в фокусе, не readonly и автодополнение закрыто.
pub fn indent_keys(
    ctx: &egui::Context,
    id: egui::Id,
    text: &mut String,
    dirty: &mut bool,
    last_edit: &mut Instant,
    eff: &Settings,
) {
    if ctx.input_mut(|i| i.consume_key(Modifiers::SHIFT, Key::Tab)) {
        if let Some((a, b)) = cursor_range(ctx, id) {
            let indent_str = if eff.insert_spaces { " ".repeat(eff.tab_size.max(1)) } else { "\t".to_string() };
            let indent_chars = indent_str.chars().count();

            let ba = byte_idx(text, a);
            let line_start_byte = text[..ba].rfind('\n').map(|i| i + 1).unwrap_or(0);
            let bb = byte_idx(text, b);

            let block = &text[line_start_byte..bb];
            let mut new_block = String::with_capacity(block.len());
            let mut removed_first = 0;
            let mut total_removed = 0;

            for (idx, line) in block.split_inclusive('\n').enumerate() {
                if let Some(stripped) = line.strip_prefix(&indent_str) {
                    new_block.push_str(stripped);
                    if idx == 0 { removed_first = indent_chars; }
                    total_removed += indent_chars;
                } else if line.starts_with('\t') || line.starts_with(' ') {
                    let space_count = line.chars().take(indent_chars).take_while(|c| *c == ' ' || *c == '\t').count();
                    let skip_bytes = byte_idx(line, space_count);
                    new_block.push_str(&line[skip_bytes..]);
                    if idx == 0 { removed_first = space_count; }
                    total_removed += space_count;
                } else {
                    new_block.push_str(line);
                }
            }

            if total_removed > 0 {
                text.replace_range(line_start_byte..bb, &new_block);
                if let Some(mut st) = egui::TextEdit::load_state(ctx, id) {
                    let new_a = a.saturating_sub(removed_first);
                    let new_b = b.saturating_sub(total_removed);
                    if a == b {
                        st.cursor.set_char_range(Some(CCursorRange::one(CCursor::new(new_a))));
                    } else {
                        st.cursor.set_char_range(Some(CCursorRange::two(CCursor::new(new_a), CCursor::new(new_b))));
                    }
                    st.store(ctx, id);
                }
                *dirty = true;
                *last_edit = Instant::now();
            }
        }
    }
    else if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Tab)) {
        if let Some((a, b)) = cursor_range(ctx, id) {
            let indent_str = if eff.insert_spaces { " ".repeat(eff.tab_size.max(1)) } else { "\t".to_string() };
            let indent_chars = indent_str.chars().count();

            if a != b {
                let ba = byte_idx(text, a);
                let line_start_byte = text[..ba].rfind('\n').map(|i| i + 1).unwrap_or(0);
                let bb = byte_idx(text, b);

                let block = &text[line_start_byte..bb];
                let mut new_block = String::with_capacity(block.len() + 32);
                let mut lines_count = 0;

                for line in block.split_inclusive('\n') {
                    new_block.push_str(&indent_str);
                    new_block.push_str(line);
                    lines_count += 1;
                }

                text.replace_range(line_start_byte..bb, &new_block);

                if let Some(mut st) = egui::TextEdit::load_state(ctx, id) {
                    let new_a = a + indent_chars;
                    let new_b = b + indent_chars * lines_count;
                    st.cursor.set_char_range(Some(CCursorRange::two(
                        CCursor::new(new_a),
                        CCursor::new(new_b),
                    )));
                    st.store(ctx, id);
                }
                *dirty = true;
                *last_edit = Instant::now();
            } else if eff.insert_spaces {
                replace_range(ctx, id, text, a, b, &indent_str);
                *dirty = true;
                *last_edit = Instant::now();
            }
        }
    }
    else if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
        if let Some((a, b)) = cursor_range(ctx, id) {
            let before = &text[..byte_idx(text, a)];
            let line = before.rsplit('\n').next().unwrap_or("");
            let indent: String = line.chars().take_while(|c| *c == ' ' || *c == '\t').collect();
            let opens = line.trim_end().ends_with(|c: char| matches!(c, '{' | '(' | '[' | ':'));
            let extra = if opens { if eff.insert_spaces { " ".repeat(eff.tab_size.max(1)) } else { "\t".to_string() } } else { String::new() };
            let ins = format!("\n{indent}{extra}");
            replace_range(ctx, id, text, a, b, &ins);
            *dirty = true;
            *last_edit = Instant::now();
        }
    }
}
