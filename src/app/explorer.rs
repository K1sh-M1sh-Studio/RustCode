/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

//! Проводник (дерево файлов) в боковой панели.

use super::*;

impl App {
    pub(crate) fn excluded(&self, name: &str) -> bool {
        self.eff.explorer_exclude.iter().any(|pat| {
            if let Some(suf) = pat.strip_prefix('*') { name.ends_with(suf) } else { name == pat }
        })
    }

    pub(crate) fn list_dir(&mut self, dir: &Path) -> Arc<Vec<Entry>> {
        if let Some((t, v)) = self.dir_cache.get(dir) {
            if t.elapsed() < Duration::from_secs(3) { return v.clone(); }
        }
        let mut v = vec![];
        if let Ok(rd) = std::fs::read_dir(dir) {
            for e in rd.flatten() {
                let name = e.file_name().to_string_lossy().to_string();
                if self.excluded(&name) { continue; }
                let path = e.path();
                let is_dir = path.is_dir();
                v.push(Entry { path, name, is_dir });
            }
        }
        v.sort_by(|a, b| b.is_dir.cmp(&a.is_dir).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase())));
        let v = Arc::new(v);
        self.dir_cache.insert(dir.to_path_buf(), (Instant::now(), v.clone()));
        v
    }

    pub(crate) fn tree(&mut self, ui: &mut egui::Ui, dir: &Path, act: &mut TreeAct) {
        let entries = self.list_dir(dir);
        for e in entries.iter() {
            let badge = self.badges.get(&e.path).copied();
            let color = badge.map(badge_color);
            if e.is_dir {
                let mut t = RichText::new(&e.name);
                if let Some(c) = color { t = t.color(c); }

                let r = egui::CollapsingHeader::new(t)
                    .id_salt(&e.path)
                    .icon(|ui, _open, response| {
                        let rect = egui::Rect::from_center_size(
                            response.rect.center(),
                            vec2(16.0, 16.0),
                        );
                        egui::Image::new(egui::include_image!("../../images/folder.png"))
                            .paint_at(ui, rect);
                    })
                    .show(ui, |ui| self.tree(ui, &e.path, act));

                r.header_response.context_menu(|ui| {
                    if ui.button(&self.loc.new_file).clicked() {
                        *act = TreeAct::New { dir: e.path.clone(), is_dir: false };
                        ui.close_menu();
                    }
                    if ui.button(&self.loc.new_folder).clicked() {
                        *act = TreeAct::New { dir: e.path.clone(), is_dir: true };
                        ui.close_menu();
                    }
                });
            } else {
                let sel = self.tabs.get(self.active).and_then(|t| t.path.as_ref()) == Some(&e.path);
                ui.horizontal(|ui| {
                    ui.add(egui::Image::new(egui::include_image!("../../images/file.png")).max_size(vec2(16.0, 16.0)));
                    let mut t = RichText::new(format!(" {}", e.name));
                    if let Some(c) = color { t = t.color(c); }
                    if ui.selectable_label(sel, t).clicked() {
                        *act = TreeAct::Open(e.path.clone());
                    }
                    if let Some(b) = badge {
                        ui.label(RichText::new(b.to_string()).small().color(badge_color(b)));
                    }
                });
            }
        }
    }

    pub(crate) fn explorer_ui(&mut self, ui: &mut egui::Ui) {
        let Some(root) = self.root.clone() else {
            ui.label(&self.loc.folder_not_open);
            if ui.button(&self.loc.open_folder).clicked() {
                if let Some(p) = rfd::FileDialog::new().pick_folder() { self.set_root(p); }
            }
            return;
        };
        ui.horizontal(|ui| {
            ui.label(RichText::new(name_of(&root).to_uppercase()).strong());
            let update_icon = egui::Image::new(egui::include_image!("../../images/update_btn.png"))
                .fit_to_exact_size(egui::vec2(16.0, 16.0));

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.add(egui::ImageButton::new(update_icon).frame(false))
                    .on_hover_text(&self.loc.update_btn_hover)
                    .clicked()
                    {
                        self.dir_cache.clear();
                        self.git_dirty = true;
                    }

                if self.trusted {
                    let folder_icon = egui::Image::new(egui::include_image!("../../images/add_folder.png"))
                        .fit_to_exact_size(egui::vec2(16.0, 16.0));

                    if ui.add(egui::ImageButton::new(folder_icon).frame(false))
                        .on_hover_text(&self.loc.new_folder)
                        .clicked()
                    {
                        self.new_entry = Some((root.clone(), true, String::new()));
                    }

                    let file_icon = egui::Image::new(egui::include_image!("../../images/add_file.png"))
                        .fit_to_exact_size(egui::vec2(16.0, 16.0));

                    if ui.add(egui::ImageButton::new(file_icon).frame(false))
                        .on_hover_text(&self.loc.new_file)
                        .clicked()
                    {
                        self.new_entry = Some((root.clone(), false, String::new()));
                    }
                }
            });
        });
        ui.separator();
        let mut act = TreeAct::None;
        egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
            self.tree(ui, &root, &mut act);
        });
        match act {
            TreeAct::Open(p) => self.open_file(p),
            TreeAct::New { dir, is_dir } => self.new_entry = Some((dir, is_dir, String::new())),
            TreeAct::None => {}
        }
    }
}
