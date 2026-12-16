/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

//! Запуск в отдельном потоке: тяжёлая часть инициализации (темы, синтаксисы, картинка фона)
//! выполняется в фоновом потоке, а окно сразу показывает экран загрузки и не зависает.

use super::*;
use crate::{platform, version};
use eframe::egui::{CornerRadius, Stroke};
use std::sync::mpsc::TryRecvError;

/// Картинка фона, вшитая `build.rs` (пусто, если images/start_background.* нет).
static BACKGROUND: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/start_background.bin"));

/// Компоненты в списке: настройки, темы, синтаксисы, проект.
const COMPONENTS: usize = 4;
/// Минимальное время показа, чтобы экран не мелькал.
const MIN_SHOW: Duration = Duration::from_millis(600);

enum LoadMsg {
    Background(Option<egui::ColorImage>),
    Stage(usize),
    Done(Box<Loaded>),
}

struct Loaded {
    themes: ThemeSet,
    ss: SyntaxSet,
}

pub(crate) struct Loading {
    rx: Receiver<LoadMsg>,
    /// Компонент, который загружается сейчас (меньшие уже загружены)
    stage: usize,
    done: bool,
    started: Instant,
    bg: Option<egui::TextureHandle>,
}

fn decode_background() -> Option<egui::ColorImage> {
    if BACKGROUND.is_empty() {
        return None;
    }
    let mut img = image::load_from_memory(BACKGROUND).ok()?;
    // Большая картинка не нужна: меньше памяти и быстрее загрузка (особенно на телефоне)
    let limit = if platform::IS_ANDROID { 1280 } else { 2048 };
    if img.width().max(img.height()) > limit {
        img = img.resize(limit, limit, image::imageops::FilterType::Triangle);
    }
    let rgba = img.to_rgba8();
    let size = [rgba.width() as usize, rgba.height() as usize];
    Some(egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw()))
}

fn load_syntaxes() -> SyntaxSet {
    let mut sb = SyntaxSet::load_defaults_newlines().into_builder();
    let extra = settings::config_dir().join("syntaxes");
    if extra.is_dir() {
        let _ = sb.add_from_folder(&extra, true);
    }
    sb.build()
}

/// Работа фонового потока.
fn load_all(tx: Sender<LoadMsg>, ctx: egui::Context) {
    let send = |m: LoadMsg| {
        let _ = tx.send(m);
        ctx.request_repaint();
    };
    send(LoadMsg::Background(decode_background()));
    send(LoadMsg::Stage(1));
    let themes = ThemeSet::load_defaults();
    send(LoadMsg::Stage(2));
    let ss = load_syntaxes();
    send(LoadMsg::Stage(3));
    send(LoadMsg::Done(Box::new(Loaded { themes, ss })));
}

/// Запускает загрузку в отдельном потоке.
pub(crate) fn start_loading(ctx: &egui::Context) -> Loading {
    let (tx, rx) = channel::<LoadMsg>();
    let (tx2, ctx2) = (tx.clone(), ctx.clone());
    let ctx1 = ctx.clone();
    if thread::Builder::new().name("rustcode-loader".into()).spawn(move || load_all(tx, ctx1)).is_err() {
        // Поток не создался - грузим здесь же, окно просто покажется позже
        load_all(tx2, ctx2);
    }
    Loading { rx, stage: 1, done: false, started: Instant::now(), bg: None }
}

impl App {
    /// Путь из командной строки: открывается после загрузки сессии.
    pub(crate) fn set_startup_arg(&mut self, p: PathBuf) {
        self.startup_arg = Some(p);
    }

    fn component_name(&self, i: usize) -> &str {
        match i {
            0 => &self.loc.load_settings,
            1 => &self.loc.load_themes,
            2 => &self.loc.load_syntax,
            _ => &self.loc.load_project,
        }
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
                // Восстанавливаем курсор и прокрутку для каждой открытой вкладки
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
        // Путь из командной строки открывается поверх сессии
        if let Some(p) = self.startup_arg.take() {
            if p.is_dir() {
                self.set_root(p);
            } else if p.is_file() {
                self.open_file(p);
            }
        }
        // На телефоне без сессии работаем в папке проектов приложения
        if platform::IS_ANDROID && self.root.is_none() {
            if let Some(p) = platform::projects_dir() {
                self.set_root(p);
            }
        }
    }

    /// Забирает результаты фонового потока; когда всё готово - закрывает экран загрузки.
    pub(crate) fn poll_loading(&mut self, ctx: &egui::Context) {
        let mut payload: Option<Box<Loaded>> = None;
        let mut thread_lost = false;
        if let Some(l) = self.loading.as_mut() {
            loop {
                match l.rx.try_recv() {
                    Ok(LoadMsg::Background(img)) => {
                        if let Some(img) = img {
                            l.bg = Some(ctx.load_texture("start_background", img, egui::TextureOptions::LINEAR));
                        }
                    }
                    Ok(LoadMsg::Stage(n)) => l.stage = n,
                    Ok(LoadMsg::Done(b)) => payload = Some(b),
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => {
                        thread_lost = !l.done && payload.is_none();
                        break;
                    }
                }
            }
        }
        if thread_lost {
            // Поток завершился с ошибкой - догружаем всё в основном потоке
            payload = Some(Box::new(Loaded { themes: ThemeSet::load_defaults(), ss: load_syntaxes() }));
        }
        if let Some(b) = payload {
            let Loaded { themes, ss } = *b;
            self.themes = themes;
            self.ss = ss;
            if let Some(l) = self.loading.as_mut() {
                l.done = true;
                l.stage = COMPONENTS;
            }
        }
        let ready = self.loading.as_ref().map_or(false, |l| l.done && l.started.elapsed() >= MIN_SHOW);
        if ready {
            self.restore_session();
            self.loading = None;
            ctx.request_repaint();
        } else if self.loading.is_some() {
            // Пока ждём потока, перерисовываем окно (крутится индикатор)
            ctx.request_repaint_after(Duration::from_millis(50));
        }
    }

    /// Экран загрузки в стиле редактора: фон, название программы и список компонентов.
    pub(crate) fn ui_loading(&mut self, ctx: &egui::Context) {
        let pal = vs_style::palette(self.dark);
        let (stage, bg) = match &self.loading {
            Some(l) => (l.stage, l.bg.clone()),
            None => return,
        };
        let target = stage.min(COMPONENTS) as f32 / COMPONENTS as f32;
        let progress = ctx.animate_value_with_time(egui::Id::new("loading_progress"), target, 0.2);

        egui::CentralPanel::default().frame(egui::Frame::NONE.fill(pal.panel)).show(ctx, |ui| {
            let rect = ui.max_rect();
            if let Some(tex) = &bg {
                let ts = tex.size_vec2();
                let (ia, ra) = (ts.x / ts.y, rect.width() / rect.height().max(1.0));
                let uv = if ia > ra {
                    let w = ra / ia;
                    egui::Rect::from_min_max(egui::pos2((1.0 - w) / 2.0, 0.0), egui::pos2((1.0 + w) / 2.0, 1.0))
                } else {
                    let h = ia / ra;
                    egui::Rect::from_min_max(egui::pos2(0.0, (1.0 - h) / 2.0), egui::pos2(1.0, (1.0 + h) / 2.0))
                };
                ui.painter().image(tex.id(), rect, uv, Color32::WHITE);
                ui.painter().rect_filled(rect, CornerRadius::ZERO, Color32::from_black_alpha(110));
            }
            // Окно без рамки на ПК: даём перетаскивать его за фон
            let resp = ui.interact(rect, egui::Id::new("loading_drag"), Sense::click_and_drag());
            if resp.drag_started() && !platform::IS_ANDROID {
                ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
            }
        });

        let c = pal.chrome;
        let card_w = (ctx.screen_rect().width() - 32.0).clamp(240.0, 420.0);
        egui::Area::new("loading_card".into())
            .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                egui::Frame::NONE
                    .fill(Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), 244))
                    .stroke(Stroke::new(1.0_f32, pal.status_bg))
                    .inner_margin(egui::Margin::same(20))
                    .show(ui, |ui| {
                        ui.set_width(card_w - 40.0);
                        ui.horizontal(|ui| {
                            ui.add(
                                egui::Image::new(egui::include_image!("../../images/icon_black.png"))
                                    .fit_to_exact_size(vec2(40.0, 40.0))
                                    .tint(pal.text),
                            );
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 0.0;
                                ui.label(RichText::new("RustCode").size(24.0).strong().color(pal.text));
                                ui.label(
                                    RichText::new(format!("v.{}", version::get_version()))
                                        .size(12.0)
                                        .color(pal.text.gamma_multiply(0.6)),
                                );
                            });
                        });
                        ui.add_space(14.0);

                        ui.horizontal(|ui| {
                            ui.label(RichText::new(&self.loc.loading).size(15.0).strong().color(pal.text));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(
                                    RichText::new(format!("{}%", (progress * 100.0).round() as u32))
                                        .size(12.0)
                                        .color(pal.text.gamma_multiply(0.7)),
                                );
                            });
                        });
                        ui.add_space(4.0);
                        let (bar, _) = ui.allocate_exact_size(vec2(ui.available_width(), 4.0), Sense::hover());
                        ui.painter().rect_filled(bar, CornerRadius::ZERO, pal.hover);
                        let fill = egui::Rect::from_min_size(bar.min, vec2(bar.width() * progress.clamp(0.0, 1.0), bar.height()));
                        ui.painter().rect_filled(fill, CornerRadius::ZERO, pal.status_bg);
                        ui.add_space(10.0);

                        ui.spacing_mut().item_spacing.y = 2.0;
                        for i in 0..COMPONENTS {
                            ui.horizontal(|ui| {
                                let (r, _) = ui.allocate_exact_size(vec2(14.0, 14.0), Sense::hover());
                                if i == stage {
                                    ui.put(r, egui::Spinner::new().size(12.0).color(pal.status_bg));
                                } else if i < stage {
                                    ui.painter().rect_filled(r.shrink(3.0), CornerRadius::ZERO, pal.status_bg);
                                } else {
                                    ui.painter().rect_filled(r.shrink(4.5), CornerRadius::ZERO, pal.border);
                                }
                                let name = self.component_name(i);
                                let text = RichText::new(if i == stage { format!("{name}…") } else { name.to_string() }).size(13.0);
                                let text = if i == stage {
                                    text.color(pal.text).strong()
                                } else if i < stage {
                                    text.color(pal.text.gamma_multiply(0.75))
                                } else {
                                    text.color(pal.text.gamma_multiply(0.45))
                                };
                                ui.label(text);
                            });
                        }
                    });
            });
    }
}
