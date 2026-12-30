/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

mod background;
mod commands;
mod dialogs;
mod editor_view;
mod explorer;
mod fs_picker;
mod files;
mod git_history;
mod git_ops;
mod git_panel;
mod launch;
mod layout;
mod menu;
mod palette;
mod panels;
mod problems;
mod settings_dialog;
mod shortcuts;
mod terminal_panel;
mod todo;
mod updates;
mod startup;
mod vs_style;
mod workspace;

use panels::LayoutData;
use todo::TodoItem;
use updates::UpdateInfo;
use crate::editor::Autocomplete;
use crate::i18n::{Language, Loc};
use crate::settings::{ProjectSettings, SessionData, Settings, TrustStore};
use crate::util::*;
use crate::{git, highlight, platform, settings, terminal};
use eframe::egui::text::{CCursor, CCursorRange, LayoutJob};
use std::collections::hash_map::DefaultHasher;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};
use syntect::highlighting::{Theme, ThemeSet};
use syntect::parsing::SyntaxSet;
use eframe::egui::{
    self, vec2, Align, Align2, Color32, FontId, Key, Layout, Modifiers, RichText, Sense, TextFormat,
};

pub(crate) struct Tab {
    uid: u64,
    history: Option<Box<git_history::GitHistory>>,
    path: Option<PathBuf>,
    title: String,
    text: String,
    ext: String,
    dirty: bool,
    readonly: bool,
    last_edit: Instant,
    hl: highlight::HlCache,
    gkey: u64,
    galley: Option<Arc<egui::Galley>>,
    pending_cursor: Option<usize>,
    pending_scroll: Option<egui::Vec2>,
}

impl Tab {
    fn new(uid: u64, path: Option<PathBuf>, title: String, text: String, ext: String, readonly: bool) -> Self {
        Self {
            uid,
            history: None,
            path,
            title,
            text,
            ext,
            dirty: false,
            readonly,
            last_edit: Instant::now(),
            hl: Default::default(),
            gkey: 0,
            galley: None,
            pending_cursor: None,
            pending_scroll: None,
        }
    }
}

#[derive(Clone)]
pub(crate) struct PushFail {
    top: PathBuf,
    branch: String,
    set_upstream: bool,
    error: String,
}

pub(crate) enum Msg {
    Status(git::Status),
    GitDone { label: String, result: Result<String, String> },
    OpenText { title: String, text: String, ext: String },
    AutosaveDone { uid: u64, result: Result<(), String> },
    PushFailed(PushFail),
    History { uid: u64, result: Result<Vec<git::Commit>, String> },
    CommitFiles { uid: u64, hash: String, result: Result<Vec<git::FileStat>, String> },
    RunText(String),
    RunDone { result: Result<std::process::ExitStatus, String> },
    Todos { scan_id: u64, items: Vec<TodoItem> },
    Search { id: u64, hits: Vec<palette::Hit> },
    Update { result: Result<Option<UpdateInfo>, String>, manual: bool },
}

#[derive(Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) enum Side {
    Explorer,
    Git,
    Todo,
}

impl Side {
    pub(crate) const ALL: [Side; 3] = [Side::Explorer, Side::Git, Side::Todo];

    pub(crate) fn idx(self) -> usize {
        self as usize
    }
}

pub(crate) struct Entry {
    path: PathBuf,
    name: String,
    is_dir: bool,
}

pub(crate) enum TreeAct {
    None,
    Open(PathBuf),
    Edit(PathBuf),
    Run(PathBuf),
    New { dir: PathBuf, is_dir: bool },
    Delete(PathBuf),
    Duplicate(PathBuf),
    StartRename(PathBuf),
}

pub(crate) enum GitAct {
    Push { top: PathBuf, branch: String, set_upstream: bool, force: bool },
    Op { label: String, args: Vec<String>, top: PathBuf },
    Diff { title: String, top: PathBuf, path: String, staged: bool },
    Log { top: PathBuf },
    Details { top: PathBuf },
    OpenFile(PathBuf),
    Discard(git::GitFile, PathBuf),
    Refresh,
}

pub(crate) struct App {
    user: Settings,
    project: ProjectSettings,
    eff: Settings,
    loc: Loc,
    trust: TrustStore,
    trusted: bool,
    trust_prompt: bool,
    trust_parent: bool,
    show_settings: bool,
    settings_tab: u8,
    applied_theme: String,
    dark: bool,

    root: Option<PathBuf>,
    launch_prompt: Option<launch::LaunchPrompt>,
    tabs: Vec<Tab>,
    active: usize,
    next_uid: u64,
    confirm_close: Option<usize>,
    confirm_exit: bool,
    new_entry: Option<(PathBuf, bool, String)>,
    status: String,

    ss: SyntaxSet,
    themes: ThemeSet,

    show_side: bool,
    side: Side,
    dir_cache: HashMap<PathBuf, (Instant, Arc<Vec<Entry>>)>,

    git: Option<git::Status>,
    git_busy: bool,
    git_dirty: bool,
    last_poll: Instant,
    badges: HashMap<PathBuf, char>,
    git_msg: String,
    commit_msg: String,
    new_branch: String,
    confirm_discard: Option<(git::GitFile, PathBuf)>,
    push_failed: Option<PushFail>,

    show_terminal: bool,
    terminals: Vec<terminal::Terminal>,
    term_active: usize,
    term_error: Option<String>,
    term_focused: bool,
    want_new_term: bool,
    term_counter: usize,

    show_about: bool,
    show_github: bool,
    show_issues: bool,
    show_plugins: bool,
    show_output: bool,
    show_known_bugs: bool,
    output_log: String,

    all_suggestions: Vec<String>,
    autocomplete: Autocomplete,
    pending_undo: Option<bool>,
    ime_composing: bool,

    loading: Option<startup::Loading>,
    startup_arg: Option<PathBuf>,
    compact: bool,
    small_screen_dismissed: bool,
    last_tab_state: (usize, usize),
    picker: Option<fs_picker::FsPicker>,

    show_find: bool,
    focus_find: bool,
    find_text: String,
    replace_text: String,
    show_goto: bool,
    focus_goto: bool,
    goto_line: usize,
    scroll_to_char: Option<usize>,

    session: SessionData,
    restoring_cursors: bool,

    tx: Sender<Msg>,
    ctx: egui::Context,
    running: bool,
    run_pid: Option<u32>,
    rx: Receiver<Msg>,

    pub(crate) show_task_window: bool,
    pub(crate) active_task_title: String,
    pub(crate) task_done_at: Option<Instant>,

    pub(crate) confirm_delete: Option<PathBuf>,
    pub(crate) rename_entry: Option<(PathBuf, String)>,

    md_cache: egui_commonmark::CommonMarkCache,

    problems: Vec<problems::Problem>,
    show_problems: bool,
    problems_file_only: bool,
    palette: Option<palette::Palette>,
    search: palette::Search,

    layout: LayoutData,
    layout_saved: LayoutData,
    layout_save_at: Instant,
    place_panel: [Option<egui::Pos2>; 3],
    raise_panel: Option<Side>,

    todos: Vec<TodoItem>,
    todo_filter: String,
    todo_dirty: bool,
    todo_force: bool,
    todo_scanning: bool,
    todo_last: Instant,
    todo_gen: u64,

    update: Option<UpdateInfo>,
    update_checking: bool,
    update_started: bool,
    restore_terms: Option<(usize, usize)>,
}

impl App {
    pub(crate) fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let user: Settings = settings::load_json(&settings::user_settings_path());
        let loc = Loc::load(user.language);
        egui_extras::install_image_loaders(&cc.egui_ctx);
        crate::fonts::install(&cc.egui_ctx, user.language == Language::Zh);

        #[cfg(debug_assertions)]
        cc.egui_ctx.all_styles_mut(|s| s.debug.show_unaligned = false);

        let (tx, rx) = channel();
        let layout = LayoutData::load();
        let (l_side_shown, l_side, l_term) = (layout.show_side, layout.side, layout.show_terminal);
        let l_out = layout.show_output;
        let l_terms = (layout.terminal_count, layout.terminal_active);
        let app = Self {
            eff: user.clone(),
            status: loc.ready.clone(),
            loc,
            user,
            project: ProjectSettings::default(),
            trust: TrustStore::load(),
            trusted: false,
            trust_prompt: false,
            trust_parent: false,
            show_settings: false,
            settings_tab: 0,
            applied_theme: String::new(),
            dark: true,
            root: None,
            launch_prompt: None,
            tabs: vec![],
            active: 0,
            next_uid: 1,
            confirm_close: None,
            confirm_exit: false,
            new_entry: None,
            ss: SyntaxSet::default(),
            themes: ThemeSet::default(),
            show_side: !platform::IS_ANDROID && l_side_shown,
            side: l_side,
            dir_cache: HashMap::new(),
            git: None,
            git_busy: false,
            git_dirty: true,
            last_poll: Instant::now(),
            badges: HashMap::new(),
            git_msg: String::new(),
            commit_msg: String::new(),
            new_branch: String::new(),
            confirm_discard: None,
            push_failed: None,
            show_terminal: !platform::IS_ANDROID && l_term,
            terminals: vec![],
            term_active: 0,
            term_error: None,
            term_focused: false,
            want_new_term: false,
            term_counter: 0,

            show_task_window: false,
            active_task_title: String::new(),
            task_done_at: None,

            show_about: false,
            show_github: false,
            show_issues: false,
            show_plugins: false,
            show_output: !platform::IS_ANDROID && l_out,
            show_known_bugs: false,
            output_log: panels::load_output_log(),

            confirm_delete: None, rename_entry: None,

            all_suggestions: Vec::new(),
            autocomplete: Autocomplete::default(),
            pending_undo: None,
            ime_composing: false,
            loading: Some(startup::start_loading(&cc.egui_ctx)),
            startup_arg: None,
            compact: false,
            small_screen_dismissed: false,
            last_tab_state: (0, 0),
            picker: None,

            show_find: false,
            focus_find: false,
            find_text: String::new(),
            replace_text: String::new(),
            show_goto: false,
            focus_goto: false,
            goto_line: 1,
            scroll_to_char: None,

            session: SessionData::load(),
            restoring_cursors: true,
            tx,
            ctx: cc.egui_ctx.clone(),
            running: false,
            run_pid: None,
            rx,
            md_cache: egui_commonmark::CommonMarkCache::default(),

            problems: Vec::new(),
            show_problems: false,
            problems_file_only: false,
            palette: None,
            search: Default::default(),

            layout_saved: layout.clone(),
            layout,
            layout_save_at: Instant::now(),
            place_panel: [None; 3],
            raise_panel: None,

            todos: Vec::new(),
            todo_filter: String::new(),
            todo_dirty: true,
            todo_force: false,
            todo_scanning: false,
            todo_last: Instant::now(),
            todo_gen: 0,

            update: None,
            update_checking: false,
            update_started: false,
            restore_terms: Some(l_terms),
        };

        app
    }
}

impl eframe::App for App {
    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw_input: &mut egui::RawInput) {
        if !cfg!(target_os = "linux") {
            return;
        }
        for ev in raw_input.events.iter_mut() {
            match ev {
                egui::Event::Ime(egui::ImeEvent::Preedit(s)) => {
                    self.ime_composing = !s.is_empty();
                }
                egui::Event::Ime(egui::ImeEvent::Commit(s)) => {
                    if !self.ime_composing && s != "\n" && s != "\r" {
                        let text = std::mem::take(s);
                        *ev = egui::Event::Text(text);
                    }
                    self.ime_composing = false;
                }
                _ => {}
            }
        }
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.pump();
        platform::fix_scale(ctx);
        self.apply_theme(ctx);

        if self.loading.is_some() {
            self.poll_loading(ctx);
            if self.loading.is_some() {
                let fill = vs_style::palette(self.dark).panel;
                egui::CentralPanel::default().frame(egui::Frame::NONE.fill(fill)).show(ctx, |_| {});
                return;
            }
        }

        let dropped = ctx.input(|i| i.raw.dropped_files.clone());
        for file in dropped {
            if let Some(path) = file.path {
                if path.is_dir() {
                    self.set_root(path);
                } else if path.is_file() {
                    self.open_file_by_user(path);
                }
            }
        }

        self.compact = ctx.screen_rect().width() < platform::COMPACT_MAX_WIDTH;

        let tab_state = (self.tabs.len(), self.active);
        if self.compact && self.show_side && tab_state != self.last_tab_state {
            self.show_side = false;
        }
        if tab_state != self.last_tab_state || self.session.root != self.root {
            self.save_session();
        }
        self.last_tab_state = tab_state;

        self.shortcuts(ctx);
        self.autosave();
        self.poll_git(ctx);
        self.poll_todos(ctx);
        self.poll_updates();

        if ctx.input(|i| i.viewport().close_requested()) {
            self.sync_layout(true);
            self.save_output_log();
            let has_dirty = self.tabs.iter().any(|t| t.dirty && !t.readonly);
            if has_dirty {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                self.confirm_exit = true;
            } else {
                self.save_session();
            }
        }

        self.ui_title_bar(ctx);
        self.ui_small_screen_warning(ctx);
        self.ui_toolbar(ctx);
        self.ui_status(ctx);
        self.ui_terminal(ctx);
        self.ui_sidebar(ctx);
        if !(self.compact && self.show_side) {
            self.ui_tabs(ctx);
            self.ui_central(ctx);
        }
        self.ui_floating_panels(ctx);
        self.ui_dialogs(ctx);
        self.ui_search(ctx);
        self.ui_palette(ctx);
        self.ui_task_window(ctx);
        self.ui_picker(ctx);
        platform::sync_soft_keyboard(ctx);

        self.sync_layout(false);

        ctx.request_repaint_after(Duration::from_secs(1));

        if self.restoring_cursors {
            self.restoring_cursors = false;
        }
    }
}
