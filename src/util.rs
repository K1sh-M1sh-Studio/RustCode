/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

//! Small general functions: paths, character indices, git badge colors, cursor in the editor.

use crate::git;
use eframe::egui::text::{CCursor, CCursorRange};
use eframe::egui::{self, Color32};
use std::path::{Path, PathBuf};

pub fn ext_of(p: &Path) -> String {
    p.extension().and_then(|e| e.to_str()).unwrap_or("txt").to_string()
}

pub fn name_of(p: &Path) -> String {
    p.file_name().and_then(|n| n.to_str()).unwrap_or("?").to_string()
}

pub fn canon(p: &Path) -> PathBuf {
    p.canonicalize().unwrap_or_else(|_| p.to_path_buf())
}

pub fn byte_idx(s: &str, char_idx: usize) -> usize {
    s.char_indices().nth(char_idx).map(|(b, _)| b).unwrap_or(s.len())
}

pub fn trim_ws(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for l in s.split_inclusive('\n') {
        let (body, nl) = if let Some(b) = l.strip_suffix("\r\n") {
            (b, "\r\n")
        } else if let Some(b) = l.strip_suffix('\n') {
            (b, "\n")
        } else {
            (l, "")
        };
        out.push_str(body.trim_end());
        out.push_str(nl);
    }
    out
}

pub fn home_dir() -> PathBuf {
    // Android: there is no home folder, so we take the app’s project folder.
    if let Some(d) = crate::platform::projects_dir() {
        return d;
    }
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn default_shell(setting: &str) -> String {
    if !setting.trim().is_empty() {
        return setting.trim().to_string();
    }
    if cfg!(windows) {
        "powershell.exe".into()
    } else {
        std::env::var("SHELL").unwrap_or_else(|_| "/bin/sh".into())
    }
}

pub fn is_dark(theme: &str) -> bool {
    !(theme.contains("light") || theme.contains("Light") || theme.contains("Inspired"))
}

pub fn badge_char(f: &git::GitFile) -> char {
    if f.untracked() {
        'U'
    } else if f.y != ' ' && f.y != '?' {
        f.y
    } else {
        f.x
    }
}

pub fn badge_color(c: char) -> Color32 {
    match c {
        'M' => Color32::from_rgb(237, 150, 19),
        'A' | 'U' => Color32::from_rgb(31, 209, 93),
        'D' => Color32::from_rgb(212, 49, 21),
        'R' => Color32::from_rgb(26, 94, 199),
        '•' => Color32::from_rgb(150, 150, 150),
        _ => Color32::from_rgb(237, 102, 52),
    }
}

pub fn cursor_range(ctx: &egui::Context, id: egui::Id) -> Option<(usize, usize)> {
    let st = egui::TextEdit::load_state(ctx, id)?;
    let r = st.cursor.char_range()?;
    let (a, b) = (r.primary.index, r.secondary.index);
    Some((a.min(b), a.max(b)))
}

pub fn replace_range(ctx: &egui::Context, id: egui::Id, text: &mut String, a: usize, b: usize, ins: &str) {
    let ba = byte_idx(text, a);
    let bb = byte_idx(text, b);
    text.replace_range(ba..bb, ins);
    if let Some(mut st) = egui::TextEdit::load_state(ctx, id) {
        let c = a + ins.chars().count();
        st.cursor.set_char_range(Some(CCursorRange::one(CCursor::new(c))));
        st.store(ctx, id);
    }
}
