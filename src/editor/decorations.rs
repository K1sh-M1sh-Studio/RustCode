/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

//! Декорации прямо в тексте: цветовые образцы для кодов цвета (`#RRGGBB`, `rgb()`, `hsl()`,
//! `Color32::from_rgb()`) с выбором цвета, и значки файлов/папок рядом с путями в кавычках.
//!
//! Место под значок выделяется через `leading_space` в `LayoutJob`, поэтому текст не перекрывается.

use crate::util::home_dir;
use eframe::egui::{
    self,
    text::{LayoutJob, LayoutSection},
    Color32, CornerRadius, Sense,
};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[derive(Clone, Debug)]
pub enum ColorSyntax {
    Hex { upper: bool, alpha: bool },
    Func { prefix: String, hsl: bool, alpha: bool, int_alpha: bool, hex_args: bool },
}

#[derive(Clone, Debug)]
pub enum DecoKind {
    Color { rgba: [u8; 4], syntax: ColorSyntax },
    Path { is_dir: bool, full: PathBuf },
}

#[derive(Clone, Debug)]
pub struct Deco {
    pub byte_start: usize,
    pub byte_end: usize,
    pub char_start: usize,
    pub char_end: usize,
    pub kind: DecoKind,
}

/// Результат выбора цвета: что заменить в тексте.
pub struct DecoEdit {
    pub char_start: usize,
    pub char_end: usize,
    pub new_text: String,
}

pub fn swatch_size(rh: f32) -> f32 {
    (rh - 6.0).max(8.0)
}

/// Сколько места под значок добавляется перед текстом.
pub fn gap_width(rh: f32) -> f32 {
    swatch_size(rh) + 7.0
}

// ───────────────────────── цвета ─────────────────────────

fn hexv(c: u8) -> u8 {
    match c {
        b'0'..=b'9' => c - b'0',
        b'a'..=b'f' => c - b'a' + 10,
        b'A'..=b'F' => c - b'A' + 10,
        _ => 0,
    }
}

fn hsl_to_rgb(h: f32, s: f32, l: f32) -> (u8, u8, u8) {
    let h = (((h % 360.0) + 360.0) % 360.0) / 360.0;
    let s = s.clamp(0.0, 1.0);
    let l = l.clamp(0.0, 1.0);
    if s == 0.0 {
        let v = (l * 255.0).round() as u8;
        return (v, v, v);
    }
    let q = if l < 0.5 { l * (1.0 + s) } else { l + s - l * s };
    let p = 2.0 * l - q;
    let f = |mut t: f32| -> u8 {
        if t < 0.0 {
            t += 1.0;
        }
        if t > 1.0 {
            t -= 1.0;
        }
        let v = if t < 1.0 / 6.0 {
            p + (q - p) * 6.0 * t
        } else if t < 0.5 {
            q
        } else if t < 2.0 / 3.0 {
            p + (q - p) * (2.0 / 3.0 - t) * 6.0
        } else {
            p
        };
        (v * 255.0).round().clamp(0.0, 255.0) as u8
    };
    (f(h + 1.0 / 3.0), f(h), f(h - 1.0 / 3.0))
}

fn rgb_to_hsl(r: u8, g: u8, b: u8) -> (u32, u32, u32) {
    let (r, g, b) = (r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l = (max + min) / 2.0;
    let d = max - min;
    if d == 0.0 {
        return (0, 0, (l * 100.0).round() as u32);
    }
    let s = if l > 0.5 { d / (2.0 - max - min) } else { d / (max + min) };
    let h = if max == r {
        ((g - b) / d) % 6.0
    } else if max == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    let h = ((h * 60.0) + 360.0) % 360.0;
    (h.round() as u32 % 360, (s * 100.0).round() as u32, (l * 100.0).round() as u32)
}

fn parse_num(t: &str) -> Option<(f32, bool, bool)> {
    let t = t.trim();
    if let Some(h) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
        let h = h.trim_end_matches("u8").trim_end_matches('_');
        return u32::from_str_radix(h, 16).ok().map(|v| (v as f32, false, true));
    }
    let (body, pct) = match t.strip_suffix('%') {
        Some(b) => (b, true),
        None => (t, false),
    };
    let body = body
        .trim_end_matches("deg")
        .trim_end_matches("u8")
        .trim_end_matches("f32")
        .trim_end_matches('_');
    let v: f32 = body.parse().ok()?;
    if v.is_finite() {
        Some((v, pct, false))
    } else {
        None
    }
}

fn try_func(text: &str, paren: usize) -> Option<Deco> {
    let b = text.as_bytes();
    let mut s = paren;
    while s > 0 && (b[s - 1].is_ascii_alphanumeric() || b[s - 1] == b'_' || b[s - 1] == b':') {
        s -= 1;
    }
    while s < paren && b[s] == b':' {
        s += 1;
    }
    if s == paren {
        return None;
    }
    let name = &text[s..paren];
    let last = name.rsplit(':').next().unwrap_or("").to_ascii_lowercase();
    let (hsl, from_rust) = match last.as_str() {
        "rgb" | "rgba" => (false, false),
        "hsl" | "hsla" => (true, false),
        "from_rgb" | "from_rgba_unmultiplied" => (false, true),
        _ => return None,
    };

    let rel = text.as_bytes()[paren + 1..].iter().take(80).position(|c| *c == b')')?;
    let close = paren + 1 + rel;
    let args = &text[paren + 1..close];
    let toks: Vec<&str> = args
        .split(|c: char| c == ',' || c == '/' || c.is_whitespace())
        .filter(|t| !t.is_empty())
        .collect();
    if toks.len() != 3 && toks.len() != 4 {
        return None;
    }
    let mut vals: Vec<(f32, bool, bool)> = Vec::with_capacity(4);
    for t in &toks {
        vals.push(parse_num(t)?);
    }

    let hex_args = vals.iter().take(3).all(|v| v.2);
    let (r, g, bl) = if hsl {
        let frac = |v: (f32, bool, bool)| if v.1 || v.0 > 1.0 { v.0 / 100.0 } else { v.0 };
        hsl_to_rgb(vals[0].0, frac(vals[1]), frac(vals[2]))
    } else {
        let c = |v: (f32, bool, bool)| -> u8 {
            let x = if v.1 { v.0 / 100.0 * 255.0 } else { v.0 };
            x.round().clamp(0.0, 255.0) as u8
        };
        (c(vals[0]), c(vals[1]), c(vals[2]))
    };
    let (a8, alpha, int_alpha) = if toks.len() == 4 {
        let v = vals[3];
        let a = if from_rust {
            v.0
        } else if v.1 {
            v.0 / 100.0 * 255.0
        } else if v.0 <= 1.0 {
            v.0 * 255.0
        } else {
            v.0
        };
        (a.round().clamp(0.0, 255.0) as u8, true, from_rust || (!v.1 && v.0 > 1.0))
    } else {
        (255, false, false)
    };

    Some(Deco {
        byte_start: s,
        byte_end: close + 1,
        char_start: 0,
        char_end: 0,
        kind: DecoKind::Color {
            rgba: [r, g, bl, a8],
            syntax: ColorSyntax::Func { prefix: text[s..=paren].to_string(), hsl, alpha, int_alpha, hex_args },
        },
    })
}

fn find_colors(text: &str, short_hex: bool) -> Vec<Deco> {
    let b = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'#' => {
                let prev_ok = i == 0
                    || !(b[i - 1].is_ascii_alphanumeric() || matches!(b[i - 1], b'&' | b'#' | b'_'));
                if prev_ok {
                    let mut j = i + 1;
                    while j < b.len() && b[j].is_ascii_hexdigit() {
                        j += 1;
                    }
                    let n = j - i - 1;
                    let next_ok = j >= b.len() || !(b[j].is_ascii_alphanumeric() || b[j] == b'_');
                    let len_ok = n == 6 || n == 8 || (short_hex && (n == 3 || n == 4));
                    if next_ok && len_ok {
                        let d = &b[i + 1..j];
                        let rgba = match n {
                            3 | 4 => [
                                hexv(d[0]) * 17,
                                hexv(d[1]) * 17,
                                hexv(d[2]) * 17,
                                if n == 4 { hexv(d[3]) * 17 } else { 255 },
                            ],
                            _ => [
                                hexv(d[0]) * 16 + hexv(d[1]),
                                hexv(d[2]) * 16 + hexv(d[3]),
                                hexv(d[4]) * 16 + hexv(d[5]),
                                if n == 8 { hexv(d[6]) * 16 + hexv(d[7]) } else { 255 },
                            ],
                        };
                        let upper = d.iter().any(|c| c.is_ascii_uppercase());
                        out.push(Deco {
                            byte_start: i,
                            byte_end: j,
                            char_start: 0,
                            char_end: 0,
                            kind: DecoKind::Color {
                                rgba,
                                syntax: ColorSyntax::Hex { upper, alpha: n == 4 || n == 8 },
                            },
                        });
                        i = j;
                        continue;
                    }
                }
                i += 1;
            }
            b'(' => {
                if let Some(d) = try_func(text, i) {
                    i = d.byte_end;
                    out.push(d);
                    continue;
                }
                i += 1;
            }
            _ => i += 1,
        }
    }
    out
}

fn trim_f(x: f32) -> String {
    let s = format!("{:.2}", x);
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// Записывает цвет в том же синтаксисе, в котором он был в тексте.
pub fn format_color(syntax: &ColorSyntax, rgba: [u8; 4]) -> String {
    match syntax {
        ColorSyntax::Hex { upper, alpha } => {
            let s = if *alpha || rgba[3] != 255 {
                format!("#{:02x}{:02x}{:02x}{:02x}", rgba[0], rgba[1], rgba[2], rgba[3])
            } else {
                format!("#{:02x}{:02x}{:02x}", rgba[0], rgba[1], rgba[2])
            };
            if *upper {
                s.to_uppercase()
            } else {
                s
            }
        }
        ColorSyntax::Func { prefix, hsl, alpha, int_alpha, hex_args } => {
            let body = if *hsl {
                let (h, s, l) = rgb_to_hsl(rgba[0], rgba[1], rgba[2]);
                format!("{h}, {s}%, {l}%")
            } else if *hex_args {
                format!("0x{:02X}, 0x{:02X}, 0x{:02X}", rgba[0], rgba[1], rgba[2])
            } else {
                format!("{}, {}, {}", rgba[0], rgba[1], rgba[2])
            };
            if *alpha {
                let a = if *int_alpha {
                    if *hex_args {
                        format!("0x{:02X}", rgba[3])
                    } else {
                        rgba[3].to_string()
                    }
                } else {
                    trim_f(rgba[3] as f32 / 255.0)
                };
                format!("{prefix}{body}, {a})")
            } else {
                format!("{prefix}{body})")
            }
        }
    }
}

// ───────────────────────── пути ─────────────────────────

#[derive(Default)]
pub struct PathCache {
    map: HashMap<String, (Option<(PathBuf, bool)>, Instant)>,
    budget: usize,
}

fn resolve(s: &str, dirs: &[PathBuf]) -> Option<(PathBuf, bool)> {
    let p = match s.strip_prefix("~/") {
        Some(rest) => home_dir().join(rest),
        None => PathBuf::from(s),
    };
    let one = |p: &Path| std::fs::metadata(p).ok().map(|m| (p.to_path_buf(), m.is_dir()));
    if p.is_absolute() {
        return one(&p);
    }
    for d in dirs {
        if let Some(r) = one(&d.join(&p)) {
            return Some(r);
        }
    }
    None
}

impl PathCache {
    fn lookup(&mut self, s: &str, dirs: &[PathBuf]) -> Option<(PathBuf, bool)> {
        let first = dirs.first().map(|d| d.to_string_lossy().into_owned()).unwrap_or_default();
        let key = format!("{first}\u{0}{s}");
        if let Some((v, t)) = self.map.get(&key) {
            if t.elapsed() < Duration::from_secs(4) {
                return v.clone();
            }
        }
        if self.budget == 0 {
            return None;
        }
        self.budget -= 1;
        let v = resolve(s, dirs);
        if self.map.len() > 5000 {
            self.map.clear();
        }
        self.map.insert(key, (v.clone(), Instant::now()));
        v
    }
}

fn looks_like_path(s: &str) -> bool {
    if s.len() < 2 || s.len() > 260 || s.contains("://") || s.starts_with("//") {
        return false;
    }
    if s.chars().any(|c| c.is_whitespace() || matches!(c, '{' | '}' | '*' | '?' | '<' | '>' | '|' | '%' | '"' | '$' | ';' | ',')) {
        return false;
    }
    s.chars().any(|c| c.is_alphanumeric())
}

fn find_paths(text: &str, dirs: &[PathBuf], cache: &mut PathCache) -> Vec<Deco> {
    let mut out = Vec::new();
    cache.budget = 300;
    let b = text.as_bytes();
    let mut i = 0;
    while i < b.len() {
        let q = b[i];
        if q == b'"' || q == b'\'' || q == b'`' {
            let limit = (i + 1 + 261).min(b.len());
            let mut j = i + 1;
            while j < limit && b[j] != q && b[j] != b'\n' {
                j += 1;
            }
            if j < limit && b[j] == q && j > i + 1 {
                let s = &text[i + 1..j];
                if looks_like_path(s) {
                    if let Some((full, is_dir)) = cache.lookup(s, dirs) {
                        out.push(Deco {
                            byte_start: i + 1,
                            byte_end: j,
                            char_start: 0,
                            char_end: 0,
                            kind: DecoKind::Path { is_dir, full },
                        });
                        i = j + 1;
                        continue;
                    }
                }
            }
        }
        i += 1;
    }
    out
}

// ───────────────────────── сборка и макет ─────────────────────────

fn fill_chars(text: &str, decos: &mut [Deco]) {
    let (mut cb, mut cc) = (0usize, 0usize);
    for d in decos.iter_mut() {
        cc += text[cb..d.byte_start].chars().count();
        d.char_start = cc;
        cc += text[d.byte_start..d.byte_end].chars().count();
        d.char_end = cc;
        cb = d.byte_end;
    }
}

/// Находит все декорации в тексте (цвета и существующие пути), без пересечений.
pub fn collect(ctx: &egui::Context, text: &str, ext: &str, dirs: &[PathBuf]) -> Vec<Deco> {
    let short_hex = matches!(
        ext,
        "css" | "scss" | "sass" | "less" | "html" | "htm" | "svg" | "xml" | "js" | "jsx" | "ts" | "tsx"
            | "vue" | "svelte" | "json" | "qml"
    );
    let mut all = find_colors(text, short_hex);

    let cache: Arc<Mutex<PathCache>> = ctx.data_mut(|d| {
        d.get_temp_mut_or_insert_with(egui::Id::new("deco_path_cache"), || Arc::new(Mutex::new(PathCache::default())))
            .clone()
    });
    {
        let mut c = cache.lock().unwrap_or_else(|e| e.into_inner());
        all.extend(find_paths(text, dirs, &mut c));
    }

    all.sort_by_key(|d| d.byte_start);
    let mut res: Vec<Deco> = Vec::with_capacity(all.len());
    for d in all {
        if res.last().map_or(true, |l| d.byte_start >= l.byte_end) {
            res.push(d);
        }
    }
    fill_chars(text, &mut res);
    res
}

/// Добавляет в `LayoutJob` пустое место перед каждой декорацией.
pub fn add_gaps(job: &mut LayoutJob, decos: &[Deco], gap: f32) {
    if decos.is_empty() {
        return;
    }
    let old = std::mem::take(&mut job.sections);
    let mut out: Vec<LayoutSection> = Vec::with_capacity(old.len() + decos.len());
    let mut li = 0;
    for sec in old {
        let mut start = sec.byte_range.start;
        let end = sec.byte_range.end;
        let mut leading = sec.leading_space;
        while li < decos.len() && decos[li].byte_start < end {
            let b = decos[li].byte_start;
            li += 1;
            if b < start {
                continue;
            }
            if b > start {
                out.push(LayoutSection {
                    leading_space: leading,
                    byte_range: start..b,
                    format: sec.format.clone(),
                });
                leading = gap;
                start = b;
            } else {
                leading += gap;
            }
        }
        out.push(LayoutSection { leading_space: leading, byte_range: start..end, format: sec.format });
    }
    job.sections = out;
}

// ───────────────────────── отрисовка ─────────────────────────

/// Рисует образцы цвета и значки, обрабатывает клики. Возвращает правку текста, если цвет выбран.
pub fn show_decos(
    ui: &mut egui::Ui,
    galley: &egui::Galley,
    galley_pos: egui::Pos2,
    decos: &[Deco],
    rh: f32,
    fg: Color32,
    id: egui::Id,
    editable: bool,
) -> Option<DecoEdit> {
    let ctx = ui.ctx().clone();
    let clip = ui.clip_rect();
    let sw = swatch_size(rh);
    let gap = gap_width(rh);
    let edit_key = id.with("color_edit");
    let mut result: Option<DecoEdit> = None;
    let mut row_start = 0usize;

    for row in &galley.rows {
        let y_min = galley_pos.y + row.rect.min.y;
        let y_max = galley_pos.y + row.rect.max.y;
        let n = row.glyphs.len();
        if y_min > clip.max.y {
            break;
        }
        if y_max >= clip.min.y {
            let mut k = decos.partition_point(|d| d.char_start < row_start);
            while k < decos.len() && decos[k].char_start < row_start + n {
                let d = &decos[k];
                k += 1;
                let glyph = &row.glyphs[d.char_start - row_start];
                let x = galley_pos.x + glyph.pos.x;
                let rect = egui::Rect::from_min_size(
                    egui::pos2(x - gap + 3.0, y_min + (y_max - y_min - sw) / 2.0),
                    egui::vec2(sw, sw),
                );
                let wid = id.with(("deco", d.char_start));

                match &d.kind {
                    DecoKind::Color { rgba, syntax } => {
                        let col = Color32::from_rgba_unmultiplied(rgba[0], rgba[1], rgba[2], rgba[3]);
                        {
                            let painter = ui.painter();
                            painter.rect_filled(rect.expand(1.0), CornerRadius::same(2), fg.gamma_multiply(0.55));
                            if rgba[3] < 255 {
                                painter.rect_filled(rect, CornerRadius::same(1), Color32::from_gray(190));
                            }
                            painter.rect_filled(rect, CornerRadius::same(1), col);
                        }
                        let mut resp = ui.interact(rect.expand(1.0), wid, Sense::click());
                        if editable {
                            resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
                        }

                        let editing_now = ctx.data(|dd| dd.get_temp::<usize>(edit_key)) == Some(d.char_start);
                        if editable && resp.clicked() {
                            if editing_now {
                                ctx.data_mut(|dd| dd.remove::<usize>(edit_key));
                            } else {
                                ctx.data_mut(|dd| dd.insert_temp(edit_key, d.char_start));
                            }
                        }

                        let editing = ctx.data(|dd| dd.get_temp::<usize>(edit_key)) == Some(d.char_start);
                        if editable && editing {
                            let alpha_on = match syntax {
                                ColorSyntax::Hex { alpha, .. } | ColorSyntax::Func { alpha, .. } => *alpha,
                            };
                            let cur = *rgba;
                            let area = egui::Area::new(id.with("color_area"))
                                .order(egui::Order::Foreground)
                                .fixed_pos(resp.rect.left_bottom() + egui::vec2(0.0, 4.0))
                                .show(&ctx, |ui| {
                                    egui::Frame::popup(ui.style()).show(ui, |ui| {
                                        ui.set_min_width(220.0);
                                        let mut c =
                                            Color32::from_rgba_unmultiplied(cur[0], cur[1], cur[2], cur[3]);
                                        let mode = if alpha_on {
                                            egui::color_picker::Alpha::OnlyBlend
                                        } else {
                                            egui::color_picker::Alpha::Opaque
                                        };
                                        if egui::color_picker::color_picker_color32(ui, &mut c, mode) {
                                            result = Some(DecoEdit {
                                                char_start: d.char_start,
                                                char_end: d.char_end,
                                                new_text: format_color(syntax, c.to_srgba_unmultiplied()),
                                            });
                                        }
                                    });
                                });
                            let area_rect = area.response.rect;
                            let outside = ctx.input(|i| {
                                i.pointer.any_pressed()
                                    && i.pointer
                                        .interact_pos()
                                        .map_or(false, |p| !area_rect.contains(p) && !rect.expand(1.0).contains(p))
                            });
                            if outside || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                                ctx.data_mut(|dd| dd.remove::<usize>(edit_key));
                            }
                        }
                    }
                    DecoKind::Path { is_dir, full } => {
                        let img = if *is_dir {
                            egui::Image::new(egui::include_image!("../../images/folder.png"))
                        } else {
                            egui::Image::new(egui::include_image!("../../images/file.png"))
                        };
                        img.paint_at(ui, rect);
                        let _ = ui.interact(rect, wid, Sense::hover()).on_hover_text(full.display().to_string());
                    }
                }
            }
        }
        row_start += n + usize::from(row.ends_with_newline);
    }
    result
}
