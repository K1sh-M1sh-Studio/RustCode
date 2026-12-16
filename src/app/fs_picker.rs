/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

//! Выбор файла или папки.
//! На ПК открывается системный диалог (rfd), на Android - собственный диалог в окне приложения.

#![allow(dead_code)]

use super::*;

#[derive(Clone)]
pub(crate) enum PickKind {
    OpenFile,
    OpenFolder,
    SaveFile { tab: usize },
}

pub(crate) struct FsPicker {
    kind: PickKind,
    dir: PathBuf,
    name: String,
    loaded: Option<PathBuf>,
    entries: Vec<(String, bool)>,
    error: Option<String>,
}

impl FsPicker {
    fn new(kind: PickKind, dir: PathBuf, name: String) -> Self {
        Self { kind, dir, name, loaded: None, entries: Vec::new(), error: None }
    }

    fn reload(&mut self) {
        self.entries.clear();
        self.error = None;
        match std::fs::read_dir(&self.dir) {
            Ok(rd) => {
                for e in rd.flatten() {
                    let name = e.file_name().to_string_lossy().to_string();
                    if name.starts_with('.') {
                        continue;
                    }
                    let is_dir = e.path().is_dir();
                    if matches!(self.kind, PickKind::OpenFolder) && !is_dir {
                        continue;
                    }
                    self.entries.push((name, is_dir));
                }
                // Папки сверху, дальше по алфавиту
                self.entries.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.to_lowercase().cmp(&b.0.to_lowercase())));
            }
            Err(e) => self.error = Some(e.to_string()),
        }
        self.loaded = Some(self.dir.clone());
    }
}

impl App {
    fn picker_start_dir(&self) -> PathBuf {
        self.root.clone().or_else(platform::projects_dir).unwrap_or_else(home_dir)
    }

    pub(crate) fn pick_open_file(&mut self) {
        #[cfg(not(target_os = "android"))]
        {
            if let Some(p) = rfd::FileDialog::new().pick_file() {
                self.open_file(p);
            }
        }
        #[cfg(target_os = "android")]
        {
            let d = self.picker_start_dir();
            self.picker = Some(FsPicker::new(PickKind::OpenFile, d, String::new()));
        }
    }

    pub(crate) fn pick_open_folder(&mut self) {
        #[cfg(not(target_os = "android"))]
        {
            if let Some(p) = rfd::FileDialog::new().pick_folder() {
                self.set_root(p);
            }
        }
        #[cfg(target_os = "android")]
        {
            let d = self.picker_start_dir();
            self.picker = Some(FsPicker::new(PickKind::OpenFolder, d, String::new()));
        }
    }

    /// «Сохранить как» для вкладки без файла (только Android; на ПК это делает rfd в `save_tab`).
    #[cfg(target_os = "android")]
    pub(crate) fn pick_save_file(&mut self, tab: usize) {
        let d = self.picker_start_dir();
        let name = self.tabs.get(tab).map(|t| t.title.clone()).unwrap_or_default();
        self.picker = Some(FsPicker::new(PickKind::SaveFile { tab }, d, name));
    }

    /// Диалог выбора файла/папки (рисуется, пока `self.picker` не пуст).
    pub(crate) fn ui_picker(&mut self, ctx: &egui::Context) {
        let Some(mut st) = self.picker.take() else { return };
        if st.loaded.as_ref() != Some(&st.dir) {
            st.reload();
        }

        let title = match st.kind {
            PickKind::OpenFile => self.loc.pick_file_title.clone(),
            PickKind::OpenFolder => self.loc.pick_folder_title.clone(),
            PickKind::SaveFile { .. } => self.loc.pick_save_title.clone(),
        };
        let w = (ctx.screen_rect().width() - 24.0).clamp(240.0, 520.0);
        let h = (ctx.screen_rect().height() * 0.45).clamp(140.0, 420.0);
        let mut chosen: Option<PathBuf> = None;
        let mut close = false;

        egui::Window::new(title)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
            .default_width(w)
            .show(ctx, |ui| {
                ui.set_width(w - 16.0);
                ui.horizontal_wrapped(|ui| {
                    if ui.button(&self.loc.pick_up).clicked() {
                        if let Some(p) = st.dir.parent() {
                            st.dir = p.to_path_buf();
                        }
                    }
                    if let Some(p) = platform::projects_dir() {
                        if ui.button(&self.loc.pick_home).clicked() {
                            st.dir = p;
                        }
                    }
                    let storage = PathBuf::from("/storage/emulated/0");
                    if platform::IS_ANDROID && storage.is_dir() && ui.button(&self.loc.pick_storage).clicked() {
                        st.dir = storage;
                    }
                });
                ui.label(RichText::new(st.dir.display().to_string()).small());
                ui.separator();

                let mut go: Option<PathBuf> = None;
                let mut fill_name: Option<String> = None;
                egui::ScrollArea::vertical().max_height(h).auto_shrink([false, true]).show(ui, |ui| {
                    if let Some(e) = &st.error {
                        ui.colored_label(Color32::LIGHT_RED, format!("{} {e}", self.loc.pick_error));
                    } else if st.entries.is_empty() {
                        ui.label(&self.loc.pick_empty);
                    }
                    for (name, is_dir) in &st.entries {
                        ui.horizontal(|ui| {
                            let img = if *is_dir {
                                egui::Image::new(egui::include_image!("../../images/folder.png"))
                            } else {
                                egui::Image::new(egui::include_image!("../../images/file.png"))
                            };
                            ui.add(img.max_size(vec2(18.0, 18.0)));
                            let btn = egui::Button::new(name).frame(false).min_size(vec2(ui.available_width(), 34.0));
                            if ui.add(btn).clicked() {
                                if *is_dir {
                                    go = Some(st.dir.join(name));
                                } else {
                                    match st.kind {
                                        PickKind::OpenFile => chosen = Some(st.dir.join(name)),
                                        PickKind::SaveFile { .. } => fill_name = Some(name.clone()),
                                        PickKind::OpenFolder => {}
                                    }
                                }
                            }
                        });
                    }
                });
                if let Some(d) = go {
                    st.dir = d;
                }
                if let Some(n) = fill_name {
                    st.name = n;
                }

                ui.separator();
                match st.kind {
                    PickKind::OpenFolder => {
                        if ui.button(&self.loc.pick_choose_folder).clicked() {
                            chosen = Some(st.dir.clone());
                        }
                    }
                    PickKind::SaveFile { .. } => {
                        ui.horizontal(|ui| {
                            ui.label(&self.loc.pick_file_name);
                            ui.text_edit_singleline(&mut st.name);
                        });
                        let can_save = !st.name.trim().is_empty();
                        if ui.add_enabled(can_save, egui::Button::new(&self.loc.pick_save)).clicked() {
                            chosen = Some(st.dir.join(st.name.trim()));
                        }
                    }
                    PickKind::OpenFile => {}
                }
                if ui.button(&self.loc.pick_cancel).clicked() {
                    close = true;
                }
            });

        if let Some(p) = chosen {
            match st.kind.clone() {
                PickKind::OpenFile => self.open_file(p),
                PickKind::OpenFolder => self.set_root(p),
                PickKind::SaveFile { tab } => {
                    if let Some(t) = self.tabs.get_mut(tab) {
                        t.ext = ext_of(&p);
                        t.title = name_of(&p);
                        t.path = Some(p);
                    }
                    self.save_tab(tab);
                }
            }
        } else if !close {
            self.picker = Some(st);
        }
    }
}
