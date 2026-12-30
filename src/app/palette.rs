/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

//! Quick open (Ctrl+P), command palette (Ctrl+Shift+P) and project search (Ctrl+Shift+F).

use super::*;

const MAX_FILES: usize = 20_000;
const MAX_HITS: usize = 2_000;
const MAX_FILE_BYTES: u64 = 1_000_000;
const MAX_SHOWN: usize = 50;

#[derive(Clone, Copy)]
enum Cmd {
    OpenFile,
    OpenFolder,
    Save,
    SaveAll,
    Run,
    Build,
    Stop,
    Sidebar,
    Terminal,
    Output,
    Problems,
    Git,
    Todo,
    Find,
    GoToLine,
    SearchProject,
    Settings,
    About,
}

pub(crate) struct Palette {
    commands: bool,
    query: String,
    selected: usize,
    files: Arc<Vec<(String, PathBuf)>>,
}

#[derive(Default)]
pub(crate) struct Search {
    pub(crate) open: bool,
    focus: bool,
    query: String,
    running: bool,
    id: u64,
    hits: Vec<Hit>,
}

pub(crate) struct Hit {
    path: PathBuf,
    rel: String,
    line: usize,
    text: String,
}

fn walk(root: &Path, exclude: &[String]) -> Vec<(String, PathBuf)> {
    let excluded = |name: &str| {
        exclude.iter().any(|pat| match pat.strip_prefix('*') {
            Some(suffix) => name.ends_with(suffix),
            None => name == pat,
        })
    };
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for e in entries.flatten() {
            if excluded(&e.file_name().to_string_lossy()) {
                continue;
            }
            let Ok(kind) = e.file_type() else { continue };
            let path = e.path();
            if kind.is_dir() {
                stack.push(path);
            } else if kind.is_file() {
                let rel = path.strip_prefix(root).unwrap_or(&path).to_string_lossy().replace('\\', "/");
                out.push((rel, path));
                if out.len() >= MAX_FILES {
                    return out;
                }
            }
        }
    }
    out.sort();
    out
}

/// Subsequence match: every character of the query must appear in order. Higher is better.
fn fuzzy(query: &str, text: &str) -> Option<i64> {
    let text: Vec<char> = text.to_lowercase().chars().collect();
    let name_start = text.iter().rposition(|&c| c == '/').map_or(0, |i| i + 1);
    let mut score = 0i64;
    let mut pos = 0;
    let mut previous = None;
    for q in query.to_lowercase().chars().filter(|c| !c.is_whitespace()) {
        let i = pos + text[pos..].iter().position(|&c| c == q)?;
        score += 1;
        if previous.map_or(false, |p| p + 1 == i) {
            score += 5;
        }
        if i >= name_start {
            score += 3;
        }
        if i == name_start {
            score += 8;
        }
        previous = Some(i);
        pos = i + 1;
    }
    Some(score * 100 - text.len() as i64)
}

impl App {
    pub(crate) fn open_palette(&mut self, commands: bool) {
        let files = match (&self.root, commands) {
            (Some(root), false) => Arc::new(walk(root, &self.eff.explorer_exclude)),
            _ => Arc::default(),
        };
        self.palette = Some(Palette { commands, query: String::new(), selected: 0, files });
    }

    pub(crate) fn open_search(&mut self) {
        self.search.open = true;
        self.search.focus = true;
    }

    fn command_list(&self) -> Vec<(Cmd, String)> {
        let l = &self.loc;
        vec![
            (Cmd::OpenFile, l.open_file_button_an_file.clone()),
            (Cmd::OpenFolder, l.open_folder.clone()),
            (Cmd::Save, l.save_button_an_file.clone()),
            (Cmd::SaveAll, l.save_all_button.clone()),
            (Cmd::Run, l.start_btn.clone()),
            (Cmd::Build, l.compil.clone()),
            (Cmd::Stop, l.stop_run.clone()),
            (Cmd::Sidebar, l.sidebar.clone()),
            (Cmd::Terminal, l.terminal.clone()),
            (Cmd::Output, l.output.clone()),
            (Cmd::Problems, l.problems.clone()),
            (Cmd::Git, "Git".to_string()),
            (Cmd::Todo, l.todo_title.clone()),
            (Cmd::Find, l.ctx_find.clone()),
            (Cmd::GoToLine, l.ctx_go_to_line.clone()),
            (Cmd::SearchProject, l.search_project.clone()),
            (Cmd::Settings, l.btn_settings.clone()),
            (Cmd::About, l.about.clone()),
        ]
    }

    fn execute(&mut self, cmd: Cmd) {
        match cmd {
            Cmd::OpenFile => self.pick_open_file(),
            Cmd::OpenFolder => self.pick_open_folder(),
            Cmd::Save => self.save_tab(self.active),
            Cmd::SaveAll => self.save_all_tabs(),
            Cmd::Run => {
                let c = self.project.run_command.clone().unwrap_or_default();
                self.run_command(&c, false);
            }
            Cmd::Build => {
                let c = self.project.build_command.clone().unwrap_or_default();
                self.run_command(&c, true);
            }
            Cmd::Stop => self.stop_command(),
            Cmd::Sidebar => self.show_side = !self.show_side,
            Cmd::Terminal => self.show_terminal = !self.show_terminal,
            Cmd::Output => self.show_output = !self.show_output,
            Cmd::Problems => {
                self.show_output = true;
                self.show_problems = true;
            }
            Cmd::Git => self.show_panel(Side::Git),
            Cmd::Todo => self.show_panel(Side::Todo),
            Cmd::Find => {
                self.show_find = true;
                self.focus_find = true;
            }
            Cmd::GoToLine => {
                self.show_goto = true;
                self.focus_goto = true;
            }
            Cmd::SearchProject => self.open_search(),
            Cmd::Settings => self.show_settings = true,
            Cmd::About => self.show_about = true,
        }
    }

    pub(crate) fn ui_palette(&mut self, ctx: &egui::Context) {
        let Some(mut p) = self.palette.take() else { return };

        let (up, down, enter, escape) = ctx.input_mut(|i| {
            (
                i.consume_key(Modifiers::NONE, Key::ArrowUp),
                i.consume_key(Modifiers::NONE, Key::ArrowDown),
                i.consume_key(Modifiers::NONE, Key::Enter),
                i.consume_key(Modifiers::NONE, Key::Escape),
            )
        });
        if escape {
            return;
        }

        let commands = if p.commands { self.command_list() } else { Vec::new() };
        let labels: Vec<&str> = if p.commands {
            commands.iter().map(|c| c.1.as_str()).collect()
        } else {
            p.files.iter().map(|f| f.0.as_str()).collect()
        };
        let mut found: Vec<(i64, usize)> = labels
            .iter()
            .enumerate()
            .filter_map(|(i, s)| {
                if p.query.is_empty() {
                    Some((0, i))
                } else {
                    fuzzy(&p.query, s).map(|score| (score, i))
                }
            })
            .collect();
        found.sort_by_key(|&(score, i)| (-score, i));
        found.truncate(MAX_SHOWN);

        let count = found.len().max(1);
        if down {
            p.selected = (p.selected + 1) % count;
        }
        if up {
            p.selected = (p.selected + count - 1) % count;
        }
        p.selected = p.selected.min(count - 1);

        let mut chosen = None;
        let width = (ctx.screen_rect().width() - 32.0).min(560.0);
        egui::Window::new("palette")
            .title_bar(false)
            .resizable(false)
            .anchor(Align2::CENTER_TOP, vec2(0.0, 48.0))
            .show(ctx, |ui| {
                ui.set_width(width);
                let hint = if p.commands { &self.loc.palette_commands_hint } else { &self.loc.palette_files_hint };
                let edit = ui.add(egui::TextEdit::singleline(&mut p.query).hint_text(hint).desired_width(width));
                if edit.changed() {
                    p.selected = 0;
                }
                edit.request_focus();
                egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                    for (row, &(_, i)) in found.iter().enumerate() {
                        let r = ui.selectable_label(row == p.selected, labels[i]);
                        if row == p.selected && (up || down) {
                            r.scroll_to_me(None);
                        }
                        if r.clicked() {
                            chosen = Some(i);
                        }
                    }
                });
            });

        if enter {
            chosen = found.get(p.selected).map(|f| f.1);
        }
        match chosen {
            Some(i) if p.commands => self.execute(commands[i].0),
            Some(i) => {
                let path = p.files[i].1.clone();
                self.open_file(path);
            }
            None => {
                drop(labels);
                self.palette = Some(p);
            }
        }
    }

    fn start_search(&mut self, ctx: &egui::Context) {
        let Some(root) = self.root.clone() else { return };
        let needle = self.search.query.to_lowercase();
        if needle.is_empty() {
            return;
        }
        self.search.id += 1;
        self.search.running = true;
        self.search.hits.clear();
        let id = self.search.id;
        let exclude = self.eff.explorer_exclude.clone();
        self.bg(ctx, move |tx| {
            let mut hits = Vec::new();
            'files: for (rel, path) in walk(&root, &exclude) {
                if std::fs::metadata(&path).map_or(true, |m| m.len() > MAX_FILE_BYTES) {
                    continue;
                }
                let Ok(text) = std::fs::read_to_string(&path) else { continue };
                for (i, line) in text.lines().enumerate() {
                    if line.to_lowercase().contains(&needle) {
                        let text = line.trim().chars().take(200).collect();
                        hits.push(Hit { path: path.clone(), rel: rel.clone(), line: i + 1, text });
                        if hits.len() >= MAX_HITS {
                            break 'files;
                        }
                    }
                }
            }
            let _ = tx.send(Msg::Search { id, hits });
        });
    }

    pub(crate) fn on_search(&mut self, id: u64, hits: Vec<Hit>) {
        if id == self.search.id {
            self.search.running = false;
            self.search.hits = hits;
        }
    }

    pub(crate) fn reset_search(&mut self) {
        self.search.id += 1;
        self.search.running = false;
        self.search.hits.clear();
    }

    pub(crate) fn ui_search(&mut self, ctx: &egui::Context) {
        if !self.search.open {
            return;
        }
        let mut open = true;
        let mut start = false;
        let mut jump = None;
        egui::Window::new(&self.loc.search_project)
            .id(egui::Id::new("project_search"))
            .open(&mut open)
            .default_width((ctx.screen_rect().width() - 32.0).min(620.0))
            .default_height(380.0)
            .show(ctx, |ui| {
                if self.root.is_none() {
                    ui.label(&self.loc.folder_not_open);
                    return;
                }
                let edit = ui.add(egui::TextEdit::singleline(&mut self.search.query).desired_width(f32::INFINITY));
                if self.search.focus {
                    edit.request_focus();
                    self.search.focus = false;
                }
                start = edit.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                if self.search.running {
                    ui.spinner();
                } else {
                    ui.label(format!("{}{}", self.search.hits.len(), if self.search.hits.len() >= MAX_HITS { "+" } else { "" }));
                }
                let row = ui.text_style_height(&egui::TextStyle::Body);
                let hits = &self.search.hits;
                egui::ScrollArea::vertical().auto_shrink([false, false]).show_rows(ui, row, hits.len(), |ui, range| {
                    for h in &hits[range] {
                        let text = format!("{}:{}  {}", h.rel, h.line, h.text);
                        let label = egui::Label::new(text).sense(Sense::click()).wrap_mode(egui::TextWrapMode::Truncate);
                        if ui.add(label).clicked() {
                            jump = Some((h.path.clone(), h.line));
                        }
                    }
                });
            });
        self.search.open = open;
        if start {
            self.start_search(ctx);
        }
        if let Some((path, line)) = jump {
            self.jump_to_line(ctx, path, line);
        }
    }
}
