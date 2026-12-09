/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

//! Общая раскладка: боковая панель, центральная область, приветствие.

use crate::version;
use super::*;

impl App {
    pub(crate) fn ui_sidebar(&mut self, ctx: &egui::Context) {
        if !self.show_side { return; }
        egui::SidePanel::left("side").resizable(true).default_width(270.0).show(ctx, |ui| {
            let n = match &self.git {
                Some(git::Status::Repo(s)) => s.files.len(),
                _ => 0,
            };
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.side, Side::Explorer, &self.loc.file);
                let t = if n > 0 { format!("Git ({n})") } else { "Git".to_string() };
                ui.selectable_value(&mut self.side, Side::Git, t);
            });
            ui.separator();
            match self.side {
                Side::Explorer => self.explorer_ui(ui),
                Side::Git => self.git_ui(ui),
            }
        });
    }

    pub(crate) fn ui_central(&mut self, ctx: &egui::Context) {
        let bg = self.themes.themes.get(&self.eff.theme)
            .and_then(|t| t.settings.background)
            .map(|c| Color32::from_rgb(c.r, c.g, c.b))
            .unwrap_or(ctx.style().visuals.panel_fill);
        let frame = egui::Frame::NONE.fill(bg).inner_margin(egui::Margin::same(4));
        egui::CentralPanel::default().frame(frame).show(ctx, |ui| {
            let mut close = None;
            let mut activate = None;

            egui::ScrollArea::horizontal().id_salt("tabs_scroll").show(ui, |ui| {
                ui.horizontal(|ui| {
                    for (i, t) in self.tabs.iter().enumerate() {
                        let label = if t.dirty { format!("{} !", t.title) } else { t.title.clone() };
                        if ui.selectable_label(i == self.active, label).clicked() { activate = Some(i); }
                        if ui.small_button("×").clicked() { close = Some(i); }
                        ui.add_space(4.0);
                    }
                });
            });
            if let Some(i) = activate { self.active = i; }
            if let Some(i) = close { self.request_close(i); }
            ui.separator();
            if self.tabs.is_empty() {
                self.welcome_ui(ui);
            } else {
                self.active = self.active.min(self.tabs.len() - 1);
                self.editor_ui(ui);
            }
        });
    }

    pub(crate) fn welcome_ui(&mut self, ui: &mut egui::Ui) {
        ui.vertical_centered(|ui| {
            ui.add_space(40.0);
            ui.add(
                egui::Image::new(egui::include_image!("../../images/icon_black.png"))
                    .fit_to_exact_size(egui::vec2(96.0, 96.0))
                    .tint(ui.visuals().text_color())
            );
            ui.add_space(10.0);
            ui.heading(format!("RustCode >> Beta v.{}", version::get_version()));
            ui.label(&self.loc.welcome_cap);
            ui.add_space(16.0);
            if ui.button(&self.loc.open_folder).clicked() {
                if let Some(p) = rfd::FileDialog::new().pick_folder() { self.set_root(p); }
            }
            if ui.button(&self.loc.open_file_button_an_file).clicked() {
                if let Some(p) = rfd::FileDialog::new().pick_file() { self.open_file(p); }
            }
            if ui.button(&self.loc.report_a_bug_btn_down).clicked() {
                self.show_issues = true; ui.close_menu();
            }
            ui.add_space(16.0);
            ui.label(&self.loc.welcome_text);
        });
    }
}
