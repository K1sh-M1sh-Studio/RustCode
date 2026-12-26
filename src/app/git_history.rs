/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

use super::*;
use eframe::egui::epaint::CubicBezierShape;
use eframe::egui::{pos2, Rect, Stroke};

const ROW_H: f32 = 24.0;
const LANE_W: f32 = 14.0;
const PAGE: usize = 500;

const COLORS: [Color32; 8] = [
    Color32::from_rgb(66, 165, 245),
    Color32::from_rgb(239, 83, 80),
    Color32::from_rgb(102, 187, 106),
    Color32::from_rgb(255, 167, 38),
    Color32::from_rgb(171, 71, 188),
    Color32::from_rgb(38, 198, 218),
    Color32::from_rgb(236, 64, 122),
    Color32::from_rgb(212, 180, 30),
];

pub(crate) struct GitHistory {
    top: PathBuf,
    commits: Vec<git::Commit>,
    rows: Vec<git::GraphRow>,
    width: usize,
    selected: Option<String>,
    files: Option<Result<Vec<git::FileStat>, String>>,
    filter: String,
    limit: usize,
    loading: bool,
    error: Option<String>,
}

enum Act {
    Reload,
    Select(String),
    Diff { hash: String, path: String },
}

fn lane_color(i: usize) -> Color32 {
    COLORS[i % COLORS.len()]
}

fn short(hash: &str) -> &str {
    hash.get(..7).unwrap_or(hash)
}

/// Text and background color for a branch or tag label
fn ref_badge(r: &str, lane: Color32) -> (String, Color32) {
    let (head, r) = match r.strip_prefix("HEAD -> ") {
        Some(rest) => (true, rest),
        None => (false, r),
    };
    if let Some(t) = r.strip_prefix("tag: refs/tags/") {
        (format!("tag: {t}"), Color32::from_rgb(160, 120, 0))
    } else if let Some(b) = r.strip_prefix("refs/remotes/") {
        (b.to_string(), Color32::from_rgb(110, 80, 160))
    } else if let Some(b) = r.strip_prefix("refs/heads/") {
        if head {
            (format!("HEAD -> {b}"), Color32::from_rgb(46, 125, 50))
        } else {
            (b.to_string(), lane.gamma_multiply(0.7))
        }
    } else {
        (r.to_string(), Color32::from_rgb(46, 125, 50))
    }
}

fn paint_graph(p: &egui::Painter, rect: Rect, row: &git::GraphRow, bg: Color32) {
    let x = |col: usize| rect.left() + LANE_W * (col as f32 + 0.5);
    let mid = rect.center().y;
    for s in &row.segments {
        let (y0, y1) = match s.part {
            git::Part::Full => (rect.top(), rect.bottom()),
            git::Part::Top => (rect.top(), mid),
            git::Part::Bottom => (mid, rect.bottom()),
        };
        let stroke = Stroke::new(2.0_f32, lane_color(s.color));
        let (a, b) = (pos2(x(s.from), y0), pos2(x(s.to), y1));
        if s.from == s.to {
            p.line_segment([a, b], stroke);
        } else {
            let half = (y1 - y0) * 0.5;
            p.add(CubicBezierShape::from_points_stroke(
                [a, pos2(a.x, a.y + half), pos2(b.x, b.y - half), b],
                false,
                Color32::TRANSPARENT,
                stroke,
            ));
        }
    }
    let center = pos2(x(row.col), mid);
    p.circle_filled(center, 4.5, lane_color(row.color));
    p.circle_stroke(center, 4.5, Stroke::new(1.0_f32, bg));
}

impl GitHistory {
    fn list_ui(&self, ui: &mut egui::Ui, acts: &mut Vec<Act>) {
        let needle = self.filter.trim().to_lowercase();
        let shown: Vec<usize> = (0..self.commits.len())
            .filter(|&i| {
                let c = &self.commits[i];
                needle.is_empty()
                    || [&c.subject, &c.body, &c.author, &c.email, &c.hash]
                        .iter()
                        .any(|s| s.to_lowercase().contains(&needle))
                    || c.refs.iter().any(|r| r.to_lowercase().contains(&needle))
            })
            .collect();
        // Branch lines make no sense when some commits are hidden
        let graph_w = if needle.is_empty() { LANE_W * self.width.min(16) as f32 + 6.0 } else { 6.0 };

        ui.spacing_mut().item_spacing.y = 0.0;
        egui::ScrollArea::vertical()
            .id_salt("git_history_list")
            .auto_shrink([false, false])
            .show_rows(ui, ROW_H, shown.len(), |ui, range| {
                for &i in &shown[range] {
                    let c = &self.commits[i];
                    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), Sense::click());
                    let visuals = ui.visuals();
                    let p = ui.painter_at(rect);
                    let selected = self.selected.as_deref() == Some(c.hash.as_str());
                    if selected {
                        p.rect_filled(rect, 0.0, visuals.selection.bg_fill);
                    } else if resp.hovered() {
                        p.rect_filled(rect, 0.0, visuals.widgets.hovered.weak_bg_fill);
                    }
                    let text = visuals.text_color();
                    let weak = visuals.weak_text_color();
                    let font = FontId::proportional(13.0);

                    if needle.is_empty() {
                        let area = Rect::from_min_size(rect.min, vec2(graph_w, ROW_H));
                        paint_graph(&ui.painter_at(area), area, &self.rows[i], visuals.panel_fill);
                    }

                    // Author, date and hash are hidden on narrow screens
                    let wide = rect.width() > 620.0;
                    let right_w = if wide { 320.0 } else { 62.0 };
                    let right = rect.right() - right_w;
                    if wide {
                        let author = Rect::from_min_max(pos2(right, rect.top()), pos2(right + 140.0, rect.bottom()));
                        ui.painter_at(author).text(author.left_center(), Align2::LEFT_CENTER, &c.author, font.clone(), text);
                        p.text(pos2(right + 148.0, rect.center().y), Align2::LEFT_CENTER, &c.date, font.clone(), weak);
                    }
                    p.text(pos2(rect.right() - 4.0, rect.center().y), Align2::RIGHT_CENTER, short(&c.hash), FontId::monospace(12.0), weak);

                    let mut x = rect.left() + graph_w;
                    let main = ui.painter_at(Rect::from_min_max(pos2(x, rect.top()), pos2(right - 8.0, rect.bottom())));
                    for r in &c.refs {
                        let (label, fill) = ref_badge(r, lane_color(self.rows[i].color));
                        let g = main.layout_no_wrap(label, FontId::proportional(11.0), Color32::WHITE);
                        let badge = Rect::from_min_size(pos2(x, rect.center().y - 8.0), vec2(g.size().x + 10.0, 16.0));
                        main.rect_filled(badge, 4.0, fill);
                        main.galley(pos2(x + 5.0, rect.center().y - g.size().y * 0.5), g, Color32::WHITE);
                        x = badge.right() + 4.0;
                    }
                    main.text(pos2(x, rect.center().y), Align2::LEFT_CENTER, &c.subject, font, text);

                    if resp.on_hover_text(format!("{}\n{} · {}", c.subject, c.author, c.date)).clicked() {
                        acts.push(Act::Select(c.hash.clone()));
                    }
                }
            });
    }

    fn details_ui(&self, ui: &mut egui::Ui, loc: &Loc, acts: &mut Vec<Act>) {
        let Some(c) = self.selected.as_ref().and_then(|h| self.commits.iter().find(|c| &c.hash == h)) else {
            ui.label(&loc.git_select_commit);
            return;
        };
        egui::ScrollArea::vertical().id_salt("git_history_details").auto_shrink([false, false]).show(ui, |ui| {
            ui.add(egui::Label::new(RichText::new(&c.subject).strong().size(15.0)).wrap());
            if !c.body.is_empty() {
                ui.add(egui::Label::new(c.body.as_str()).wrap().selectable(true));
            }
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(&c.hash).monospace());
                if ui.small_button(&loc.ctx_copy).clicked() {
                    ui.ctx().copy_text(c.hash.clone());
                }
            });
            ui.label(format!("{}: {} <{}>", loc.git_author, c.author, c.email));
            ui.label(format!("{}: {}", loc.git_date, c.date));
            if !c.parents.is_empty() {
                ui.horizontal_wrapped(|ui| {
                    ui.label(format!("{}:", loc.git_parents));
                    for p in &c.parents {
                        if ui.link(RichText::new(short(p)).monospace()).clicked() {
                            acts.push(Act::Select(p.clone()));
                        }
                    }
                });
            }
            ui.separator();
            match &self.files {
                None => { ui.label(&loc.loading); }
                Some(Err(e)) => { ui.colored_label(Color32::LIGHT_RED, e); }
                Some(Ok(files)) => {
                    ui.label(RichText::new(format!("{} ({})", loc.git_files, files.len())).strong());
                    for f in files {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(format!("+{}", f.added)).monospace().color(Color32::from_rgb(76, 175, 80)));
                            ui.label(RichText::new(format!("-{}", f.removed)).monospace().color(Color32::from_rgb(229, 83, 80)));
                            if ui.link(&f.path).clicked() {
                                acts.push(Act::Diff { hash: c.hash.clone(), path: f.path.clone() });
                            }
                        });
                    }
                }
            }
        });
    }
}

impl App {
    pub(crate) fn open_git_history(&mut self, top: PathBuf) {
        let existing = self.tabs.iter().position(|t| t.history.is_some());
        self.active = match existing {
            Some(i) => i,
            None => {
                let uid = self.next_uid;
                self.next_uid += 1;
                let title = self.loc.git_history_title.clone();
                self.tabs.push(Tab::new(uid, None, title, String::new(), "txt".into(), true));
                self.tabs.len() - 1
            }
        };
        let tab = &mut self.tabs[self.active];
        if tab.history.as_ref().map_or(true, |h| h.top != top) {
            tab.history = Some(Box::new(GitHistory {
                top,
                commits: vec![],
                rows: vec![],
                width: 1,
                selected: None,
                files: None,
                filter: String::new(),
                limit: PAGE,
                loading: false,
                error: None,
            }));
        }
        self.reload_git_history();
    }

    pub(crate) fn reload_git_history(&mut self) {
        if !self.trusted { return; }
        let ctx = self.ctx.clone();
        let jobs: Vec<(u64, PathBuf, usize)> = self
            .tabs
            .iter_mut()
            .filter_map(|t| {
                let h = t.history.as_mut()?;
                h.loading = true;
                Some((t.uid, h.top.clone(), h.limit))
            })
            .collect();
        for (uid, top, limit) in jobs {
            self.bg(&ctx, move |tx| {
                let _ = tx.send(Msg::History { uid, result: git::history(&top, limit) });
            });
        }
    }

    pub(crate) fn on_history(&mut self, uid: u64, result: Result<Vec<git::Commit>, String>) {
        let Some(h) = self.tabs.iter_mut().find(|t| t.uid == uid).and_then(|t| t.history.as_mut()) else { return };
        h.loading = false;
        match result {
            Ok(commits) => {
                (h.rows, h.width) = git::graph(&commits);
                h.commits = commits;
                h.error = None;
            }
            Err(e) => h.error = Some(e),
        }
    }

    pub(crate) fn on_commit_files(&mut self, uid: u64, hash: String, result: Result<Vec<git::FileStat>, String>) {
        let Some(h) = self.tabs.iter_mut().find(|t| t.uid == uid).and_then(|t| t.history.as_mut()) else { return };
        // The user may have already selected another commit
        if h.selected.as_ref() == Some(&hash) {
            h.files = Some(result);
        }
    }

    pub(crate) fn history_ui(&mut self, ui: &mut egui::Ui) {
        let i = self.active;
        let uid = self.tabs[i].uid;
        let Some(mut h) = self.tabs[i].history.take() else { return };
        let mut acts = vec![];

        ui.painter().rect_filled(ui.max_rect(), 0.0, ui.visuals().panel_fill);
        if !self.trusted {
            ui.label(&self.loc.git_turn_off);
        } else {
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut h.filter).hint_text(&self.loc.search).desired_width(220.0));
                if ui.button(&self.loc.update).clicked() {
                    acts.push(Act::Reload);
                }
                if h.commits.len() >= h.limit && ui.button(&self.loc.git_load_more).clicked() {
                    h.limit += PAGE;
                    acts.push(Act::Reload);
                }
                if h.loading {
                    ui.spinner();
                }
            });
            if let Some(e) = &h.error {
                ui.colored_label(Color32::LIGHT_RED, e);
            }
            ui.separator();
            let height = ui.available_height();
            egui::TopBottomPanel::bottom(egui::Id::new(("git_details_panel", uid)))
                .resizable(true)
                .default_height(height * 0.4)
                .height_range(80.0..=(height * 0.8).max(80.0))
                .show_inside(ui, |ui| h.details_ui(ui, &self.loc, &mut acts));
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE)
                .show_inside(ui, |ui| h.list_ui(ui, &mut acts));
        }

        let top = h.top.clone();
        let mut reload = false;
        let ctx = self.ctx.clone();
        for a in acts {
            match a {
                Act::Reload => reload = true,
                Act::Select(hash) => {
                    h.selected = Some(hash.clone());
                    h.files = None;
                    let top = top.clone();
                    self.bg(&ctx, move |tx| {
                        let result = git::commit_files(&top, &hash);
                        let _ = tx.send(Msg::CommitFiles { uid, hash, result });
                    });
                }
                Act::Diff { hash, path } => {
                    let top = top.clone();
                    self.bg(&ctx, move |tx| {
                        let text = git::run(&top, &["show", "--format=", "--diff-merges=first-parent", &hash, "--", &path])
                            .unwrap_or_else(|e| e);
                        let title = format!("Δ {path} @{}", short(&hash));
                        let _ = tx.send(Msg::OpenText { title, text, ext: "diff".into() });
                    });
                }
            }
        }
        self.tabs[i].history = Some(h);
        if reload {
            self.reload_git_history();
        }
    }
}
