/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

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
                    self.task_done_at = Some(Instant::now());
                    self.reload_git_history();
                    match result {
                        Ok(s) => {
                            if label == "commit" { self.commit_msg.clear(); }
                            let msg = s.trim();
                            self.git_msg = format!("✔ {label}\n{msg}");
                            self.output_log = format!("> git {label}\n{msg}\n");
                            self.status = self.loc.git_ready.replace("{label}", &label);
                        }
                        Err(e) => {
                            let err = e.trim();
                            self.git_msg = format!("✖ {label}\n{err}");
                            self.output_log = format!("> git {label}\n{err}\n");
                            self.status = self.loc.git_error.replace("{label}", &label);
                        }
                    }
                }
                Msg::AutosaveDone { uid, result } => {
                    if let Err(e) = result {
                        if let Some(tab) = self.tabs.iter_mut().find(|t| t.uid == uid) {
                            tab.dirty = true;
                        }
                        self.status = format!("{} {e}", &self.loc.error_autosave);
                    } else {
                        self.todo_dirty = true;
                        self.status = format!("{}", &self.loc.save);
                    }
                }
                Msg::OpenText { title, text, ext } => self.open_virtual(title, text, ext),
                Msg::PushFailed(p) => self.push_failed = Some(p),
                Msg::History { uid, result } => self.on_history(uid, result),
                Msg::CommitFiles { uid, hash, result } => self.on_commit_files(uid, hash, result),
                Msg::Update { result, manual } => self.on_update_result(result, manual),
                Msg::Search { id, hits } => self.on_search(id, hits),
                Msg::Todos { scan_id, items } => {
                    self.todo_scanning = false;
                    if scan_id == self.todo_gen {
                        self.todos = items;
                    }
                }
                Msg::RunText(s) => {
                    self.output_log.push_str(&s);
                    // Very long output would slow the panel down: keep only the tail
                    if self.output_log.len() > 4_000_000 {
                        let cut = self.output_log.len() - 3_000_000;
                        let cut = (cut..).find(|&i| self.output_log.is_char_boundary(i)).unwrap_or(cut);
                        self.output_log.drain(..cut);
                    }
                }
                Msg::RunDone { result } => {
                    self.running = false;
                    self.run_pid = None;
                    self.task_done_at = Some(Instant::now());
                    self.save_output_log();
                    self.collect_problems();
                    match result {
                        Ok(st) => {
                            let has_warnings = self.output_log.to_lowercase().contains("warning");
                            self.status = if !st.success() {
                                self.loc.unsuccessfully_start.clone()
                            } else if has_warnings {
                                self.loc.warning_start.to_string()
                            } else {
                                self.loc.successfully_start.clone()
                            };
                        }
                        Err(e) => {
                            self.output_log.push_str(&format!("{}: {}\n", &self.loc.unsuccessfully_start, e));
                            self.status = self.loc.unsuccessfully_start.clone();
                        }
                    }
                }
            }
        }
    }
}
