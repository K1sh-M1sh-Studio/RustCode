/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

use super::*;

impl App {
    pub(crate) fn new_terminal(&mut self, ctx: &egui::Context) {
        let cwd = self.root.clone().unwrap_or_else(home_dir);
        let shell = default_shell(&self.eff.terminal_shell);
        self.term_counter += 1;
        let title = format!("{} {}", name_of(Path::new(&shell)), self.term_counter);
        match terminal::Terminal::spawn(ctx, &shell, &cwd, title) {
            Ok(t) => {
                self.terminals.push(t);
                self.term_active = self.terminals.len() - 1;
                self.term_error = None;
            }
            Err(e) => self.term_error = Some(format!("{} {e}", &self.loc.err_start_terminal)),
        }
    }

    pub(crate) fn ui_terminal(&mut self, ctx: &egui::Context) {
        let max_h = (ctx.screen_rect().height() * 0.6).max(120.0);
        let can_record = !self.compact && ctx.screen_rect().height() > 300.0;
        if self.show_output {
            let out = egui::TopBottomPanel::bottom("output_panel")
                .resizable(true)
                .default_height(if self.compact { 110.0 } else { self.layout.output_height.min(max_h) })
                .min_height(40.0)
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        if ui.selectable_label(!self.show_problems, RichText::new(&self.loc.output_text).small().strong()).clicked() {
                            self.show_problems = false;
                        }
                        let title = format!("{} ({})", self.loc.problems, self.problems.len());
                        if ui.selectable_label(self.show_problems, RichText::new(title).small().strong()).clicked() {
                            self.show_problems = true;
                        }
                        if ui.small_button(&self.loc.clearning_btn).clicked() {
                            self.output_log.clear();
                            self.problems.clear();
                        }
                        if ui.small_button(&self.loc.hide_btn).clicked() { self.show_output = false; }
                    });
                    if self.show_problems {
                        self.problems_ui(ui);
                    } else {
                        egui::ScrollArea::vertical().auto_shrink([false, false]).stick_to_bottom(true).show(ui, |ui| {
                            ui.add(egui::Label::new(RichText::new(&self.output_log).monospace().small()).selectable(true));
                        });
                    }
                });
            if can_record { self.layout.output_height = out.response.rect.height(); }
        }

        if !self.show_terminal {
            self.term_focused = false;
            return;
        }
        if self.trusted && self.terminals.is_empty() && self.term_error.is_none() {
            let (n, act) = self.restore_terms.take().unwrap_or((1, 0));
            for _ in 0..n.clamp(1, 8) {
                if self.term_error.is_some() { break; }
                self.new_terminal(ctx);
            }
            self.term_active = act.min(self.terminals.len().saturating_sub(1));
        }
        let out = egui::TopBottomPanel::bottom("terminal")
            .resizable(true)
            .default_height(if self.compact { 160.0 } else { self.layout.terminal_height.min(max_h) })
            .min_height(100.0)
            .show(ctx, |ui| {
                let mut close = None;
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&self.loc.terminal_text).small().strong());
                    for (i, t) in self.terminals.iter().enumerate() {
                        if ui.selectable_label(i == self.term_active, &t.title).clicked() { self.term_active = i; }
                        if ui.small_button("×").clicked() { close = Some(i); }
                    }
                    if self.trusted && ui.small_button("+").clicked() { self.want_new_term = true; }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.small_button(&self.loc.hide_btn).clicked() { self.show_terminal = false; }
                    });
                });
                if let Some(i) = close {
                    self.terminals.remove(i);
                    self.term_active = self.term_active.min(self.terminals.len().saturating_sub(1));
                    self.term_error = None;
                }
                if !self.trusted {
                    ui.label(&self.loc.err_trust_terminal);
                    if ui.button(&self.loc.trust_folder).clicked() { self.trust_prompt = true; }
                    self.term_focused = false;
                } else if let Some(e) = self.term_error.clone() {
                    ui.colored_label(Color32::LIGHT_RED, e);
                    self.term_focused = false;
                } else if let Some(t) = self.terminals.get_mut(self.term_active) {
                    let fs = self.eff.terminal_font_size;
                    self.term_focused = t.ui(ui, fs);
                } else {
                    self.term_focused = false;
                }
            });
        if can_record { self.layout.terminal_height = out.response.rect.height(); }
        if self.want_new_term {
            self.want_new_term = false;
            if self.trusted {
                self.term_error = None;
                self.new_terminal(ctx);
            }
        }
    }
}
