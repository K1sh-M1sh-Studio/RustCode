/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

use crate::version;
use super::*;

impl App {
    pub(crate) fn ui_sidebar(&mut self, ctx: &egui::Context) {
        if !self.show_side { return; }
        let docked = self.docked_panels();
        if docked.is_empty() { return; }
        if !docked.contains(&self.side) { self.side = docked[0]; }

        let panel = egui::SidePanel::left("side");
        let panel = if self.compact {
            panel.resizable(false).exact_width(ctx.screen_rect().width())
        } else {
            panel.resizable(true).default_width(self.layout.side_width)
        };
        let out = panel.show(ctx, |ui| {
            self.panel_tabs(ui, &docked);
            ui.separator();
            match self.side {
                Side::Explorer => self.explorer_ui(ui),
                Side::Git => self.git_ui(ui),
                Side::Todo => self.todo_ui(ui),
            }
        });

        if !self.compact {
            let w = out.response.rect.width();
            if (w - self.layout.side_width).abs() > 1.5 {
                self.layout.side_width = w;
            }
        }
    }

    pub(crate) fn ui_tabs(&mut self, ctx: &egui::Context) {
        if self.tabs.is_empty() { return; }
        let pal = vs_style::palette(self.dark);
        let mut close = None;
        let mut activate = None;
        egui::TopBottomPanel::top("tabs_bar")
            .frame(egui::Frame::NONE.fill(pal.tab_strip))
            .show(ctx, |ui| {
                egui::ScrollArea::horizontal().id_salt("tabs_scroll").show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 1.0;
                        for (i, t) in self.tabs.iter().enumerate() {
                            let active = i == self.active;
                            let (fill, text_col) = if active {
                                (pal.tab_active, pal.tab_active_text)
                            } else {
                                (Color32::TRANSPARENT, pal.tab_inactive_text)
                            };
                            let label = if t.dirty { format!("{} •", t.title) } else { t.title.clone() };
                            egui::Frame::NONE
                                .fill(fill)
                                .inner_margin(egui::Margin::symmetric(8, 3))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        let l = ui.add(
                                            egui::Label::new(RichText::new(label).color(text_col))
                                                .selectable(false)
                                                .sense(Sense::click()),
                                        );
                                        if l.clicked() { activate = Some(i); }
                                        if l.middle_clicked() { close = Some(i); }
                                        let x = ui.add(egui::Button::new(RichText::new("×").color(text_col)).frame(false).small());
                                        if x.clicked() { close = Some(i); }
                                    });
                                });
                        }
                    });
                });
            });
        if let Some(i) = activate { self.active = i; }
        if let Some(i) = close { self.request_close(i); }
    }

    pub(crate) fn ui_central(&mut self, ctx: &egui::Context) {
        let bg = self.themes.themes.get(&self.eff.theme)
            .and_then(|t| t.settings.background)
            .map(|c| Color32::from_rgb(c.r, c.g, c.b))
            .unwrap_or(ctx.style().visuals.panel_fill);
        let frame = egui::Frame::NONE.fill(bg).inner_margin(egui::Margin::same(2));
        egui::CentralPanel::default().frame(frame).show(ctx, |ui| {
            if self.tabs.is_empty() {
                self.welcome_ui(ui);
            } else {
                self.active = self.active.min(self.tabs.len() - 1);
                if self.tabs[self.active].history.is_some() {
                    self.history_ui(ui);
                } else {
                    self.editor_ui(ui);
                }
            }
        });
    }

    pub(crate) fn welcome_ui(&mut self, ui: &mut egui::Ui) {
        ui.vertical_centered(|ui| {
            ui.add_space(40.0);
            ui.add(
                egui::Image::new(egui::include_image!("../../images/icon/icon_black.png"))
                    .fit_to_exact_size(egui::vec2(96.0, 96.0))
                    .tint(ui.visuals().text_color())
            );
            ui.add_space(10.0);
            ui.heading(format!("RustCode >> v.{}", version::get_version()));
            ui.label(&self.loc.welcome_cap);
            ui.add_space(10.0);
            if ui.button(&self.loc.open_folder).clicked() {
                self.pick_open_folder();
            }
            if ui.button(&self.loc.open_file_button_an_file).clicked() {
                self.pick_open_file();
            }
            if ui.button(&self.loc.report_a_bug_btn_down).clicked() {
                self.show_issues = true; ui.close_menu();
            }
            if ui.button(&self.loc.idea_button).clicked() {
                self.show_issues = true; ui.close_menu();
            }
            ui.add_space(16.0);
            ui.label(&self.loc.welcome_text);
        });
    }
}
