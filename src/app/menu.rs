/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

//! Заголовок окна, верхнее меню и строка состояния.

use super::*;
use crate::version;

impl App {
    pub(crate) fn ui_title_bar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("title_bar")
            .frame(egui::Frame::NONE.inner_margin(egui::Margin::symmetric(8, 4)).fill(ctx.style().visuals.widgets.noninteractive.bg_fill))
            .show(ctx, |ui| {
                let title_bar_rect = ui.max_rect();
                let response = ui.interact(title_bar_rect, egui::Id::new("title_bar_drag"), Sense::click_and_drag());

                if response.drag_started() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                }
                if response.double_clicked() {
                    let is_max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!is_max));
                }

                ui.horizontal(|ui| {
                    ui.add(egui::Image::new(egui::include_image!("../../images/icon.png")).max_size(vec2(16.0, 16.0)));

                    let project_name = self.root.as_ref().map(|p| name_of(p)).unwrap_or_else(|| self.loc.unnamed.clone());
                    let title = if !self.trusted && self.root.is_some() {
                        format!("RustCode >> Beta v.{}|| {} || {}", version::get_version(), project_name, &self.loc.limited_mode)
                    } else if self.root.is_some() {
                        format!("RustCode >> Beta v.{} || {}", version::get_version(), project_name)
                    } else {
                        format!("RustCode >> Beta v.{}", version::get_version()).to_string()
                    };

                    ui.label(RichText::new(title).strong());

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let icon_size = egui::vec2(10.0, 10.0);

                        // Кнопка закрытия
                        let close_btn = egui::ImageButton::new(
                            egui::Image::new(egui::include_image!("../../images/close.png")).fit_to_exact_size(icon_size)
                            .tint(ui.visuals().text_color())
                        );
                        if ui.add(close_btn).clicked() {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }

                        // Кнопка разворачивания
                        let max_btn = egui::ImageButton::new(
                            egui::Image::new(egui::include_image!("../../images/maximize.png")).fit_to_exact_size(icon_size)
                            .tint(ui.visuals().text_color())
                        );
                        if ui.add(max_btn).clicked() {
                            let is_max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!is_max));
                        }

                        // Кнопка сворачивания
                        let min_btn = egui::ImageButton::new(
                            egui::Image::new(egui::include_image!("../../images/minimize.png")).fit_to_exact_size(icon_size)
                            .tint(ui.visuals().text_color())
                        );
                        if ui.add(min_btn).clicked() {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                        }
                    });
                });
            });
    }

    pub(crate) fn ui_menu(&mut self, ctx: &egui::Context) {
        let loc = self.loc.clone();
        egui::TopBottomPanel::top("menu").show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                ui.menu_button(&loc.file, |ui| {
                    if ui.button(&self.loc.new_file).clicked() {
                        let uid = self.next_uid;
                        self.next_uid += 1;
                        self.tabs.push(Tab::new(uid, None, "untitled".into(), String::new(), "txt".into(), !self.trusted));
                        self.active = self.tabs.len() - 1;
                        ui.close_menu();
                    }
                    if ui.button(&self.loc.open_file_button_an_file).clicked() {
                        if let Some(p) = rfd::FileDialog::new().pick_file() { self.open_file(p); }
                        ui.close_menu();
                    }
                    if ui.button(&self.loc.open_folder).clicked() {
                        if let Some(p) = rfd::FileDialog::new().pick_folder() { self.set_root(p); }
                        ui.close_menu();
                    }
                    if ui.button(&self.loc.save_button_an_file).clicked() { self.save_tab(self.active); ui.close_menu(); }
                    if ui.button(&self.loc.save_all).clicked() { self.save_all_tabs(); ui.close_menu(); }
                    ui.separator();
                    if ui.button(&self.loc.btn_settings).clicked() { self.show_settings = true; ui.close_menu(); }
                    if ui.button(&self.loc.btn_store).clicked() { self.show_plugins = true; ui.close_menu(); }
                });
                ui.menu_button(&self.loc.view, |ui| {
                    if ui.button(&loc.sidebar).clicked() { self.show_side = !self.show_side; ui.close_menu(); }
                    if ui.button(&self.loc.terminal).clicked() { self.show_terminal = !self.show_terminal; ui.close_menu(); }
                    if ui.button(&self.loc.output).clicked() { self.show_output = !self.show_output; ui.close_menu(); }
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
                });
                ui.menu_button(&self.loc.reference, |ui| {
                    if ui.button(&self.loc.about).clicked() { self.show_about = true; ui.close_menu(); }
                    if ui.button("GitHub (F8)").clicked() { self.show_github = true; ui.close_menu(); }
                    if ui.button(&self.loc.report_a_bug).clicked() { self.show_issues = true; ui.close_menu(); }
                });
            });
        });
    }

    pub(crate) fn ui_status(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.horizontal(|ui| {
                if !self.trusted && self.root.is_some() {
                    if ui.button(RichText::new(&self.loc.limited_mode).color(Color32::from_rgb(230, 160, 60))).clicked() {
                        self.trust_prompt = true;
                    }
                }

                if let Some(git::Status::Repo(s)) = &self.git {
                    let response = ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;

                        ui.add(
                            egui::Image::new(egui::include_image!("../../images/git_branch.png"))
                                .fit_to_exact_size(egui::vec2(14.0, 14.0)),
                        )
                        .on_hover_text(&self.loc.git_branch_text);
                        ui.label(&s.branch);

                        ui.add(
                            egui::Image::new(egui::include_image!("../../images/arrow_down.png"))
                                .fit_to_exact_size(egui::vec2(14.0, 14.0)),
                        )
                        .on_hover_text(&self.loc.incoming_changes);
                        ui.label(s.behind.to_string());

                        ui.add(
                            egui::Image::new(egui::include_image!("../../images/arrow_up.png"))
                                .fit_to_exact_size(egui::vec2(14.0, 14.0)),
                        )
                        .on_hover_text(&self.loc.outgoing_changes);
                        ui.label(s.ahead.to_string());
                    });

                    if response.response.interact(egui::Sense::click()).clicked() {
                        self.show_side = true;
                        self.side = Side::Git;
                    }

                    ui.separator();
                }

                ui.label(&self.status);

                if self.show_output {
                    let errors = self.output_log.lines().filter(|l| l.contains("error")).count();
                    let warnings = self.output_log.lines().filter(|l| l.contains("warning")).count();

                    if errors > 0 {
                        ui.add(
                            egui::Image::new(egui::include_image!("../../images/error.png"))
                                .fit_to_exact_size(egui::vec2(16.0, 16.0)),
                        );
                        ui.colored_label(Color32::LIGHT_RED, format!("{errors} err"));
                    }

                    if warnings > 0 {
                        ui.add(
                            egui::Image::new(egui::include_image!("../../images/warning.png"))
                                .fit_to_exact_size(egui::vec2(16.0, 16.0)),
                        );
                        ui.colored_label(Color32::ORANGE, format!("{warnings} warn"));
                    }

                    if errors == 0 && warnings == 0 {
                        ui.add(
                            egui::Image::new(egui::include_image!("../../images/done.png"))
                                .fit_to_exact_size(egui::vec2(16.0, 16.0)),
                        );
                        ui.colored_label(Color32::from_rgb(46, 139, 87), &self.loc.well_done);
                    }
                }

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.button("⚙").clicked() { self.show_settings = true; }
                    let ind = if self.eff.insert_spaces { format!("{} {}", self.loc.spaces, self.eff.tab_size) } else { "Tab".to_string() };
                    if ui.button(&self.loc.report_a_bug_btn_down)
                        .on_hover_text(&self.loc.qa_engineer)
                        .clicked()
                        {
                            self.show_issues = true; ui.close_menu();
                        }

                    ui.label(format!("{ind}   UTF-8"));
                });
            });
        });
    }
}
