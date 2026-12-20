/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

//! TODO list: finds `// todo: ...` comments in the project files and jumps to them.

use super::*;

const MAX_FILES: usize = 20_000;
const MAX_ITEMS: usize = 5_000;
const MAX_FILE_BYTES: u64 = 1_000_000;

#[derive(Clone)]
pub(crate) struct TodoItem {
    pub(crate) path: PathBuf,
    pub(crate) rel: String,
    pub(crate) line: usize,
    pub(crate) text: String,
}

/// `// todo: text`, `# TODO(name): text`, `/* Todo: text */`, `-- todo: text`, `<!-- todo: text -->`.
fn parse_todo(line: &str) -> Option<String> {
    const MARKS: [&str; 5] = ["//", "/*", "#", "--", "<!--"];
    let b = line.as_bytes();
    for i in 0..b.len() {
        for m in MARKS {
            if !b[i..].starts_with(m.as_bytes()) {
                continue;
            }
            let mut j = i + m.len();
            while j < b.len() && matches!(b[j], b' ' | b'\t' | b'/' | b'!' | b'*') {
                j += 1;
            }
            if j + 4 > b.len() || !b[j..j + 4].eq_ignore_ascii_case(b"todo") {
                continue;
            }
            j += 4;
            if j < b.len() && b[j] == b'(' {
                match b[j..].iter().take(48).position(|&c| c == b')') {
                    Some(k) => j += k + 1,
                    None => continue,
                }
            }
            while j < b.len() && matches!(b[j], b' ' | b'\t') {
                j += 1;
            }
            if j >= b.len() || b[j] != b':' {
                continue;
            }
            let rest = line[j + 1..].trim();
            let rest = rest.strip_suffix("*/").or_else(|| rest.strip_suffix("-->")).unwrap_or(rest).trim();
            return Some(rest.to_string());
        }
    }
    None
}

pub(crate) fn scan_todos(root: &Path, exclude: &[String]) -> Vec<TodoItem> {
    let excluded = |name: &str| {
        exclude.iter().any(|pat| {
            if let Some(suf) = pat.strip_prefix('*') { name.ends_with(suf) } else { name == pat }
        })
    };
    let mut out: Vec<TodoItem> = vec![];
    let mut stack = vec![root.to_path_buf()];
    let mut files = 0usize;
    'walk: while let Some(dir) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if excluded(&name) {
                continue;
            }
            let Ok(ft) = e.file_type() else { continue };
            if ft.is_symlink() {
                continue;
            }
            let path = e.path();
            if ft.is_dir() {
                stack.push(path);
                continue;
            }
            files += 1;
            if files > MAX_FILES {
                break 'walk;
            }
            if e.metadata().map(|m| m.len() > MAX_FILE_BYTES).unwrap_or(true) {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(&path) else { continue };
            let rel = path.strip_prefix(root).unwrap_or(&path).to_string_lossy().replace('\\', "/");
            for (i, line) in text.lines().enumerate() {
                if line.len() > 2000 {
                    continue;
                }
                if let Some(t) = parse_todo(line) {
                    out.push(TodoItem { path: path.clone(), rel: rel.clone(), line: i + 1, text: t });
                    if out.len() >= MAX_ITEMS {
                        break 'walk;
                    }
                }
            }
        }
    }
    out.sort_by(|a, b| a.rel.cmp(&b.rel).then(a.line.cmp(&b.line)));
    out
}

impl App {
    fn todo_visible(&self) -> bool {
        if self.panel_floating(Side::Todo) {
            self.layout.panels[Side::Todo.idx()].open
        } else {
            self.show_side && self.side == Side::Todo
        }
    }

    pub(crate) fn poll_todos(&mut self, ctx: &egui::Context) {
        let Some(root) = self.root.clone() else { return };
        if self.todo_scanning {
            return;
        }
        let since = self.todo_last.elapsed();
        let due = self.todo_force
            || (self.todo_dirty && since > Duration::from_millis(1500))
            || (self.todo_visible() && since > Duration::from_secs(15));
        if !due {
            return;
        }
        self.todo_force = false;
        self.todo_dirty = false;
        self.todo_scanning = true;
        self.todo_last = Instant::now();
        let scan_id = self.todo_gen;
        let exclude = self.eff.explorer_exclude.clone();
        self.bg(ctx, move |tx| {
            let items = scan_todos(&root, &exclude);
            let _ = tx.send(Msg::Todos { scan_id, items });
        });
    }

    pub(crate) fn jump_to_line(&mut self, ctx: &egui::Context, path: PathBuf, line: usize) {
        self.open_file(path.clone());
        let want = canon(&path);
        let Some(tab) = self.tabs.get_mut(self.active) else { return };
        if tab.path.as_ref().map(|p| canon(p)) != Some(want) {
            return;
        }
        let byte_pos = if line <= 1 {
            0
        } else {
            tab.text.match_indices('\n').nth(line - 2).map(|(i, _)| i + 1).unwrap_or(tab.text.len())
        };
        let char_idx = tab.text[..byte_pos].chars().count();
        tab.pending_cursor = Some(char_idx);
        let id = egui::Id::new(("editor", tab.uid));
        self.scroll_to_char = Some(char_idx);
        ctx.memory_mut(|m| m.request_focus(id));
        ctx.request_repaint();
    }

    pub(crate) fn todo_ui(&mut self, ui: &mut egui::Ui) {
        if self.root.is_none() {
            ui.label(&self.loc.todo_need_folder);
            return;
        }
        let ctx = ui.ctx().clone();
        ui.horizontal(|ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let icon = egui::Image::new(egui::include_image!("../../images/iconEditor/update_btn.png"))
                    .fit_to_exact_size(egui::vec2(16.0, 16.0));
                if ui
                    .add(egui::ImageButton::new(icon).frame(false))
                    .on_hover_text(&self.loc.todo_refresh_hover)
                    .clicked()
                {
                    self.todo_force = true;
                }
                ui.add_sized(
                    [ui.available_width(), 22.0],
                    egui::TextEdit::singleline(&mut self.todo_filter).hint_text(&self.loc.todo_filter_hint),
                );
            });
        });
        ui.separator();

        if self.todos.is_empty() {
            ui.label(if self.todo_scanning { &self.loc.todo_scanning } else { &self.loc.todo_empty });
            return;
        }

        let filter = self.todo_filter.trim().to_lowercase();
        let mut jump: Option<(PathBuf, usize)> = None;
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            let list = &self.todos;
            let mut i = 0;
            while i < list.len() {
                let rel = &list[i].rel;
                let mut j = i;
                while j < list.len() && list[j].rel == *rel {
                    j += 1;
                }
                let group: Vec<&TodoItem> = list[i..j]
                    .iter()
                    .filter(|t| filter.is_empty() || t.text.to_lowercase().contains(&filter) || t.rel.to_lowercase().contains(&filter))
                    .collect();
                i = j;
                if group.is_empty() {
                    continue;
                }
                egui::CollapsingHeader::new(format!("{} ({})", rel, group.len()))
                    .id_salt(("todo_file", rel))
                    .default_open(true)
                    .show(ui, |ui| {
                        for t in group {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(format!("{:>4}", t.line)).monospace().weak());
                                let shown = if t.text.is_empty() { "…" } else { t.text.as_str() };
                                let r = ui
                                    .add(egui::Label::new(shown).sense(Sense::click()).wrap_mode(egui::TextWrapMode::Truncate))
                                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                                    .on_hover_text(format!("{}:{}\n{}", t.rel, t.line, shown));
                                if r.clicked() {
                                    jump = Some((t.path.clone(), t.line));
                                }
                            });
                        }
                    });
            }
        });
        if let Some((p, l)) = jump {
            self.jump_to_line(&ctx, p, l);
        }
    }
}
