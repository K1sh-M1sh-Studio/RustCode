/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

//! Рабочая область: корневая папка, доверие, настройки проекта и тема.

use super::*;

impl App {
    pub(crate) fn recompute(&mut self) {
        self.eff = if self.trusted { self.user.merged(&self.project) } else { self.user.clone() };
        self.dir_cache.clear();
    }

    pub(crate) fn load_project(&mut self) {
        self.project = match (&self.root, self.trusted) {
            (Some(r), true) => settings::load_json(&settings::project_settings_path(r)),
            _ => ProjectSettings::default(),
        };
    }

    pub(crate) fn set_root(&mut self, p: PathBuf) {
        self.terminals.clear();
        self.term_error = None;
        self.git = None;
        self.badges.clear();
        self.dir_cache.clear();
        self.git_msg.clear();
        self.trusted = self.trust.is_trusted(&p);
        self.trust_prompt = !self.trusted;
        self.root = Some(p);
        self.load_project();
        self.recompute();
        self.git_dirty = true;
        self.show_side = true;
        self.side = Side::Explorer;
    }

    pub(crate) fn apply_theme(&mut self, ctx: &egui::Context) {
        let mut style = (*ctx.style()).clone();
        style.visuals.widgets.noninteractive.corner_radius = egui::CornerRadius::same(6);
        style.visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(6);
        style.visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(6);
        style.visuals.widgets.active.corner_radius = egui::CornerRadius::same(6);
        style.visuals.window_corner_radius = egui::CornerRadius::same(10);
        style.animation_time = 0.15;
        ctx.set_style(style);

        if self.applied_theme != self.eff.theme {
            self.dark = is_dark(&self.eff.theme);
            ctx.set_visuals(if self.dark { egui::Visuals::dark() } else { egui::Visuals::light() });
            self.applied_theme = self.eff.theme.clone();
        }
    }
}
