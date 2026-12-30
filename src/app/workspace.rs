/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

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
        self.problems.clear();
        self.palette = None;
        self.reset_search();
        self.trusted = self.trust.is_trusted(&p);
        self.trust_prompt = !self.trusted;
        self.root = Some(p);
        self.load_project();
        self.recompute();
        self.git_dirty = true;
        self.todos.clear();
        self.todo_gen += 1;
        self.todo_force = true;
        self.show_panel(Side::Explorer);
    }

    pub(crate) fn apply_theme(&mut self, ctx: &egui::Context) {
        if self.applied_theme != self.eff.theme {
            self.dark = is_dark(&self.eff.theme);
            vs_style::apply(ctx, self.dark);
            self.applied_theme = self.eff.theme.clone();
        }
    }
}
