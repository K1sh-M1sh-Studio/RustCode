/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

use super::*;

impl App {
    pub(crate) fn set_git(&mut self, s: git::Status) {
        self.badges.clear();
        if let (git::Status::Repo(st), Some(root)) = (&s, &self.root) {
            for f in &st.files {
                let Some(rel) = f.path.strip_prefix(st.prefix.as_str()) else { continue };
                let p = root.join(rel.trim_end_matches('/'));
                let mut a = p.parent();
                while let Some(d) = a {
                    if d == root.as_path() { break; }
                    self.badges.entry(d.to_path_buf()).or_insert('•');
                    a = d.parent();
                }
                self.badges.insert(p, badge_char(f));
            }
        }
        self.git = Some(s);
    }

    pub(crate) fn poll_git(&mut self, ctx: &egui::Context) {
        if !self.trusted || self.git_busy { return; }
        let Some(root) = self.root.clone() else { return };
        let mult = if matches!(self.git, Some(git::Status::Repo(_))) { 1 } else { 5 };
        let due = self.last_poll.elapsed() >= Duration::from_secs(self.eff.git_poll_secs.max(1) * mult);
        let focused = ctx.input(|i| i.viewport().focused.unwrap_or(true));
        if !(self.git_dirty || (due && focused)) { return; }
        self.git_busy = true;
        self.git_dirty = false;
        self.last_poll = Instant::now();
        self.bg(ctx, move |tx| {
            let _ = tx.send(Msg::Status(git::status(&root)));
        });
    }

    pub(crate) fn run_git_act(&mut self, ctx: &egui::Context, a: GitAct) {
        let Some(root) = self.root.clone() else { return };
        match a {
            GitAct::Refresh => self.git_dirty = true,
            GitAct::OpenFile(p) => self.open_file(p),
            GitAct::Discard(f, top) => self.confirm_discard = Some((f, top)),
            GitAct::Push { top, branch, set_upstream, force } => {
                self.git_busy = true;
                self.push_failed = None;
                let label = String::from(if force { "push --force-with-lease" } else { "push" });
                self.active_task_title = format!("Git: {label}");
                self.task_done_at = None;
                self.bg(ctx, move |tx| {
                    let mut args: Vec<&str> = vec!["push"];
                    if set_upstream {
                        args.extend(["-u", "origin", branch.as_str()]);
                    }
                    if force {
                        args.push("--force-with-lease");
                    }
                    let r = git::run(&top, &args);
                    if let (Err(e), false) = (&r, force) {
                        let _ = tx.send(Msg::PushFailed(PushFail {
                            top: top.clone(),
                            branch: branch.clone(),
                            set_upstream,
                            error: e.trim().to_string(),
                        }));
                    }
                    let _ = tx.send(Msg::GitDone { label, result: r });
                    let _ = tx.send(Msg::Status(git::status(&root)));
                });
            }
            GitAct::Op { label, args, top } => {
                self.git_busy = true;
                self.active_task_title = format!("Git: {label}");
                self.task_done_at = None;
                self.bg(ctx, move |tx| {
                    let a: Vec<&str> = args.iter().map(String::as_str).collect();
                    let r = git::run(&top, &a);
                    let _ = tx.send(Msg::GitDone { label, result: r });
                    let _ = tx.send(Msg::Status(git::status(&root)));
                });
            }
            GitAct::Diff { title, top, path, staged } => {
                self.bg(ctx, move |tx| {
                    let mut a = vec!["diff"];
                    if staged { a.push("--cached"); }
                    a.push("--"); a.push(&path);
                    let text = git::run(&top, &a).unwrap_or_else(|e| e);
                    let text = if text.trim().is_empty() { "(no changes)".to_string() } else { text };
                    let _ = tx.send(Msg::OpenText { title, text, ext: "diff".into() });
                });
            }
            GitAct::Details { top } => self.open_git_history(top),
            GitAct::Log { top } => {
                self.bg(ctx, move |tx| {
                    let text = git::run(&top, &["log", "--oneline", "--decorate", "-n", "80"]).unwrap_or_else(|e| e);
                    let _ = tx.send(Msg::OpenText { title: "git log".into(), text, ext: "txt".into() });
                });
            }
        }
    }
}
