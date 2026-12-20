/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

//! Movable panels: a sidebar tab can be dragged out into a floating window and docked back.
//! The layout (open panels, window positions and sizes) is saved between runs.

use super::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct PanelLayout {
    pub(crate) floating: bool,
    pub(crate) open: bool,
    pub(crate) pos: [f32; 2],
    pub(crate) size: [f32; 2],
}

impl Default for PanelLayout {
    fn default() -> Self {
        Self { floating: false, open: true, pos: [140.0, 110.0], size: [320.0, 440.0] }
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct LayoutData {
    pub(crate) show_side: bool,
    pub(crate) side: Side,
    pub(crate) side_width: f32,
    pub(crate) show_terminal: bool,
    pub(crate) terminal_height: f32,
    pub(crate) output_height: f32,
    pub(crate) show_output: bool,
    pub(crate) terminal_count: usize,
    pub(crate) terminal_active: usize,
    pub(crate) panels: [PanelLayout; 3],
}

impl Default for LayoutData {
    fn default() -> Self {
        Self {
            show_side: true,
            side: Side::Explorer,
            side_width: 270.0,
            show_terminal: false,
            terminal_height: 260.0,
            output_height: 150.0,
            show_output: false,
            terminal_count: 1,
            terminal_active: 0,
            panels: [PanelLayout::default(); 3],
        }
    }
}

impl LayoutData {
    fn path() -> PathBuf {
        settings::config_dir().join("layout.json")
    }

    pub(crate) fn load() -> Self {
        let mut l: Self = settings::load_json(&Self::path());
        l.sanitize();
        l
    }

    pub(crate) fn save(&self) {
        settings::save_json(&Self::path(), self);
    }

    fn sanitize(&mut self) {
        let d = Self::default();
        let ok = |v: f32, lo: f32, hi: f32| v.is_finite() && v >= lo && v <= hi;
        if !ok(self.side_width, 120.0, 2000.0) { self.side_width = d.side_width; }
        if !ok(self.terminal_height, 60.0, 3000.0) { self.terminal_height = d.terminal_height; }
        if !ok(self.output_height, 60.0, 3000.0) { self.output_height = d.output_height; }
        self.terminal_count = self.terminal_count.clamp(1, 8);
        self.terminal_active = self.terminal_active.min(self.terminal_count - 1);
        for (p, dp) in self.panels.iter_mut().zip(d.panels.iter()) {
            if !ok(p.pos[0], 0.0, 8000.0) || !ok(p.pos[1], 0.0, 8000.0) { p.pos = dp.pos; }
            if !ok(p.size[0], 120.0, 4000.0) || !ok(p.size[1], 80.0, 4000.0) { p.size = dp.size; }
        }
    }
}

impl App {
    pub(crate) fn panel_floating(&self, k: Side) -> bool {
        !self.compact && self.layout.panels[k.idx()].floating
    }

    pub(crate) fn panel_title(&self, k: Side) -> String {
        match k {
            Side::Explorer => self.loc.file.clone(),
            Side::Git => {
                let n = match &self.git {
                    Some(git::Status::Repo(s)) => s.files.len(),
                    _ => 0,
                };
                if n > 0 { format!("Git ({n})") } else { "Git".to_string() }
            }
            Side::Todo => {
                if self.todos.is_empty() {
                    self.loc.todo_title.clone()
                } else {
                    format!("{} ({})", self.loc.todo_title, self.todos.len())
                }
            }
        }
    }

    pub(crate) fn docked_panels(&self) -> Vec<Side> {
        Side::ALL.into_iter().filter(|k| !self.panel_floating(*k)).collect()
    }

    /// Shows a panel: a floating one is opened and raised, a docked one is selected in the sidebar.
    pub(crate) fn show_panel(&mut self, k: Side) {
        if self.panel_floating(k) {
            self.layout.panels[k.idx()].open = true;
            self.raise_panel = Some(k);
        } else {
            self.show_side = true;
            self.side = k;
        }
    }

    pub(crate) fn float_panel(&mut self, k: Side, at: Option<egui::Pos2>) {
        let p = &mut self.layout.panels[k.idx()];
        p.floating = true;
        p.open = true;
        let pos = match at {
            Some(pos) => pos,
            None => egui::pos2(p.pos[0], p.pos[1]),
        };
        p.pos = [pos.x, pos.y];
        self.place_panel[k.idx()] = Some(pos);
        self.raise_panel = Some(k);
    }

    pub(crate) fn dock_panel(&mut self, k: Side) {
        self.layout.panels[k.idx()].floating = false;
        self.show_side = true;
        self.side = k;
    }

    /// Sidebar tab strip. A tab can be dragged out of the sidebar (or detached from its context menu).
    pub(crate) fn panel_tabs(&mut self, ui: &mut egui::Ui, docked: &[Side]) {
        let side_rect = ui.max_rect().expand(10.0);
        let text_col = ui.visuals().text_color();
        let fill = ui.visuals().widgets.active.bg_fill;
        let mut detach: Option<(Side, Option<egui::Pos2>)> = None;
        ui.horizontal(|ui| {
            for &k in docked {
                let label = self.panel_title(k);
                let selected = self.side == k;

                let galley = ui.painter().layout_no_wrap(
                    label.clone(),
                    egui::TextStyle::Button.resolve(ui.style()),
                    if selected {
                        ui.visuals().strong_text_color()
                    } else {
                        ui.visuals().text_color()
                    },
                );
                let pad = ui.spacing().button_padding;
                let desired_size = galley.size() + pad * 2.0;
                let (rect, d) = ui.allocate_exact_size(desired_size, Sense::click_and_drag());

                if ui.is_rect_visible(rect) {
                    let visuals = ui.style().interact_selectable(&d, selected);
                    if selected || d.hovered() || d.highlighted() {
                        ui.painter().rect(
                            rect,
                            visuals.corner_radius,
                            visuals.bg_fill,
                            visuals.bg_stroke,
                            egui::StrokeKind::Inside,
                        );
                    }
                    ui.painter().galley(rect.min + pad, galley, visuals.text_color());
                }

                if d.clicked() {
                    self.side = k;
                }

                if !self.compact {
                    let primary_down = ui.input(|i| i.pointer.primary_down());

                    if d.dragged_by(egui::PointerButton::Primary) {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
                        if let Some(p) = ui.ctx().pointer_latest_pos() {
                            let painter = ui.ctx().layer_painter(egui::LayerId::new(
                                egui::Order::Tooltip,
                                egui::Id::new("panel_ghost"),
                            ));
                            let ghost = painter.layout_no_wrap(label.clone(), FontId::proportional(13.0), text_col);
                            let ghost_rect = egui::Rect::from_min_size(p + vec2(12.0, 8.0), ghost.size()).expand(5.0);
                            painter.rect_filled(ghost_rect, 4.0, fill);
                            painter.galley(ghost_rect.min + vec2(5.0, 5.0), ghost, text_col);
                        }
                    }

                    if d.drag_stopped_by(egui::PointerButton::Primary) && !primary_down {
                        if let Some(p) = ui.ctx().pointer_latest_pos() {
                            if !side_rect.contains(p) {
                                detach = Some((k, Some(p - vec2(30.0, 12.0))));
                            }
                        }
                    }

                    d.context_menu(|ui| {
                        if ui.button(&self.loc.detach_panel).clicked() {
                            detach = Some((k, Some(side_rect.right_top() + vec2(24.0, 40.0))));
                            ui.close_menu();
                        }
                    });
                }
            }
        });
        if let Some((k, at)) = detach {
            self.float_panel(k, at);
        }
    }

    pub(crate) fn ui_floating_panels(&mut self, ctx: &egui::Context) {
        if self.compact {
            return;
        }
        for k in Side::ALL {
            let st = self.layout.panels[k.idx()];
            if !st.floating || !st.open {
                continue;
            }
            let id = egui::Id::new(("float_panel", k.idx()));
            let mut open = true;
            let mut dock = false;

            let mut win = egui::Window::new(self.panel_title(k))
                .id(id)
                .open(&mut open)
                .resizable(true)
                .collapsible(false)
                .default_pos(egui::pos2(st.pos[0], st.pos[1]))
                .default_size(vec2(st.size[0], st.size[1]))
                .min_width(200.0)
                .min_height(120.0);

            if let Some(p) = self.place_panel[k.idx()].take() {
                win = win.current_pos(p);
            }
            if self.raise_panel == Some(k) {
                self.raise_panel = None;
                ctx.move_to_top(egui::LayerId::new(egui::Order::Middle, id));
            }

            let resp = win.show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if ui.small_button(&self.loc.dock_panel).clicked() {
                        dock = true;
                    }
                });
                ui.separator();
                match k {
                    Side::Explorer => self.explorer_ui(ui),
                    Side::Git => self.git_ui(ui),
                    Side::Todo => self.todo_ui(ui),
                }
                ui.min_rect().size()
            });

            if let Some(r) = resp {
                let p = &mut self.layout.panels[k.idx()];
                if r.response.dragged() {
                    p.pos = [r.response.rect.min.x, r.response.rect.min.y];
                }
                if let Some(inner_size) = r.inner {
                    if !ctx.input(|i| i.pointer.any_down()) {
                        if (inner_size.x - p.size[0]).abs() > 2.0 || (inner_size.y - p.size[1]).abs() > 2.0 {
                            p.size = [inner_size.x, inner_size.y];
                        }
                    }
                }
            }
            if !open {
                self.layout.panels[k.idx()].open = false;
            }
            if dock {
                self.dock_panel(k);
            }
        }
    }

    pub(crate) fn save_session(&mut self) {
        self.session.root = self.root.clone();
        self.session.tabs = self.tabs.iter().filter_map(|t| t.path.clone()).collect();
        self.session.active = self.tabs.iter().take(self.active).filter(|t| t.path.is_some()).count();
        self.session.save();
    }

    /// Writes the layout to disk when it changed (at most about once per second).
    pub(crate) fn sync_layout(&mut self, force: bool) {
        if self.compact || self.loading.is_some() {
            return;
        }
        let mut snap = self.layout.clone();
        snap.show_side = self.show_side;
        snap.side = self.side;
        snap.show_terminal = self.show_terminal;
        snap.show_output = self.show_output;
        if self.trusted && !self.terminals.is_empty() {
            snap.terminal_count = self.terminals.len().clamp(1, 8);
            snap.terminal_active = self.term_active.min(snap.terminal_count - 1);
        }
        if snap == self.layout_saved {
            return;
        }
        if !force && self.layout_save_at.elapsed() < Duration::from_millis(800) {
            return;
        }
        snap.save();
        self.layout_saved = snap;
        self.layout_save_at = Instant::now();
    }
}

fn output_log_path() -> PathBuf {
    settings::config_dir().join("output.log")
}

pub(crate) fn load_output_log() -> String {
    std::fs::read_to_string(output_log_path()).unwrap_or_default()
}

impl App {
    /// The output panel text survives a restart (the last ~200 KB).
    pub(crate) fn save_output_log(&self) {
        let log = &self.output_log;
        let path = output_log_path();
        if log.is_empty() {
            let _ = std::fs::remove_file(&path);
            return;
        }
        let from = if log.len() > 200_000 {
            (log.len() - 200_000..).find(|&i| log.is_char_boundary(i)).unwrap_or(log.len())
        } else {
            0
        };
        if let Some(d) = path.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let _ = std::fs::write(&path, &log[from..]);
    }
}
