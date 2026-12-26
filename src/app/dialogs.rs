/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

use super::*;
use crate::version;

impl App {
    pub(crate) fn ui_dialogs(&mut self, ctx: &egui::Context) {
        self.dialog_trust(ctx);
        self.dialog_settings(ctx);
        self.dialog_about(ctx);
        self.dialog_exit(ctx);
        self.open_external_links();
        self.dialog_plugins(ctx);
        self.dialog_find(ctx);
        self.dialog_goto(ctx);
        self.dialog_close_tab(ctx);
        self.dialog_discard(ctx);
        self.dialog_new_entry(ctx);
        self.dialog_push_failed(ctx);
        self.dialog_launch(ctx);

        if let Some((path, mut name)) = self.rename_entry.take() {
            let mut keep = true;
            let mut do_rename = false;
            egui::Window::new(&self.loc.rename_label)
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
                .show(ctx, |ui| {
                    ui.colored_label(
                        Color32::from_rgb(255, 200, 90),
                        &self.loc.rename_text,
                    );
                    ui.add_space(6.0);
                    let r = ui.text_edit_singleline(&mut name);
                    r.request_focus();
                    if r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                        do_rename = true;
                        keep = false;
                    }
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if ui.button(&self.loc.rename_label).clicked() {
                            do_rename = true;
                            keep = false;
                        }
                        if ui.button(&self.loc.cancel_btn).clicked() {
                            keep = false;
                        }
                    });
                });
            if do_rename {
                self.rename_entry(path, &name);
            } else if keep {
                self.rename_entry = Some((path, name));
            }
        }

        if let Some(path) = self.confirm_delete.take() {
            let mut keep = true;
            let mut do_delete = false;
            egui::Window::new(&self.loc.confirm_delete)
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
                .show(ctx, |ui| {
                    ui.label(format!("{} {}", &self.loc.delete_file_text, name_of(&path)));
                    ui.colored_label(
                        Color32::from_rgb(255, 200, 90),
                        &self.loc.object_can_use,
                    );
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.button(RichText::new(&self.loc.ctx_delete).color(Color32::LIGHT_RED)).clicked() {
                            do_delete = true;
                            keep = false;
                        }
                        if ui.button(&self.loc.cancel_btn).clicked() {
                            keep = false;
                        }
                    });
                });
            if do_delete {
                self.delete_entry(path);
            } else if keep {
                self.confirm_delete = Some(path);
            }
        }

    }

    pub(crate) fn dialog_about(&mut self, ctx: &egui::Context) {
        if self.show_about {
            egui::Window::new(&self.loc.about)
                .max_width(ctx.screen_rect().width() - 16.0)
                .open(&mut self.show_about)
                .show(ctx, |ui| {
                    ui.vertical_centered(|ui| {
                        ui.add(
                            egui::Image::new(egui::include_image!("../../images/icon/icon_black.png"))
                                .fit_to_exact_size(egui::vec2(96.0, 96.0))
                                .tint(ui.visuals().text_color()),
                        );
                    });
                    ui.add_space(20.0);
                    ui.label(RichText::new(format!("RustCode v.{}", version::get_version())).strong());

                    let build_info = format!(
                        "{}, {} - {}",
                        env!("GIT_COMMIT"),
                        env!("GIT_AUTHOR_NAME"),
                        env!("GIT_AUTHOR_EMAIL")
                    );
                    ui.label(RichText::new(build_info).small().weak());

                    ui.label(&self.loc.about_text_1);
                    ui.label(&self.loc.about_text_2);
                    ui.label(&self.loc.about_text_3);
                    ui.label(&self.loc.about_text_4);
                });
        }
    }

    pub(crate) fn dialog_exit(&mut self, ctx: &egui::Context) {
        if self.confirm_exit {
            let (mut save_all, mut discard_all, mut cancel) = (false, false, false);
            egui::Window::new(&self.loc.unsaved).max_width(ctx.screen_rect().width() - 16.0)
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.label(&self.loc.unsaved_text);
                    ui.horizontal(|ui| {
                        save_all = ui.button(&self.loc.save_unsaved_btn).clicked();
                        discard_all = ui.button(&self.loc.unsave_unsaved_btn).clicked();
                        cancel = ui.button(&self.loc.cancel_btn).clicked();
                    });
                });

            if save_all {
                for i in 0..self.tabs.len() {
                    if self.tabs[i].dirty && !self.tabs[i].readonly {
                        self.save_tab(i);
                    }
                }
                if !self.tabs.iter().any(|t| t.dirty && !t.readonly) {
                    self.confirm_exit = false;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            } else if discard_all {
                for t in &mut self.tabs {
                    t.dirty = false;
                }
                self.confirm_exit = false;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            } else if cancel {
                self.confirm_exit = false;
            }
        }
    }

    pub(crate) fn ui_task_window(&mut self, ctx: &egui::Context) {
        if !self.show_task_window {
            return;
        }
        let mut open = self.show_task_window;
        egui::Window::new(&self.loc.task_comp)
            .id(egui::Id::new("project_task_window"))
            .open(&mut open)
            .resizable(true)
            .default_size(vec2(520.0, 320.0))
            .min_width(300.0)
            .min_height(180.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if self.running {
                        ui.add(egui::Spinner::new().size(16.0));
                        ui.strong(&self.active_task_title);
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let stop = egui::Button::new(
                                RichText::new(format!("■ {}", self.loc.stop_run))
                                    .color(Color32::from_rgb(0xE0, 0x4B, 0x4B)),
                            );
                            if ui.add(stop).clicked() {
                                self.stop_command();
                            }
                        });
                    } else {
                        ui.strong(if self.active_task_title.is_empty() {
                            &self.loc.ex_log
                        } else {
                            &self.active_task_title
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.small_button(&self.loc.clearning_btn).clicked() {
                                self.output_log.clear();
                            }
                        });
                    }
                });
                ui.separator();
                egui::ScrollArea::vertical()
                    .id_salt("task_window_scroll")
                    .auto_shrink([false, false])
                    .stick_to_bottom(true)
                    .show(ui, |ui| {
                        ui.add(
                            egui::Label::new(RichText::new(&self.output_log).monospace().small())
                                .selectable(true),
                        );
                    });
            });
        self.show_task_window = open;
    }

    pub(crate) fn open_external_links(&mut self) {
        if self.show_github {
            self.show_github = false;

            let url = "https://github.com/K1sh-M1sh-Studio/RustCode";
            if !platform::open_url(url) {
                eprintln!("The GitHub website could not be opened.");
            }
        }

        if self.show_issues {
            self.show_issues = false;
            let url = "https://github.com/K1sh-M1sh-Studio/RustCode/issues/new";
            if !platform::open_url(url) {
                eprintln!("The page failed to load!");
            }
        }

        if self.show_known_bugs {
            self.show_known_bugs = false;
            let url = "https://github.com/K1sh-M1sh-Studio/RustCode/issues";
            if !platform::open_url(url) {
                eprint!("The page failed to load!");
            }
        }
    }

    pub(crate) fn dialog_plugins(&mut self, ctx: &egui::Context) {
        if self.show_plugins {
            egui::Window::new(&self.loc.store_text).max_width(ctx.screen_rect().width() - 16.0).open(&mut self.show_plugins).show(ctx, |ui| {
                ui.label(RichText::new(&self.loc.appear_leter).strong());
            });
        }
    }

    pub(crate) fn dialog_find(&mut self, ctx: &egui::Context) {
        if self.show_find {
            egui::Window::new(&self.loc.search_replace).max_width(ctx.screen_rect().width() - 16.0).open(&mut self.show_find).show(ctx, |ui| {
                let mut trigger_find = false;

                ui.horizontal(|ui| {
                    ui.label(&self.loc.search);
                    let r = ui.text_edit_singleline(&mut self.find_text);
                    if self.focus_find {
                        r.request_focus();
                        self.focus_find = false;
                    }
                    if r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                        trigger_find = true;
                        r.request_focus();
                    }
                });

                ui.horizontal(|ui| {
                    ui.label(&self.loc.replace);
                    ui.text_edit_singleline(&mut self.replace_text);
                });

                ui.horizontal(|ui| {
                    if ui.button(&self.loc.find_below).clicked() {
                        trigger_find = true;
                    }

                    if trigger_find && !self.find_text.is_empty() {
                        if let Some(tab) = self.tabs.get(self.active) {
                            let id = egui::Id::new(("editor", tab.uid));
                            let start_char = cursor_range(ctx, id).map(|(_, end)| end).unwrap_or(0);
                            let start_byte = byte_idx(&tab.text, start_char);

                            let found_byte = tab.text[start_byte..]
                                .find(&self.find_text)
                                .map(|pos| start_byte + pos)
                                .or_else(|| tab.text.find(&self.find_text));

                            if let Some(byte_pos) = found_byte {
                                let sel_start = tab.text[..byte_pos].chars().count();
                                let sel_end = sel_start + self.find_text.chars().count();

                                let mut st = egui::TextEdit::load_state(ctx, id).unwrap_or_default();
                                st.cursor.set_char_range(Some(CCursorRange::two(
                                    CCursor::new(sel_end),
                                    CCursor::new(sel_start),
                                )));
                                st.store(ctx, id);

                                ctx.memory_mut(|m| m.request_focus(id));

                                self.scroll_to_char = Some(sel_start);
                                ctx.request_repaint();
                                self.status = self.loc.found.clone();
                            } else {
                                self.status = self.loc.nothing_found.clone();
                            }
                        }
                    }

                    if ui.button(&self.loc.replace_btn).clicked() && !self.find_text.is_empty() {
                        if let Some(tab) = self.tabs.get_mut(self.active) {
                            let id = egui::Id::new(("editor", tab.uid));
                            if let Some((a, b)) = cursor_range(ctx, id) {
                                let ba = byte_idx(&tab.text, a);
                                let bb = byte_idx(&tab.text, b);
                                if &tab.text[ba..bb] == self.find_text {
                                    replace_range(ctx, id, &mut tab.text, a, b, &self.replace_text);
                                    tab.dirty = true;
                                    tab.last_edit = Instant::now();
                                }
                            }
                        }
                    }

                    if ui.button(&self.loc.replace_all).clicked() && !self.find_text.is_empty() {
                        if let Some(tab) = self.tabs.get_mut(self.active) {
                            let count = tab.text.matches(&self.find_text).count();
                            if count > 0 {
                                tab.text = tab.text.replace(&self.find_text, &self.replace_text);
                                tab.dirty = true;
                                tab.last_edit = Instant::now();
                                self.status = format!("{} {count}", &self.loc.replaced);
                            }
                        }
                    }
                });
            });
        }
    }

    pub(crate) fn dialog_goto(&mut self, ctx: &egui::Context) {
        if self.show_goto {
            let mut open = self.show_goto;
            let mut should_goto = false;
            egui::Window::new(&self.loc.go_to_line).max_width(ctx.screen_rect().width() - 16.0).open(&mut open).show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(&self.loc.line);
                    let r = ui.add(egui::DragValue::new(&mut self.goto_line).range(1..=usize::MAX));
                    if self.focus_goto {
                        r.request_focus();
                        self.focus_goto = false;
                    }
                    if r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                        should_goto = true;
                    }
                });
                if ui.button(&self.loc.go_btn).clicked() {
                    should_goto = true;
                }
            });
            if should_goto {
                if let Some(tab) = self.tabs.get(self.active) {
                    let id = egui::Id::new(("editor", tab.uid));
                    let byte_pos = if self.goto_line <= 1 {
                        0
                    } else {
                        tab.text
                            .match_indices('\n')
                            .nth(self.goto_line - 2)
                            .map(|(i, _)| i + 1)
                            .unwrap_or(tab.text.len())
                    };
                    let char_idx = tab.text[..byte_pos].chars().count();
                    if let Some(mut st) = egui::TextEdit::load_state(ctx, id) {
                        st.cursor.set_char_range(Some(CCursorRange::one(CCursor::new(char_idx))));
                        st.store(ctx, id);
                        ctx.memory_mut(|m| m.request_focus(id));
                        self.scroll_to_char = Some(char_idx);
                        ctx.request_repaint();
                    }
                }
                self.show_goto = false;
            } else if !open {
                self.show_goto = false;
            }
        }
    }

    pub(crate) fn dialog_close_tab(&mut self, ctx: &egui::Context) {
        if let Some(i) = self.confirm_close {
            let (mut save, mut discard, mut cancel) = (false, false, false);
            let title = self.tabs.get(i).map(|t| t.title.clone()).unwrap_or_default();
            egui::Window::new(&self.loc.unsaved).max_width(ctx.screen_rect().width() - 16.0).collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
                ui.label(format!("{} «{title}»?", &self.loc.unsaved_confirm));
                ui.horizontal(|ui| {
                    save = ui.button(&self.loc.save).clicked();
                    discard = ui.button(&self.loc.unsave_confirm).clicked();
                    cancel = ui.button(&self.loc.cancel_btn).clicked();
                });
            });
            if save { self.save_tab(i); if !self.tabs.get(i).map(|t| t.dirty).unwrap_or(false) { self.close_tab(i); } self.confirm_close = None; }
            else if discard { self.close_tab(i); self.confirm_close = None; }
            else if cancel { self.confirm_close = None; }
        }
    }

    pub(crate) fn dialog_discard(&mut self, ctx: &egui::Context) {
        if let Some((f, top)) = self.confirm_discard.clone() {
            let (mut yes, mut no) = (false, false);
            egui::Window::new(&self.loc.cancel_changes).max_width(ctx.screen_rect().width() - 16.0).collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
                ui.label(format!("{} «{}»", &self.loc.unsaved_scripts_name, f.path));
                ui.horizontal(|ui| { yes = ui.button(&self.loc.btn_yes).clicked(); no = ui.button(&self.loc.cancel).clicked(); });
            });
            if yes {
                let args: Vec<String> = if f.untracked() { vec!["clean".into(), "-f".into(), "--".into(), f.path.clone()] }
                else { vec!["restore".into(), "--".into(), f.path.clone()] };
                self.confirm_discard = None;
                self.run_git_act(ctx, GitAct::Op { label: "discard".into(), args, top });
            } else if no { self.confirm_discard = None; }
        }
    }

    pub(crate) fn dialog_new_entry(&mut self, ctx: &egui::Context) {
        let (mut create, mut cancel) = (false, false);
        if let Some((dir, is_dir, name)) = self.new_entry.as_mut() {
            let title = if *is_dir { &self.loc.new_folder } else { &self.loc.new_file };
            egui::Window::new(title).max_width(ctx.screen_rect().width() - 16.0).collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
                ui.label(dir.display().to_string());
                let r = ui.text_edit_singleline(name);
                r.request_focus();
                if r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) { create = true; }
                ui.horizontal(|ui| {
                    if ui.button(&self.loc.create).clicked() { create = true; }
                    if ui.button(&self.loc.cancel_btn).clicked() { cancel = true; }
                });
            });
        }
        if create { if let Some((dir, is_dir, name)) = self.new_entry.take() { self.create_entry(dir, is_dir, &name); } }
        else if cancel { self.new_entry = None; }
    }

    pub(crate) fn dialog_push_failed(&mut self, ctx: &egui::Context) {
        let Some(p) = self.push_failed.clone() else { return };
        let (mut go, mut cancel) = (false, false);
        egui::Window::new(&self.loc.push_failed_title).max_width(ctx.screen_rect().width() - 16.0)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.set_max_width(520.0);
                ui.label(&self.loc.push_failed_text);
                egui::ScrollArea::vertical().max_height(140.0).id_salt("push_err").show(ui, |ui| {
                    ui.add(egui::Label::new(RichText::new(&p.error).monospace().small()).selectable(true));
                });
                ui.colored_label(Color32::from_rgb(226, 192, 141), self.loc.push_force_hint.as_str());
                ui.horizontal(|ui| {
                    go = ui.button(&self.loc.push_continue_anyway).clicked();
                    cancel = ui.button(&self.loc.cancel_btn).clicked();
                });
            });
        if go {
            self.push_failed = None;
            self.run_git_act(ctx, GitAct::Push {
                top: p.top,
                branch: p.branch,
                set_upstream: p.set_upstream,
                force: true,
            });
        } else if cancel {
            self.push_failed = None;
        }
    }

    pub(crate) fn dialog_trust(&mut self, ctx: &egui::Context) {
        if !self.trust_prompt { return; }
        let Some(root) = self.root.clone() else { self.trust_prompt = false; return; };
        let (mut yes, mut no) = (false, false);
        egui::Window::new(&self.loc.trust_folder_text).max_width(ctx.screen_rect().width() - 16.0).collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
            ui.set_max_width(460.0);
            ui.label(RichText::new(root.display().to_string()).monospace());
            ui.label(&self.loc.editing);
            ui.checkbox(&mut self.trust_parent, &self.loc.checkbox_subfolders);
            ui.horizontal(|ui| {
                yes = ui.button(&self.loc.to_trust).clicked();
                no = ui.button(&self.loc.limited_mod_btn).clicked();
            });
        });
        if yes {
            let target = if self.trust_parent { root.parent().unwrap_or(&root).to_path_buf() } else { root };
            self.trust.add(&target);
            self.trusted = true;
            self.trust_prompt = false;
            self.load_project();
            self.recompute();
            self.git_dirty = true;
            for tab in &mut self.tabs { tab.readonly = false; }
        } else if no { self.trust_prompt = false; }
    }
}
