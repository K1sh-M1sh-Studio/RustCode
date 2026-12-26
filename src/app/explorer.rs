/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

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
                        egui::Image::new(egui::include_image!("../../images/iconEditor/folder.png"))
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
                    if self.trusted {
                        ui.separator();
                        if ui.button(&self.loc.copy_text).clicked() {
                            *act = TreeAct::Duplicate(e.path.clone());
                            ui.close_menu();
                        }
                        if ui.button(&self.loc.rename_btn).clicked() {
                            *act = TreeAct::StartRename(e.path.clone());
                            ui.close_menu();
                        }
                        if ui.button(RichText::new(&self.loc.ctx_delete).color(Color32::LIGHT_RED)).clicked() {
                            *act = TreeAct::Delete(e.path.clone());
                            ui.close_menu();
                        }
                    }
                });
            } else {
                let sel = self.tabs.get(self.active).and_then(|t| t.path.as_ref()) == Some(&e.path);
                ui.horizontal(|ui| {
                    ui.add(
                        egui::Image::new(file_icon(&e.path))
                            .max_size(vec2(16.0, 16.0)),
                    );
                    let mut t = RichText::new(format!(" {}", e.name));
                    if let Some(c) = color {
                        t = t.color(c);
                    }

                    let resp = ui.selectable_label(sel, t);
                    if resp.clicked() {
                        *act = TreeAct::Open(e.path.clone());
                    }
                    if resp.interact(Sense::drag()).dragged() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
                        ui.ctx().memory_mut(|m| {
                            m.data.insert_temp(egui::Id::new("dragged_tree_file"), e.path.clone())
                        });
                    }

                    if self.trusted {
                        resp.context_menu(|ui| {
                            if self.is_launchable(&e.path) {
                                if ui.button(&self.loc.launch_run).clicked() {
                                    *act = TreeAct::Run(e.path.clone());
                                    ui.close_menu();
                                }
                                if ui.button(&self.loc.launch_edit).clicked() {
                                    *act = TreeAct::Edit(e.path.clone());
                                    ui.close_menu();
                                }
                                ui.separator();
                            }
                            if ui.button(&self.loc.copy_text).clicked() {
                                *act = TreeAct::Duplicate(e.path.clone());
                                ui.close_menu();
                            }
                            if ui.button(&self.loc.rename_btn).clicked() {
                                *act = TreeAct::StartRename(e.path.clone());
                                ui.close_menu();
                            }
                            if ui.button(RichText::new(&self.loc.ctx_delete).color(Color32::LIGHT_RED)).clicked() {
                                *act = TreeAct::Delete(e.path.clone());
                                ui.close_menu();
                            }
                        });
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
                self.pick_open_folder();
            }
            return;
        };
        ui.horizontal(|ui| {
            ui.label(RichText::new(name_of(&root).to_uppercase()).strong());
            let update_icon = egui::Image::new(egui::include_image!("../../images/iconEditor/update_btn.png"))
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
                    let folder_icon = egui::Image::new(egui::include_image!("../../images/iconEditor/add_folder.png"))
                        .fit_to_exact_size(egui::vec2(16.0, 16.0));

                    if ui.add(egui::ImageButton::new(folder_icon).frame(false))
                        .on_hover_text(&self.loc.new_folder)
                        .clicked()
                    {
                        self.new_entry = Some((root.clone(), true, String::new()));
                    }

                    let file_icon = egui::Image::new(egui::include_image!("../../images/iconEditor/add_file.png"))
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
            TreeAct::Open(p) => self.open_file_by_user(p),
            TreeAct::Edit(p) => self.open_file(p),
            TreeAct::Run(p) => self.launch_program(&p),
            TreeAct::New { dir, is_dir } => self.new_entry = Some((dir, is_dir, String::new())),
            TreeAct::Delete(p) => self.confirm_delete = Some(p),
            TreeAct::Duplicate(p) => self.duplicate_entry(p),
            TreeAct::StartRename(p) => {
                let name = name_of(&p);
                self.rename_entry = Some((p, name));
            }
            TreeAct::None => {}
        }
    }
}

fn file_icon(path: &Path) -> egui::ImageSource<'static> {
        let file_name = path.file_name().and_then(|n| n.to_str());
        let ext = path.extension().and_then(|e| e.to_str());

        match (file_name, ext) {
            (Some(".gitignore" | ".gitattributes" | ".gitmodules"), _) => {
                egui::include_image!("../../images/iconEditor/gitIcon.png")
            }
            (Some("Cargo.toml" | "Cargo.lock"), _) => {
                egui::include_image!("../../images/iconFile/file_rs.png")
            }
            (Some("LICENSE" | "LICENSE.txt" | "LICENSE.rar" | "LICENSE.zip" | "LICENSE.7z"), _) => {
                egui::include_image!("../../images/iconFile/file_license.png")
            }

            (_, Some("rs")) => egui::include_image!("../../images/iconFile/file_rs.png"),
            (_, Some("py" | "pyw")) => egui::include_image!("../../images/iconFile/file_py.png"),
            (_, Some("cpp" | "cc" | "cxx" | "hpp" | "hxx" | "hh")) => egui::include_image!("../../images/iconFile/file_cpp.png"),
            (_, Some("c" | "h")) => egui::include_image!("../../images/iconFile/file_c.png"),
            (_, Some("go")) => egui::include_image!("../../images/iconFile/file_go.png"),
            (_, Some("cs")) => egui::include_image!("../../images/iconFile/file_cs.png"),
            (_, Some("md" | "markdown")) => egui::include_image!("../../images/iconFile/file_md.png"),
            (_, Some("log" | "logs")) => egui::include_image!("../../images/iconFile/file_log.png"),
            (_, Some("json")) => egui::include_image!("../../images/iconFile/file_json.png"),
            (_, Some("html" | "htm")) => egui::include_image!("../../images/iconFile/file_html.png"),
            (_, Some("js")) => egui::include_image!("../../images/iconFile/file_js.png"),
            (_, Some("css")) => egui::include_image!("../../images/iconFile/file_css.png"),
            (_, Some("php")) => egui::include_image!("../../images/iconFile/file_php.png"),
            (_, Some("jpg" | "jpeg" | "png" | "ico" | "svg")) => egui::include_image!("../../images/iconFile/file_image.png"),
            (_, Some("zip" | "7z" | "rar" | "tar")) => egui::include_image!("../../images/iconFile/file_zip.png"),
            (_, Some("bat" | "sh")) => egui::include_image!("../../images/iconFile/file_bat.png"),
            _ => egui::include_image!("../../images/iconFile/file.png"),
        }
}
