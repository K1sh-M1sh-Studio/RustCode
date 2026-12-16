/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

//! Вид редактора: текстовая область, номера строк, превью Markdown, меню ПКМ.

use super::*;
use crate::editor::{context_menu, keys, paint, EditAction};

// Общие параметры отрисовки текстовой области.
struct TextArea<'a> {
    id: egui::Id,
    eff: &'a Settings,
    fg: Color32,
    font: &'a FontId,
    cw: f32,
    rh: f32,
    gw: f32,
    rows: usize,
}

// Одна прокручиваемая текстовая область с номерами строк и направляющими отступов.
// Общая для обычного режима и левой колонки Markdown. Возвращает `true`, если текст изменился.
fn text_area(
    ui: &mut egui::Ui,
    scroll_id: &str,
    buf: &mut dyn egui::TextBuffer,
    layouter: &mut dyn FnMut(&egui::Ui, &str, f32) -> Arc<egui::Galley>,
    p: &TextArea,
    scroll_to: Option<usize>,
    pending_scroll: Option<egui::Vec2>,
    on_response: &mut dyn FnMut(&egui::Response),
) -> (bool, egui::Vec2) {
    let mut changed = false;
    let mut sa = if p.eff.word_wrap { egui::ScrollArea::vertical() } else { egui::ScrollArea::both() };
    if let Some(offset) = pending_scroll {
        sa = sa.scroll_offset(offset);
    }
    let scroll_out = sa.id_salt(scroll_id).auto_shrink([false, false]).show(ui, |ui| {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            let gutter = if p.eff.line_numbers {
                Some(ui.allocate_exact_size(vec2(p.gw, 1.0), Sense::hover()).0)
            } else {
                None
            };
            let width = if p.eff.word_wrap { ui.available_width() } else { f32::INFINITY };
            let out = egui::TextEdit::multiline(buf)
                .id(p.id)
                .frame(false)
                .lock_focus(true)
                .desired_width(width)
                .desired_rows(p.rows)
                .layouter(layouter)
                .show(ui);
            if out.response.changed() {
                changed = true;
            }

            // Запоминаем позицию курсора на экране: под ней рисуется панель автодополнения
            if let Some(r) = out.state.cursor.char_range() {
                let cur = out.galley.from_ccursor(r.primary);
                let rect = out.galley.pos_from_cursor(&cur).translate(out.galley_pos.to_vec2());
                let pos = egui::pos2(rect.min.x, rect.max.y + 2.0);
                ui.ctx().data_mut(|d| d.insert_temp(p.id.with("cursor_pos"), pos));
            }

            // Контекстное меню (ПКМ)
            on_response(&out.response);

            if p.eff.indent_guides {
                paint::indent_guides(ui, &out.galley, out.galley_pos, p.fg, p.eff.tab_size, p.cw);
            }

            // Прокрутка
            if let Some(target_char) = scroll_to {
                let cur = out.galley.from_ccursor(CCursor::new(target_char));
                let cursor_rect = out.galley.pos_from_cursor(&cur);
                let target_rect = cursor_rect
                    .translate(out.galley_pos.to_vec2())
                    .expand2(vec2(20.0, 80.0));
                ui.scroll_to_rect(target_rect, Some(Align::Center));
            }

            if let Some(gr) = gutter {
                paint::line_numbers(ui, &out.galley, out.galley_pos, gr, p.fg, p.font, p.rh);
            }
        });
    });
    (changed, scroll_out.state.offset)
}

impl App {
    pub(crate) fn editor_ui(&mut self, ui: &mut egui::Ui) {
        let eff = self.eff.clone();
        let theme: &Theme = self.themes.themes.get(&eff.theme)
            .or_else(|| self.themes.themes.get("base16-ocean.dark"))
            .unwrap_or_else(|| self.themes.themes.values().next().unwrap());
        let fg = theme.settings.foreground.map(|c| Color32::from_rgb(c.r, c.g, c.b)).unwrap_or(Color32::LIGHT_GRAY);
        let ss = &self.ss;
        let tab = &mut self.tabs[self.active];

        let font = FontId::monospace(eff.font_size);
        let (cw, rh) = ui.fonts(|f| (f.glyph_width(&font, 'M'), f.row_height(&font)));

        let Tab { uid, text, dirty, readonly, last_edit, hl, gkey, galley, ext, path, pending_cursor, pending_scroll, .. } = tab;
        let id = egui::Id::new(("editor", *uid));
        let ctx = ui.ctx().clone();
        let restore_scroll = pending_scroll.take();
        let mut current_scroll = egui::Vec2::ZERO;


        // Отложенные Undo/Redo из контекстного меню: событие должно попасть в кадр до TextEdit
        if let Some(redo) = self.pending_undo.take() {
            context_menu::send_undo(&ctx, id, redo);
        }

        // Восстанавливаем курсор
        if let Some(pos) = pending_cursor.take() {
            if let Some(mut st) = egui::TextEdit::load_state(&ctx, id) {
                st.cursor.set_char_range(Some(CCursorRange::one(CCursor::new(pos))));
                st.store(&ctx, id);
            } else {
                let mut st = egui::TextEdit::load_state(&ctx, id).unwrap_or_default();
                st.cursor.set_char_range(Some(CCursorRange::one(CCursor::new(pos))));
                st.store(&ctx, id);
            }
        }

        if let Some((a, _)) = cursor_range(&ctx, id) {
            if let Some(p) = path {
                self.session.cursors.insert(p.to_string_lossy().to_string(), a);
            }
        }

        // Автодополнение (стрелки, Enter/Tab, Esc)
        self.autocomplete.handle_keys(&ctx, id, text, dirty, last_edit);

        // Автозакрытие скобок
        if !*readonly && ctx.memory(|m| m.has_focus(id)) {
            keys::auto_close_brackets(&ctx, id, text, dirty);
        }

        // Tab, Shift+Tab и Enter
        if !*readonly && ctx.memory(|m| m.has_focus(id)) && !self.autocomplete.open {
            keys::indent_keys(&ctx, id, text, dirty, last_edit, &eff);
        }

        let mut layouter = |ui: &egui::Ui, t: &str, wrap: f32| -> Arc<egui::Galley> {
            let wrap = if eff.word_wrap { wrap } else { f32::INFINITY };
            let mut h = DefaultHasher::new();
            t.hash(&mut h);
            wrap.to_bits().hash(&mut h);
            eff.font_size.to_bits().hash(&mut h);
            eff.theme.hash(&mut h);
            ext.hash(&mut h);
            ui.ctx().pixels_per_point().to_bits().hash(&mut h);
            let k = h.finish();
            if *gkey == k {
                if let Some(g) = galley.as_ref() { return g.clone(); }
            }
            let mut job = if t.len() > platform::MAX_HIGHLIGHT_BYTES {
                let mut j = LayoutJob::default();
                j.append(t, 0.0, TextFormat { font_id: font.clone(), color: fg, ..Default::default() });
                j
            } else {
                hl.layout(ss, theme, &eff.theme, ext.as_str(), t, &font)
            };
            job.wrap.max_width = wrap;
            let g = ui.fonts(|f| f.layout_job(job));
            *gkey = k;
            *galley = Some(g.clone());
            g
        };

        let lines = text.bytes().filter(|b| *b == b'\n').count() + 1;
        let gw = lines.to_string().len().max(2) as f32 * cw + 14.0;
        let view_h = ui.available_height();
        let rows = ((view_h / rh).ceil() as usize).max(4);
        let mut changed = false;
        let ro_flag = *readonly;

        let params = TextArea { id, eff: &eff, fg, font: &font, cw, rh, gw, rows };

        // Контекстное меню: что выбрал пользователь (применяется после отрисовки)
        let mut menu_action: Option<EditAction> = None;
        let menu_ctx = ctx.clone();
        let mut on_response = |resp: &egui::Response| {
            if resp.secondary_clicked() {
                context_menu::remember_selection(&menu_ctx, id);
            }
            let has_sel = context_menu::selection(&menu_ctx, id).map_or(false, |(a, b)| a != b);
            if let Some(a) = context_menu::show(resp, &self.loc, ro_flag, has_sel) {
                menu_action = Some(a);
            }
        };

        let scroll_to = self.scroll_to_char.take();
        if *ext == "md" {
            ui.columns(2, |cols| {
                // ЛЕВАЯ КОЛОНКА: Редактор
                {
                    let mut ro: &str = text.as_str();
                    let buf: &mut dyn egui::TextBuffer = if ro_flag { &mut ro } else { text };
                    let scroll_salt = format!("md_editor_scroll_{}", *uid);
                    let (c, off) = text_area(&mut cols[0], &scroll_salt, buf, &mut layouter, &params, scroll_to, restore_scroll, &mut on_response);
                    if c { changed = true; }
                    current_scroll = off;
                }

                // ПРАВАЯ КОЛОНКА: Превью
                egui::ScrollArea::vertical()
                    .id_salt(format!("md_preview_scroll_{}", *uid))
                    .show(&mut cols[1], |ui| {
                        let text_view = text.as_str();
                        egui_commonmark::CommonMarkViewer::new()
                            .show(ui, &mut self.md_cache, text_view);
                    });
            });
        } else {
            // --- ОБЫЧНЫЙ РЕЖИМ ---
            let mut ro: &str = text.as_str();
            let buf: &mut dyn egui::TextBuffer = if ro_flag { &mut ro } else { text };
            // Для обычного режима:
            let scroll_salt = format!("normal_editor_scroll_{}", *uid);
            let (c, off) = text_area(ui, &scroll_salt, buf, &mut layouter, &params, scroll_to, restore_scroll, &mut on_response);
            if c { changed = true; }
            current_scroll = off;
        }

        if let Some(p) = path {
            self.session.scrolls.insert(
                p.to_string_lossy().to_string(),
                [current_scroll.x, current_scroll.y],
            );
        }

        // Действие из контекстного меню
        if let Some(action) = menu_action {
            match action {
                EditAction::Undo => {
                    self.pending_undo = Some(false);
                    ctx.request_repaint();
                }
                EditAction::Redo => {
                    self.pending_undo = Some(true);
                    ctx.request_repaint();
                }
                EditAction::Find => {
                    self.show_find = true;
                    self.focus_find = true;
                    if let Some((a, b)) = context_menu::selection(&ctx, id) {
                        if a != b {
                            let slice = &text[byte_idx(text, a)..byte_idx(text, b)];
                            if !slice.contains('\n') {
                                self.find_text = slice.to_string();
                            }
                        }
                    }
                }
                EditAction::GoToLine => {
                    self.show_goto = true;
                    self.focus_goto = true;
                }
                other => {
                    if context_menu::apply(other, &ctx, id, text, *readonly) {
                        *dirty = true;
                        *last_edit = Instant::now();
                        self.autocomplete.open = false;
                    }
                }
            }
        }

        if changed {
            *dirty = true;
            *last_edit = Instant::now();

            if let Some((a, _)) = cursor_range(&ctx, id) {
                self.autocomplete.refresh(&self.all_suggestions, text.as_str(), a);
            }
        }

        // Всплывающее окно автодополнения
        self.autocomplete.popup(&ctx, id, text, dirty, last_edit);
    }
}
