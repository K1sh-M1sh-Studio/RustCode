/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

//! Состояние приложения `App` и его поведение, разбитое по файлам:
//! файлы/вкладки, git, проводник, меню, терминал, диалоги и редактор.

mod background;
mod commands;
mod dialogs;
mod editor_view;
mod explorer;
mod files;
mod git_ops;
mod git_panel;
mod layout;
mod menu;
mod settings_dialog;
mod shortcuts;
mod terminal_panel;
mod vs_style;
mod workspace;

use crate::editor::Autocomplete;
use crate::i18n::{Language, Loc};
use crate::settings::{ProjectSettings, SessionData, Settings, TrustStore};
use crate::util::*;
use crate::{git, highlight, settings, terminal};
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

/// Неудавшийся `git push`: нужен, чтобы предложить "Все равно продолжить".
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
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Side {
    Explorer,
    Git,
}

pub(crate) struct Entry {
    path: PathBuf,
    name: String,
    is_dir: bool,
}

pub(crate) enum TreeAct {
    None,
    Open(PathBuf),
    New { dir: PathBuf, is_dir: bool },
}

pub(crate) enum GitAct {
    Push { top: PathBuf, branch: String, set_upstream: bool, force: bool },
    Op { label: String, args: Vec<String>, top: PathBuf },
    Diff { title: String, top: PathBuf, path: String, staged: bool },
    Log { top: PathBuf },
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
    output_log: String,

    all_suggestions: Vec<String>,
    autocomplete: Autocomplete,
    pending_undo: Option<bool>,
    ime_composing: bool,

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
    rx: Receiver<Msg>,

    md_cache: egui_commonmark::CommonMarkCache,
}

impl App {
    pub(crate) fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let user: Settings = settings::load_json(&settings::user_settings_path());
        let loc = Loc::load(user.language);
        let themes = ThemeSet::load_defaults();
        let mut sb = SyntaxSet::load_defaults_newlines().into_builder();
        let extra = settings::config_dir().join("syntaxes");
        if extra.is_dir() {
            let _ = sb.add_from_folder(&extra, true);
        }

        egui_extras::install_image_loaders(&cc.egui_ctx);

        // В debug-сборке egui рисует оранжевые линии у элементов, не выровненных по пикселям
        // (например, после прокрутки к найденному слову). Отключаем.
        #[cfg(debug_assertions)]
        cc.egui_ctx.all_styles_mut(|s| s.debug.show_unaligned = false);

        let (tx, rx) = channel();
        let mut app = Self {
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
            tabs: vec![],
            active: 0,
            next_uid: 1,
            confirm_close: None,
            confirm_exit: false,
            new_entry: None,
            ss: sb.build(),
            themes,
            show_side: true,
            side: Side::Explorer,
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
            show_terminal: false,
            terminals: vec![],
            term_active: 0,
            term_error: None,
            term_focused: false,
            want_new_term: false,
            term_counter: 0,

            show_about: false,
            show_github: false,
            show_issues: false,
            show_plugins: false,
            show_output: false,
            output_log: String::new(),

            all_suggestions: Vec::new(),
            autocomplete: Autocomplete::default(),
            pending_undo: None,
            ime_composing: false,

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
            rx,
            md_cache: egui_commonmark::CommonMarkCache::default(),
        };

        if let Some(root) = app.session.root.clone() {
            if root.exists() {
                app.set_root(root);
                let tabs_to_open = app.session.tabs.clone();
                for tab_path in tabs_to_open {
                    app.open_file(tab_path);
                }
                // Восстанавливаем курсор и прокрутку для каждой открытой вкладки
                for tab in &mut app.tabs {
                    if let Some(p) = &tab.path {
                        let key = p.to_string_lossy().to_string();
                        tab.pending_cursor = app.session.cursors.get(&key).copied();
                        tab.pending_scroll = app.session.scrolls.get(&key).map(|&[x, y]| vec2(x, y));
                    }
                }
                if app.session.active < app.tabs.len() {
                    app.active = app.session.active;
                }
            }
        }
        app

    }
}

impl eframe::App for App {
    /// Linux: русские (и другие не латинские) буквы могут приходить как `Ime::Commit`
    /// без начала композиции, и `TextEdit` их отбрасывает. Превращаем их в обычный ввод.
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
                    // Настоящий метод ввода (с предпросмотром) не трогаем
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
        self.apply_theme(ctx);
        self.shortcuts(ctx);
        self.autosave();
        self.poll_git(ctx);

        if ctx.input(|i| i.viewport().close_requested()) {
            let has_dirty = self.tabs.iter().any(|t| t.dirty && !t.readonly);
            if has_dirty {
                // Отменяем закрытие окна и открываем диалог
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                self.confirm_exit = true;
            } else {
                // Если всё сохранено — сохраняем сессию и позволяем окну закрыться
                self.session.root = self.root.clone();
                self.session.tabs = self.tabs.iter().filter_map(|t| t.path.clone()).collect();
                self.session.active = self.active;
                self.session.save();
            }
        }

        self.ui_title_bar(ctx);
        self.ui_toolbar(ctx);
        self.ui_status(ctx);
        self.ui_terminal(ctx);
        self.ui_sidebar(ctx);
        self.ui_tabs(ctx);
        self.ui_central(ctx);
        self.ui_dialogs(ctx);

        ctx.request_repaint_after(Duration::from_secs(1));

        if self.restoring_cursors {
            self.restoring_cursors = false;
        }
    }
}
