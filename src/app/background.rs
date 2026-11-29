/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

//! Фоновые задачи и обработка сообщений из потоков.

use super::*;

impl App {
    pub(crate) fn bg<F: FnOnce(Sender<Msg>) + Send + 'static>(&self, ctx: &egui::Context, f: F) {
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        thread::spawn(move || {
            f(tx);
            ctx.request_repaint();
        });
    }

    pub(crate) fn pump(&mut self) {
        while let Ok(m) = self.rx.try_recv() {
            match m {
                Msg::Status(s) => {
                    self.git_busy = false;
                    self.set_git(s);
                }
                Msg::GitDone { label, result } => {
                    match result {
                        Ok(s) => {
                            if label == "commit" { self.commit_msg.clear(); }
                            self.git_msg = format!("✔ {label}\n{}", s.trim());
                            self.status = format!("{}", &self.loc.git_ready);
                        }
                        Err(e) => {
                            self.git_msg = format!("✖ {label}\n{}", e.trim());
                            self.status = format!("{}", &self.loc.git_error);
                        }
                    }
                }
                Msg::AutosaveDone { uid, result } => {
                    if let Err(e) = result {
                        // Если не удалось сохранить — возвращаем пометку "грязный", чтобы попробовать снова
                        if let Some(tab) = self.tabs.iter_mut().find(|t| t.uid == uid) {
                            tab.dirty = true;
                        }
                        self.status = format!("{} {e}", &self.loc.error_autosave);
                    } else {
                        self.status = format!("{}", &self.loc.save);
                    }
                }
                Msg::OpenText { title, text, ext } => self.open_virtual(title, text, ext),
                Msg::PushFailed(p) => self.push_failed = Some(p),
            }
        }
    }
}
