/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

use super::*;

impl App {
    pub(crate) fn dialog_settings(&mut self, ctx: &egui::Context) {
        if !self.show_settings { return; }
        let loc = self.loc.clone();
        let mut open = true;
        let mut changed = false;
        let mut pchanged = false;
        let theme_names: Vec<String> = self.themes.themes.keys().cloned().collect();
        let has_project = self.root.is_some();

        egui::Window::new(&self.loc.settings_window).max_width(ctx.screen_rect().width() - 16.0).open(&mut open).default_width(460.0).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.settings_tab, 0, &self.loc.user);
                ui.add_enabled_ui(has_project, |ui| { ui.selectable_value(&mut self.settings_tab, 1, &self.loc.project); });
            });
            ui.separator();
            if self.settings_tab == 1 && has_project {
                let p = &mut self.project;
                pchanged |= opt_row(ui, &loc.settings_tab_size, &mut p.tab_size, 4usize, |ui, v| ui.add(egui::Slider::new(v, 1..=8)).changed());
                pchanged |= opt_row(ui, &loc.settings_insert_spaces, &mut p.insert_spaces, true, |ui, v| ui.checkbox(v, "").changed());
                pchanged |= opt_row(ui, &loc.settings_word_wrap, &mut p.word_wrap, false, |ui, v| ui.checkbox(v, "").changed());
                pchanged |= opt_row(ui, &loc.terminal_shell, &mut p.terminal_shell, String::new(), |ui, v| ui.text_edit_singleline(v).changed());

                ui.label(&loc.build_command);
                let mut build_cmd = p.build_command.clone().unwrap_or_default();
                if ui.text_edit_singleline(&mut build_cmd).changed() { p.build_command = Some(build_cmd); pchanged = true; }

                ui.label(&loc.run_command);
                let mut run_cmd = p.run_command.clone().unwrap_or_default();
                if ui.text_edit_singleline(&mut run_cmd).changed() { p.run_command = Some(run_cmd); pchanged = true; }

                if let Some(r) = &self.root {
                    ui.separator();
                    if self.trusted {
                        if ui.button(&loc.revoke_trust).clicked() {
                            self.trust.remove(r);
                            self.trusted = false;
                            for tab in &mut self.tabs { tab.readonly = true; }
                        }
                    } else {
                        if ui.button(&loc.trust_project).clicked() {
                            self.trust.add(r);
                            self.trusted = true;
                            for tab in &mut self.tabs { tab.readonly = false; }
                        }
                    }
                }
            } else {
                let s = &mut self.user;
                changed |= ui.add(egui::Slider::new(&mut s.font_size, 9.0..=32.0).text(&loc.settings_font_size)).changed();
                changed |= ui.add(egui::Slider::new(&mut s.tab_size, 1..=8).text(&loc.settings_tab_size)).changed();
                changed |= ui.checkbox(&mut s.insert_spaces, &loc.settings_insert_spaces).changed();
                changed |= ui.checkbox(&mut s.word_wrap, &loc.settings_word_wrap).changed();
                changed |= ui.checkbox(&mut s.line_numbers, &loc.settings_line_numbers).changed();
                changed |= ui.checkbox(&mut s.indent_guides, &loc.settings_indent_guides).changed();
                ui.push_id("settings_theme_combo", |ui| {
                    egui::ComboBox::from_label(&self.loc.settings_theme)
                        .selected_text(s.theme.clone())
                        .show_ui(ui, |ui| {
                            for n in &theme_names {
                                if ui.selectable_value(&mut s.theme, n.clone(), n).changed() {
                                    changed = true;
                                }
                            }
                        });
                });

                ui.push_id("settings_lang_combo", |ui| {
                    egui::ComboBox::from_label(&self.loc.settings_language)
                        .selected_text(s.language.label())
                        .show_ui(ui, |ui| {
                            if ui.selectable_value(&mut s.language, Language::Ru, Language::Ru.label()).changed() {
                                self.loc = Loc::load(Language::Ru);
                                changed = true;
                            }
                            if ui.selectable_value(&mut s.language, Language::En, Language::En.label()).changed() {
                                self.loc = Loc::load(Language::En);
                                changed = true;
                            }
                            if ui.selectable_value(&mut s.language, Language::Uk, Language::Uk.label()).changed() {
                                self.loc = Loc::load(Language::Uk);
                                changed = true;
                            }
                            for lang in [Language::Es, Language::Zh] {
                                if ui.selectable_value(&mut s.language, lang, lang.label()).changed() {
                                    self.loc = Loc::load(lang);
                                    changed = true;
                                }
                            }
                        });
                });

                if !s.launch_choices.is_empty() && ui.button(&loc.launch_reset).clicked() {
                    s.launch_choices.clear();
                    changed = true;
                }
            }
        });
        self.show_settings = open;
        if changed {
            // Adds or removes the Chinese font after a language switch
            static CJK: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
            let cjk = self.user.language == Language::Zh;
            if CJK.swap(cjk, std::sync::atomic::Ordering::Relaxed) != cjk {
                crate::fonts::install(ctx, cjk);
            }
        }
        if changed || pchanged {
            self.recompute();
            settings::save_json(&settings::user_settings_path(), &self.user);
            if pchanged {
                if let Some(r) = &self.root { settings::save_json(&settings::project_settings_path(r), &self.project); }
            }
        }
    }
}

pub(crate) fn opt_row<T: Clone>(ui: &mut egui::Ui, label: &str, opt: &mut Option<T>, default: T, mut edit: impl FnMut(&mut egui::Ui, &mut T) -> bool) -> bool {
    let mut ch = false;
    ui.horizontal(|ui| {
        let mut on = opt.is_some();
        if ui.checkbox(&mut on, label).changed() {
            *opt = if on { Some(default.clone()) } else { None };
            ch = true;
        }
        if let Some(v) = opt.as_mut() { if edit(ui, v) { ch = true; } }
    });
    ch
}
