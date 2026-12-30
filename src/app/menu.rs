/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

use super::*;

impl App {
    pub(crate) fn ui_title_bar(&mut self, ctx: &egui::Context) {
        let pal = vs_style::palette(self.dark);
        let top: i8 = if platform::IS_ANDROID { 28 } else { 2 };
        let frame = egui::Frame::NONE
            .inner_margin(egui::Margin { left: 6, right: 6, top, bottom: 2 })
            .fill(pal.chrome);
        egui::TopBottomPanel::top("title_bar").frame(frame).show(ctx, |ui| {
            let title_bar_rect = ui.max_rect();
            let response = ui.interact(title_bar_rect, egui::Id::new("title_bar_drag"), Sense::click_and_drag());

            if response.drag_started() {
                ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
            }
            if response.double_clicked() {
                let is_max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!is_max));
            }

            let project_name = self.root.as_ref().map(|p| name_of(p)).unwrap_or_else(|| "RustCode".to_string());
            let title = if !self.trusted && self.root.is_some() {
                format!("{} - {}", project_name, &self.loc.limited_mode)
            } else {
                project_name
            };
            if !platform::IS_ANDROID {
                ui.painter().text(
                    title_bar_rect.center(),
                    Align2::CENTER_CENTER,
                    title,
                    FontId::proportional(13.0),
                    pal.text,
                );
            }

            ui.horizontal(|ui| {
                ui.add(
                    egui::Image::new(egui::include_image!(concat!(
                        env!("CARGO_MANIFEST_DIR"),
                        "/images/IconPNG/Icon16.png"
                    )))
                    .max_size(vec2(16.0, 16.0)),
                );

                self.menu_bar(ui);

                if !platform::IS_ANDROID {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let icon_size = egui::vec2(10.0, 10.0);

                        ui.add_space(6.0);
                        ui.spacing_mut().item_spacing.x = 6.0;

                        let close_btn = egui::ImageButton::new(
                            egui::Image::new(egui::include_image!("../../images/iconEditor/close.png"))
                                .fit_to_exact_size(icon_size)
                                .tint(ui.visuals().text_color()),
                        );
                        if ui.add(close_btn).clicked() {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }

                        let max_btn = egui::ImageButton::new(
                            egui::Image::new(egui::include_image!("../../images/iconEditor/maximize.png"))
                                .fit_to_exact_size(icon_size)
                                .tint(ui.visuals().text_color()),
                        );
                        if ui.add(max_btn).clicked() {
                            let is_max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!is_max));
                        }

                        let min_btn = egui::ImageButton::new(
                            egui::Image::new(egui::include_image!("../../images/iconEditor/minimize.png"))
                                .fit_to_exact_size(icon_size)
                                .tint(ui.visuals().text_color()),
                        );
                        if ui.add(min_btn).clicked() {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                        }
                        self.update_button(ui);
                    });
                }
            });
        });
    }

    fn menu_bar(&mut self, ui: &mut egui::Ui) {
        egui::menu::bar(ui, |ui| {
            if self.compact {
                let label = self.loc.menu.clone();
                ui.menu_button(label, |ui| self.menu_items(ui));
            } else {
                self.menu_items(ui);
            }
        });
    }

    fn menu_items(&mut self, ui: &mut egui::Ui) {
        let loc = self.loc.clone();
        ui.menu_button(&loc.file, |ui| {
            if ui.button(&self.loc.new_file).clicked() {
                let uid = self.next_uid;
                self.next_uid += 1;
                self.tabs.push(Tab::new(uid, None, "untitled".into(), String::new(), "txt".into(), !self.trusted));
                self.active = self.tabs.len() - 1;
                ui.close_menu();
            }
            if ui.button(&self.loc.open_file_button_an_file).clicked() {
                self.pick_open_file();
                ui.close_menu();
            }
            if ui.button(&self.loc.open_folder).clicked() {
                self.pick_open_folder();
                ui.close_menu();
            }
            if ui.button(&self.loc.save_button_an_file).clicked() { self.save_tab(self.active); ui.close_menu(); }
            if ui.button(&self.loc.save_all_button).clicked() { self.save_all_tabs(); ui.close_menu(); }
            ui.separator();
            if ui.button(&self.loc.btn_settings).clicked() { self.show_settings = true; ui.close_menu(); }
            if ui.button(&self.loc.btn_store).clicked() { self.show_plugins = true; ui.close_menu(); }
        });
        ui.menu_button(&loc.edit, |ui| {
            let has_tab = !self.tabs.is_empty();
            if ui.add_enabled(has_tab, egui::Button::new(&loc.ctx_undo)).clicked() {
                self.pending_undo = Some(false);
                ui.close_menu();
            }
            if ui.add_enabled(has_tab, egui::Button::new(&loc.ctx_redo)).clicked() {
                self.pending_undo = Some(true);
                ui.close_menu();
            }
            ui.separator();
            if ui.add_enabled(has_tab, egui::Button::new(&loc.ctx_find)).clicked() {
                self.show_find = true;
                self.focus_find = true;
                ui.close_menu();
            }
            if ui.add_enabled(has_tab, egui::Button::new(&loc.ctx_go_to_line)).clicked() {
                self.show_goto = true;
                self.focus_goto = true;
                ui.close_menu();
            }
        });
            let loc = self.loc.clone();
            ui.menu_button(&loc.view, |ui| {
                if ui.button(format!("{} (Ctrl+Shift+P)", loc.command_palette)).clicked() { self.open_palette(true); ui.close_menu(); }
                if ui.button(format!("{} (Ctrl+P)", loc.quick_open)).clicked() { self.open_palette(false); ui.close_menu(); }
                if ui.button(format!("{} (Ctrl+Shift+F)", loc.search_project)).clicked() { self.open_search(); ui.close_menu(); }
                if ui.button(format!("{} (Ctrl+Shift+M)", loc.problems)).clicked() { self.show_output = true; self.show_problems = true; ui.close_menu(); }
                ui.separator();
                if ui.button(&loc.sidebar).clicked() { self.show_side = !self.show_side; ui.close_menu(); }
                if ui.button(&loc.terminal).clicked() { self.show_terminal = !self.show_terminal; ui.close_menu(); }
                if ui.button(&loc.output).clicked() { self.show_output = !self.show_output; ui.close_menu(); }
                ui.separator();
                if ui.button(&loc.file).clicked() { self.show_panel(Side::Explorer); ui.close_menu(); }
                if ui.button("Git").clicked() { self.show_panel(Side::Git); ui.close_menu(); }
                if ui.button(&loc.todo_title).clicked() { self.show_panel(Side::Todo); ui.close_menu(); }
            });
                ui.menu_button(&loc.start_bar, |ui| {
            if ui.button(&self.loc.start_btn).clicked() {
                let run_cmd = self.project.run_command.clone().unwrap_or_default();
                self.run_command(&run_cmd, false);
                ui.close_menu();
            }
            if ui.button(&self.loc.compil).clicked() {
                let build_cmd = self.project.build_command.clone().unwrap_or_default();
                self.run_command(&build_cmd, true);
                ui.close_menu();
            }
            if ui.add_enabled(self.running, egui::Button::new(&self.loc.stop_run)).clicked() {
                self.stop_command();
                ui.close_menu();
            }
        });
        let reference_title = self.loc.reference.clone();
        ui.menu_button(reference_title, |ui| {
            if ui.button(&self.loc.about).clicked() { self.show_about = true; ui.close_menu(); }
            if ui.button("GitHub (F8)").clicked() { self.show_github = true; ui.close_menu(); }
            if ui.button(&self.loc.report_a_bug).clicked() { self.show_issues = true; ui.close_menu(); }
            if ui.button(&self.loc.known_bugs).clicked() { self.show_known_bugs = true; ui.close_menu(); }
            if ui.button(&self.loc.update_check).clicked() { self.start_update_check(true); ui.close_menu(); }
        });
    }

    pub(crate) fn ui_toolbar(&mut self, ctx: &egui::Context) {
        let pal = vs_style::palette(self.dark);
        let frame = egui::Frame::NONE
            .inner_margin(egui::Margin::symmetric(6, 2))
            .fill(pal.chrome)
            .stroke(egui::Stroke::new(1.0_f32, pal.border));
        egui::TopBottomPanel::top("toolbar").frame(frame).show(ctx, |ui| {
            egui::ScrollArea::horizontal().id_salt("toolbar_scroll").auto_shrink([false, true]).show(ui, |ui| {
            ui.horizontal(|ui| {
                if self.compact {
                    if ui.button(&self.loc.sidebar).clicked() {
                        self.show_side = !self.show_side;
                    }
                    ui.separator();
                }
                let has_tab = !self.tabs.is_empty();
                if ui.add_enabled(has_tab, egui::Button::new(&self.loc.ctx_undo)).clicked() {
                    self.pending_undo = Some(false);
                }
                if ui.add_enabled(has_tab, egui::Button::new(&self.loc.ctx_redo)).clicked() {
                    self.pending_undo = Some(true);
                }
                ui.separator();
                if ui.add_enabled(has_tab, egui::Button::new(&self.loc.save_button_an_file)).clicked() {
                    self.save_tab(self.active);
                }
                if ui.add_enabled(has_tab, egui::Button::new(&self.loc.save_all_button)).clicked() {
                    self.save_all_tabs();
                }
                ui.separator();
                let run = egui::Button::new(RichText::new(format!("▶ {}", self.loc.start_btn)).color(pal.run_green));
                if ui.add(run).on_hover_text(&self.loc.start_btn_hover).clicked() {
                    let run_cmd = self.project.run_command.clone().unwrap_or_default();
                    self.run_command(&run_cmd, false);
                }
                if ui.button(&self.loc.compil).on_hover_text(&self.loc.compil_hover).clicked() {
                    let build_cmd = self.project.build_command.clone().unwrap_or_default();
                    self.run_command(&build_cmd, true);
                }
                if self.running {
                    let stop = egui::Button::new(RichText::new(format!("■ {}", self.loc.stop_run)).color(Color32::from_rgb(0xE0, 0x4B, 0x4B)));
                    if ui.add(stop).clicked() {
                        self.stop_command();
                    }
                }
            });
            });
        });
    }

    pub(crate) fn ui_status(&mut self, ctx: &egui::Context) {
        let pal = vs_style::palette(self.dark);
        let frame = egui::Frame::NONE.inner_margin(egui::Margin::symmetric(8, 2)).fill(pal.status_bg);
        egui::TopBottomPanel::bottom("status").frame(frame).show(ctx, |ui| {
            {
                let v = ui.visuals_mut();
                v.override_text_color = Some(pal.status_text);
                v.widgets.hovered.weak_bg_fill = Color32::from_white_alpha(40);
                v.widgets.active.weak_bg_fill = Color32::from_white_alpha(70);
                v.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0_f32, Color32::from_white_alpha(90));
            }
            ui.horizontal(|ui| {
                if !self.trusted && self.root.is_some() {
                    if ui.button(RichText::new(&self.loc.limited_mode).color(Color32::from_rgb(230, 160, 60))).clicked() {
                        self.trust_prompt = true;
                    }
                }

                if let (false, Some(git::Status::Repo(s))) = (self.compact, &self.git) {
                    let response = ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;

                        ui.add(
                            egui::Image::new(egui::include_image!("../../images/iconEditor/git_branch.png"))
                                .fit_to_exact_size(egui::vec2(14.0, 14.0)),
                        )
                        .on_hover_text(&self.loc.git_branch_text);
                        ui.label(&s.branch);

                        ui.add(
                            egui::Image::new(egui::include_image!("../../images/iconEditor/arrow_down.png"))
                                .fit_to_exact_size(egui::vec2(14.0, 14.0)),
                        )
                        .on_hover_text(&self.loc.incoming_changes);
                        ui.label(s.behind.to_string());

                        ui.add(
                            egui::Image::new(egui::include_image!("../../images/iconEditor/arrow_up.png"))
                                .fit_to_exact_size(egui::vec2(14.0, 14.0)),
                        )
                        .on_hover_text(&self.loc.outgoing_changes);
                        ui.label(s.ahead.to_string());
                    });

                    if response.response.interact(egui::Sense::click()).clicked() {
                        self.show_panel(Side::Git);
                    }

                    ui.separator();
                }

                ui.label(&self.status);

                let busy_text = if self.running {
                    Some(self.active_task_title.clone())
                } else if !self.active_task_title.is_empty() && self.task_done_at.is_none() {
                    Some(self.active_task_title.clone())
                } else {
                    None
                };

                let recently_done = self
                    .task_done_at
                    .map(|t| t.elapsed() < Duration::from_secs(4))
                    .unwrap_or(false);

                if let Some(task_label) = busy_text {
                    ui.separator();
                    let resp = ui.horizontal(|ui| {
                        ui.add(egui::Spinner::new().size(13.0).color(pal.status_text));
                        ui.label(RichText::new(&task_label).color(pal.status_text));
                    });
                    if resp.response.interact(Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        self.show_task_window = !self.show_task_window;
                    }
                } else if recently_done && !self.output_log.is_empty() {
                    ctx.request_repaint_after(Duration::from_millis(250));
                    ui.separator();
                    if ui.button(RichText::new(&self.loc.task_logs).color(pal.status_text)).clicked() {
                        self.show_task_window = !self.show_task_window;
                    }
                }

                if self.show_output && !self.compact {
                    let errors = self.output_log.lines().filter(|l| l.contains("error")).count();
                    let warnings = self.output_log.lines().filter(|l| l.contains("warning")).count();

                    if errors > 0 {
                        ui.add(
                            egui::Image::new(egui::include_image!("../../images/iconEditor/error.png"))
                                .fit_to_exact_size(egui::vec2(16.0, 16.0)),
                        );
                        ui.colored_label(Color32::LIGHT_RED, format!("{errors} err"));
                    }

                    if warnings > 0 {
                        ui.add(
                            egui::Image::new(egui::include_image!("../../images/iconEditor/warning.png"))
                                .fit_to_exact_size(egui::vec2(16.0, 16.0)),
                        );
                        ui.colored_label(Color32::from_rgb(255, 214, 102), format!("{warnings} warn"));
                    }

                    if errors == 0 && warnings == 0 {
                        ui.add(
                            egui::Image::new(egui::include_image!("../../images/iconEditor/done.png"))
                                .fit_to_exact_size(egui::vec2(16.0, 16.0)),
                        );
                        ui.colored_label(pal.status_text, &self.loc.well_done);
                    }
                }

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.button("⚙").clicked() { self.show_settings = true; }
                    if !self.compact {
                        let ind = if self.eff.insert_spaces { format!("{} {}", self.loc.spaces, self.eff.tab_size) } else { "Tab".to_string() };
                        if ui.button(&self.loc.report_a_bug_btn_down)
                            .on_hover_text(&self.loc.qa_engineer)
                            .clicked()
                            {
                                self.show_issues = true; ui.close_menu();
                            }
                         if ui.button(&self.loc.idea_button)
                             .on_hover_text(&self.loc.idea_hover)
                             .clicked() {
                                 self.show_issues = true; ui.close_menu()    ;
                             }

                        ui.label(format!("{ind}   UTF-8"));
                    }

                    if let Some(tab) = self.tabs.get(self.active) {
                        if tab.text.len() < 2_000_000 {
                            let id = egui::Id::new(("editor", tab.uid));
                            if let Some((a, _)) = cursor_range(ctx, id) {
                                let before = &tab.text[..byte_idx(&tab.text, a)];
                                let ln = before.bytes().filter(|b| *b == b'\n').count() + 1;
                                let col = before.rsplit('\n').next().map(|l| l.chars().count()).unwrap_or(0) + 1;
                                ui.label(format!("{} {ln}   {} {col}", self.loc.status_ln, self.loc.status_ch));
                            }
                        }
                    }
                });
            });
        });
    }

    pub(crate) fn ui_small_screen_warning(&mut self, ctx: &egui::Context) {
        let size = ctx.screen_rect().size();
        if size.x.min(size.y) >= platform::SMALL_SCREEN_MIN_SIDE {
            self.small_screen_dismissed = false;
            return;
        }
        if self.small_screen_dismissed {
            return;
        }
        let ink = Color32::from_rgb(0x4A, 0x35, 0x00);
        let frame = egui::Frame::NONE
            .fill(Color32::from_rgb(0xFF, 0xE0, 0x8A))
            .inner_margin(egui::Margin::symmetric(8, 4));
        egui::TopBottomPanel::top("small_screen_warning").frame(frame).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(&self.loc.small_screen).strong().color(ink));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.button(RichText::new(&self.loc.small_screen_ok).color(ink)).clicked() {
                        self.small_screen_dismissed = true;
                    }
                });
            });
            ui.label(RichText::new(&self.loc.small_screen_hint).small().color(ink));
        });
    }
}
