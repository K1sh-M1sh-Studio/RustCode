/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

use super::*;

impl App {
    pub(crate) fn git_ui(&mut self, ui: &mut egui::Ui) {
        if !self.trusted {
            ui.label(&self.loc.git_turn_off);
            if ui.button(&self.loc.trust_folder).clicked() { self.trust_prompt = true; }
            return;
        }
        let Some(root) = self.root.clone() else {
            ui.label(&self.loc.open_a_folder);
            return;
        };
        let ctx = ui.ctx().clone();
        let mut acts: Vec<GitAct> = vec![];
        match self.git.clone() {
            None => { ui.label(&self.loc.loading); }
            Some(git::Status::NotRepo) => {
                ui.label(&self.loc.not_git_repo);
                if ui.button(&self.loc.init_repo).clicked() {
                    acts.push(GitAct::Op { label: "git init".into(), args: vec!["init".into()], top: root.clone() });
                }
            }
            Some(git::Status::Error(e)) => { ui.colored_label(Color32::LIGHT_RED, e); }
            Some(git::Status::Repo(st)) => {
                let top = st.top.clone();
                let op = |label: &str, a: &[&str]| GitAct::Op {
                    label: label.to_string(),
                    args: a.iter().map(|s| s.to_string()).collect(),
                    top: top.clone(),
                };
                ui.horizontal(|ui| {
                    egui::ComboBox::from_id_salt("branch")
                        .selected_text(format!("{} {}", &self.loc.branch, st.branch))
                        .show_ui(ui, |ui| {
                            for b in &st.branches {
                                if ui.selectable_label(*b == st.branch, b).clicked() {
                                    acts.push(op(&format!("checkout {b}"), &["checkout", b]));
                                }
                            }
                        });

                    let update_git = egui::Image::new(egui::include_image!("../../images/iconEditor/update_btn.png"))
                        .fit_to_exact_size(egui::vec2(16.0, 16.0));

                    if ui.add(egui::ImageButton::new(update_git).frame(false))
                        .on_hover_text(&self.loc.update_git_btn_hover)
                        .clicked()
                        {
                            acts.push(GitAct::Refresh);
                        }
                });
                ui.horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut self.new_branch).hint_text(&self.loc.new_branch).desired_width(110.0));
                    if ui.add_enabled(!self.new_branch.trim().is_empty(), egui::Button::new(&self.loc.create)).clicked() {
                        let n = self.new_branch.trim().to_string();
                        acts.push(op(&format!("checkout -b {n}"), &["checkout", "-b", &n]));
                        self.new_branch.clear();
                    }
                });
                ui.horizontal(|ui| {
                    if ui.button("Fetch").clicked() { acts.push(op("fetch", &["fetch", "--all", "--prune"])); }
                    if ui.button(format!("Pull {}", st.behind)).clicked() { acts.push(op("pull", &["pull"])); }
                    if ui.button(format!("Push {}", st.ahead)).clicked() {
                        acts.push(GitAct::Push {
                            top: top.clone(),
                            branch: st.branch.clone(),
                            set_upstream: st.upstream.is_empty(),
                            force: false,
                        });
                    }
                });
                ui.separator();
                ui.add(egui::TextEdit::multiline(&mut self.commit_msg).hint_text(&self.loc.commit_msg).desired_rows(3).desired_width(f32::INFINITY));
                ui.horizontal_wrapped(|ui| {
                    if ui.add_enabled(!self.commit_msg.trim().is_empty(), egui::Button::new("✔ Commit")).clicked() {
                        let m = self.commit_msg.clone();
                        acts.push(op("commit", &["commit", "-m", &m]));
                    }
                    if ui.button("Stage all").clicked() { acts.push(op("add -A", &["add", "-A"])); }
                    if ui.button(&self.loc.history).clicked() { acts.push(GitAct::Log { top: top.clone() }); }
                    if ui.button(&self.loc.git_details).clicked() { acts.push(GitAct::Details { top: top.clone() }); }
                });
                ui.separator();

                let staged: Vec<&git::GitFile> = st.files.iter().filter(|f| f.staged()).collect();
                let changes: Vec<&git::GitFile> = st.files.iter().filter(|f| f.unstaged()).collect();
                egui::ScrollArea::vertical().auto_shrink([false, false]).max_height((ui.available_height() - 90.0).max(60.0)).show(ui, |ui| {
                    egui::CollapsingHeader::new(format!("{} ({})", &self.loc.in_index, staged.len())).default_open(true).show(ui, |ui| {
                        for f in &staged {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(f.x.to_string()).color(badge_color(f.x)).monospace());
                                if ui.selectable_label(false, &f.path).clicked() {
                                    acts.push(GitAct::Diff { title: format!("Δ {} (index)", f.path), top: top.clone(), path: f.path.clone(), staged: true });
                                }
                                if ui.small_button("-").on_hover_text(&self.loc.remove_from_index).clicked() {
                                    acts.push(op("unstage", &["restore", "--staged", "--", &f.path]));
                                }
                            });
                        }
                    });
                    egui::CollapsingHeader::new(format!("{} ({})", &self.loc.changes, changes.len())).default_open(true).show(ui, |ui| {
                        for f in &changes {
                            ui.horizontal(|ui| {
                                let b = badge_char(f);
                                ui.label(RichText::new(b.to_string()).color(badge_color(b)).monospace());
                                if ui.selectable_label(false, &f.path).clicked() {
                                    if f.untracked() { acts.push(GitAct::OpenFile(top.join(&f.path))); }
                                    else { acts.push(GitAct::Diff { title: format!("Δ {}", f.path), top: top.clone(), path: f.path.clone(), staged: false }); }
                                }
                                if ui.small_button("+").on_hover_text(&self.loc.in_index).clicked() { acts.push(op("add", &["add", "--", &f.path])); }
                                if ui.small_button("<-").on_hover_text(&self.loc.cancel_changes).clicked() { acts.push(GitAct::Discard((*f).clone(), top.clone())); }
                            });
                        }
                    });
                });
                if !self.git_msg.is_empty() {
                    ui.separator();
                    egui::ScrollArea::vertical().max_height(70.0).id_salt("gitmsg").show(ui, |ui| {
                        ui.add(egui::Label::new(RichText::new(&self.git_msg).monospace().small()).selectable(true));
                    });
                }
            }
        }
        for a in acts { self.run_git_act(&ctx, a); }
    }
}
