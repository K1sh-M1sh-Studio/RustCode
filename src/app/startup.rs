/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

//! Запуск в отдельном потоке: темы и синтаксисы грузятся в фоне, окно открывается сразу.

use super::*;
use std::sync::mpsc::TryRecvError;

struct Loaded {
    themes: ThemeSet,
    ss: SyntaxSet,
}

pub(crate) struct Loading {
    rx: Receiver<Loaded>,
}

fn load_syntaxes() -> SyntaxSet {
    let mut sb = SyntaxSet::load_defaults_newlines().into_builder();
    let extra = settings::config_dir().join("syntaxes");
    if extra.is_dir() {
        let _ = sb.add_from_folder(&extra, true);
    }
    sb.build()
}

fn load_all() -> Loaded {
    Loaded { themes: ThemeSet::load_defaults(), ss: load_syntaxes() }
}

pub(crate) fn start_loading(ctx: &egui::Context) -> Loading {
    let (tx, rx) = channel::<Loaded>();
    let (tx2, ctx2) = (tx.clone(), ctx.clone());
    let ctx1 = ctx.clone();
    let spawned = thread::Builder::new().name("rustcode-loader".into()).spawn(move || {
        let _ = tx.send(load_all());
        ctx1.request_repaint();
    });
    if spawned.is_err() {
        let _ = tx2.send(load_all());
        ctx2.request_repaint();
    }
    Loading { rx }
}

impl App {
    pub(crate) fn set_startup_arg(&mut self, p: PathBuf) {
        self.startup_arg = Some(p);
    }

    /// Восстанавливает прошлую сессию и открывает путь из командной строки.
    fn restore_session(&mut self) {
        if let Some(root) = self.session.root.clone() {
            if root.exists() {
                self.set_root(root);
                let tabs_to_open = self.session.tabs.clone();
                for tab_path in tabs_to_open {
                    self.open_file(tab_path);
                }
                for tab in &mut self.tabs {
                    if let Some(p) = &tab.path {
                        let key = p.to_string_lossy().to_string();
                        tab.pending_cursor = self.session.cursors.get(&key).copied();
                        tab.pending_scroll = self.session.scrolls.get(&key).map(|&[x, y]| vec2(x, y));
                    }
                }
                if self.session.active < self.tabs.len() {
                    self.active = self.session.active;
                }
            }
        }
        if let Some(p) = self.startup_arg.take() {
            if p.is_dir() {
                self.set_root(p);
            } else if p.is_file() {
                self.open_file(p);
            }
        }
        if platform::IS_ANDROID && self.root.is_none() {
            if let Some(p) = platform::projects_dir() {
                self.set_root(p);
            }
        }
    }

    /// Забирает результат фонового потока и восстанавливает сессию.
    pub(crate) fn poll_loading(&mut self, ctx: &egui::Context) {
        let Some(l) = &self.loading else { return };
        let loaded = match l.rx.try_recv() {
            Ok(v) => v,
            Err(TryRecvError::Empty) => {
                ctx.request_repaint_after(Duration::from_millis(50));
                return;
            }
            Err(TryRecvError::Disconnected) => load_all(),
        };
        self.themes = loaded.themes;
        self.ss = loaded.ss;
        self.loading = None;
        self.restore_session();
        ctx.request_repaint();
    }
}
