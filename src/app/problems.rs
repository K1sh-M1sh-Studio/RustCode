/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

//! Errors and warnings of the last build or run: the list and the marks in the editor.

use super::*;
use crate::diagnostics::{self, Diag};

pub(crate) struct Problem {
    /// Canonical path, so it can be compared with the path of an open tab
    pub(crate) path: PathBuf,
    pub(crate) diag: Diag,
}

impl App {
    pub(crate) fn collect_problems(&mut self) {
        let root = self.root.clone().unwrap_or_default();
        let mut cache: HashMap<String, PathBuf> = HashMap::new();
        self.problems = diagnostics::parse(&self.output_log)
            .into_iter()
            .map(|diag| {
                let path = cache
                    .entry(diag.file.clone())
                    .or_insert_with(|| canon(&root.join(&diag.file)))
                    .clone();
                Problem { path, diag }
            })
            .collect();
        self.problems.sort_by_key(|p| (!p.diag.error, p.path.clone(), p.diag.line));
        if !self.problems.is_empty() {
            self.show_problems = true;
        }
    }

    /// `(line, is_error, message)` for the file in the active tab.
    pub(crate) fn editor_marks(&self) -> Vec<(usize, bool, String)> {
        if self.problems.is_empty() {
            return Vec::new();
        }
        let Some(path) = self.tabs.get(self.active).and_then(|t| t.path.as_ref()) else { return Vec::new() };
        let path = canon(path);
        self.problems
            .iter()
            .filter(|p| p.path == path)
            .map(|p| (p.diag.line, p.diag.error, p.diag.message.clone()))
            .collect()
    }

    pub(crate) fn problems_ui(&mut self, ui: &mut egui::Ui) {
        ui.checkbox(&mut self.problems_file_only, &self.loc.problems_current_file);
        let current = self.tabs.get(self.active).and_then(|t| t.path.as_ref()).map(|p| canon(p));
        let list: Vec<&Problem> = self
            .problems
            .iter()
            .filter(|p| !self.problems_file_only || Some(&p.path) == current.as_ref())
            .collect();
        if list.is_empty() {
            ui.label(&self.loc.problems_none);
            return;
        }
        let mut jump = None;
        egui::ScrollArea::vertical().id_salt("problems_scroll").auto_shrink([false, false]).show(ui, |ui| {
            for p in list {
                let (icon, color) = if p.diag.error {
                    ("✖", Color32::from_rgb(224, 82, 82))
                } else {
                    ("⚠", Color32::from_rgb(214, 160, 40))
                };
                ui.horizontal(|ui| {
                    ui.colored_label(color, icon);
                    let text = format!("{}:{}:{}  {}", p.diag.file, p.diag.line, p.diag.col, p.diag.message);
                    if ui.add(egui::Label::new(text).sense(Sense::click())).clicked() {
                        jump = Some((p.path.clone(), p.diag.line));
                    }
                });
            }
        });
        if let Some((path, line)) = jump {
            let ctx = ui.ctx().clone();
            self.jump_to_line(&ctx, path, line);
        }
    }
}
