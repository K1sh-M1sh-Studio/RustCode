/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

use super::*;

impl App {
    pub(crate) fn open_file(&mut self, path: PathBuf) {
        let c = canon(&path);
        if let Some(i) = self.tabs.iter().position(|t| !t.readonly && t.path.as_ref().map(|p| canon(p)) == Some(c.clone())) {
            self.active = i;
            return;
        }
        if let Ok(md) = std::fs::metadata(&path) {
            if md.len() > platform::MAX_FILE_BYTES {
                self.status = self.loc.big_file_error.clone();
                return;
            }
        }
        match std::fs::read_to_string(&path) {
            Ok(text) => {
                let uid = self.next_uid;
                self.next_uid += 1;
                self.status = format!("{} {}", &self.loc.open_file, path.display());
                let readonly = !self.trusted;

                let mut tab = Tab::new(uid, Some(path.clone()), name_of(&path), text, ext_of(&path), readonly);

                if let Some(&char_idx) = self.session.cursors.get(&path.to_string_lossy().to_string()) {
                    tab.pending_cursor = Some(char_idx);
                }

                self.tabs.push(tab);
                self.active = self.tabs.len() - 1;
                self.update_suggestions();
            }
            Err(e) => self.status = format!("{} {e}", &self.loc.err_to_open),
        }
    }

        pub(crate) fn delete_entry(&mut self, path: PathBuf) {
        if !self.trusted { return; }
        let res = if path.is_dir() {
            std::fs::remove_dir_all(&path)
        } else {
            std::fs::remove_file(&path)
        };
        match res {
            Ok(_) => {
                let target = canon(&path);
                self.tabs.retain(|t| {
                    t.path.as_ref().map(|p| !canon(p).starts_with(&target)).unwrap_or(true)
                });
                if !self.tabs.is_empty() {
                    self.active = self.active.min(self.tabs.len() - 1);
                } else {
                    self.active = 0;
                }
                self.dir_cache.clear();
                self.git_dirty = true;
                self.todo_dirty = true;
            }
            Err(e) => self.status = format!("Delete Error: {e}"),
        }
    }

    pub(crate) fn duplicate_entry(&mut self, path: PathBuf) {
        if !self.trusted { return; }
        let Some(parent) = path.parent() else { return };
        let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("copy");
        let ext = path.extension().and_then(|s| s.to_str());

        let mut dst = parent.join(match ext {
            Some(e) => format!("{stem}_copy.{e}"),
            None => format!("{stem}_copy"),
        });
        let mut idx = 2;
        while dst.exists() {
            dst = parent.join(match ext {
                Some(e) => format!("{stem}_copy_{idx}.{e}"),
                None => format!("{stem}_copy_{idx}"),
            });
            idx += 1;
        }

        let res = if path.is_dir() {
            copy_dir_recursive(&path, &dst)
        } else {
            std::fs::copy(&path, &dst).map(|_| ())
        };

        match res {
            Ok(_) => {
                self.dir_cache.clear();
                self.git_dirty = true;
                self.todo_dirty = true;
            }
            Err(e) => self.status = format!("Copy Error: {e}"),
        }
    }

    pub(crate) fn rename_entry(&mut self, old_path: PathBuf, new_name: &str) {
        if !self.trusted { return; }
        let new_name = new_name.trim();
        if new_name.is_empty() || new_name.contains('/') || new_name.contains('\\') || new_name == ".." {
            self.status = self.loc.uncorrect_name.clone();
            return;
        }
        let Some(parent) = old_path.parent() else { return };
        let new_path = parent.join(new_name);
        if new_path.exists() {
            self.status = self.loc.name_already.clone();
            return;
        }

        let old_canon = canon(&old_path);
        match std::fs::rename(&old_path, &new_path) {
            Ok(_) => {
                for tab in &mut self.tabs {
                    if let Some(p) = &tab.path {
                        let c = canon(p);
                        if c == old_canon {
                            tab.path = Some(new_path.clone());
                            tab.title = name_of(&new_path);
                            tab.ext = ext_of(&new_path);
                        } else if let Ok(rel) = c.strip_prefix(&old_canon) {
                            tab.path = Some(new_path.join(rel));
                        }
                    }
                }
                self.dir_cache.clear();
                self.git_dirty = true;
                self.todo_dirty = true;
                self.update_suggestions();
            }
            Err(e) => self.status = format!("Rename Error: {e}"),
        }
    }

    pub(crate) fn open_virtual(&mut self, title: String, text: String, ext: String) {
        if let Some(i) = self.tabs.iter().position(|t| t.readonly && t.title == title) {
            let t = &mut self.tabs[i];
            t.text = text;
            t.gkey = 0;
            self.active = i;
            return;
        }
        let uid = self.next_uid;
        self.next_uid += 1;
        self.tabs.push(Tab::new(uid, None, title, text, ext, true));
        self.active = self.tabs.len() - 1;
    }

    pub(crate) fn save_all_tabs(&mut self) {
        for i in 0..self.tabs.len() {
            if self.tabs[i].dirty && !self.tabs[i].readonly {
                self.save_tab(i);
            }
        }
        self.status = self.loc.save_all.clone();
    }

    pub(crate) fn save_tab(&mut self, idx: usize) {
        if !self.trusted {
            self.status = self.loc.cannot_be_save.clone();
            return;
        }
        let Some(tab) = self.tabs.get_mut(idx) else { return };
        if tab.readonly || tab.history.is_some() {
            return;
        }
        if tab.path.is_none() {
            #[cfg(not(target_os = "android"))]
            {
                match rfd::FileDialog::new().save_file() {
                    Some(p) => {
                        tab.ext = ext_of(&p);
                        tab.title = name_of(&p);
                        tab.path = Some(p);
                    }
                    None => return,
                }
            }

            #[cfg(target_os = "android")]
            {
                self.pick_save_file(idx);
                return;
            }
        }
        if self.eff.trim_trailing_whitespace {
            tab.text = trim_ws(&tab.text);
        }
        let p = tab.path.clone().unwrap();
        match std::fs::write(&p, &tab.text) {
            Ok(_) => {
                tab.dirty = false;
                self.status = format!("{} {}", &self.loc.save, p.display());
                self.git_dirty = true;
                self.todo_dirty = true;
                self.update_suggestions();
            }
            Err(e) => self.status = format!("{} {e}", &self.loc.err_save),
        }
    }

    pub(crate) fn close_tab(&mut self, i: usize) {
        if i >= self.tabs.len() { return; }
        self.tabs.remove(i);
        if self.tabs.is_empty() {
            self.active = 0;
        } else {
            if i < self.active { self.active -= 1; }
            self.active = self.active.min(self.tabs.len() - 1);
        }
    }

    pub(crate) fn request_close(&mut self, i: usize) {
        match self.tabs.get(i) {
            Some(t) if t.dirty && !t.readonly => self.confirm_close = Some(i),
            Some(_) => self.close_tab(i),
            None => {}
        }
    }

    pub(crate) fn autosave(&mut self) {
        if !self.eff.auto_save || !self.trusted { return; }

        let idxs: Vec<usize> = self.tabs.iter().enumerate()
            .filter(|(_, t)| t.dirty && !t.readonly && t.path.is_some() && t.last_edit.elapsed() > Duration::from_millis(1200))
            .map(|(i, _)| i).collect();

        for i in idxs {
            let tab = &mut self.tabs[i];
            let Some(path) = &tab.path else { continue };
            let path = path.clone();
            let text = tab.text.clone();
            let uid = tab.uid;
            let tx = self.tx.clone();

            tab.dirty = false;

            thread::spawn(move || {
                let res = std::fs::write(&path, text).map_err(|e| e.to_string());
                let _ = tx.send(Msg::AutosaveDone { uid, result: res });
            });
        }
    }

    pub(crate) fn create_entry(&mut self, dir: PathBuf, is_dir: bool, name: &str) {
        if !self.trusted {
            self.status = self.loc.err_create_a_file.clone();
            return;
        }
        let name = name.trim();
        if name.is_empty() || Path::new(name).is_absolute() || name.contains("..") {
            self.status = self.loc.uncorrect_name.clone();
            return;
        }
        let p = dir.join(name);
        let res = if is_dir {
            std::fs::create_dir_all(&p)
        } else {
            p.parent().map(std::fs::create_dir_all).transpose()
                .and_then(|_| std::fs::OpenOptions::new().write(true).create_new(true).open(&p).map(|_| ()))
        };
        match res {
            Ok(_) => {
                self.dir_cache.clear();
                self.git_dirty = true;
                self.todo_dirty = true;
                self.update_suggestions();
                if !is_dir { self.open_file(p); }
            }
            Err(e) => self.status = format!("{} {e}", &self.loc.err_to_create),
        }
    }
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dst)?;
    for entry in std::fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        if ty.is_dir() {
            copy_dir_recursive(&entry.path(), &dst.join(entry.file_name()))?;
        } else {
            std::fs::copy(entry.path(), dst.join(entry.file_name()))?;
        }
    }
    Ok(())
}
