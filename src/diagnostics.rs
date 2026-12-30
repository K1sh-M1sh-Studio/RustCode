/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

//! Extracts errors and warnings from compiler output: rustc/cargo, GCC/Clang, Go, MSVC/.NET/tsc, Python.

use std::collections::HashSet;

const MAX_DIAGS: usize = 2000;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Diag {
    pub file: String,
    pub line: usize,
    pub col: usize,
    pub error: bool,
    pub message: String,
}

fn strip_ansi(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c != '\u{1b}' {
            out.push(c);
            continue;
        }
        if chars.next() == Some('[') {
            for c in chars.by_ref() {
                if c.is_ascii_alphabetic() {
                    break;
                }
            }
        }
    }
    out
}

/// `Some(true)` for an error, `Some(false)` for a warning.
fn severity(s: &str) -> Option<bool> {
    let starts = |p: &str| {
        s.strip_prefix(p)
            .map_or(false, |r| r.starts_with(':') || r.starts_with('[') || r.starts_with(' '))
    };
    if starts("error") || starts("fatal error") {
        Some(true)
    } else if starts("warning") {
        Some(false)
    } else {
        None
    }
}

fn message_of(s: &str) -> String {
    s.split_once(':').map_or(s, |(_, m)| m).trim().to_string()
}

/// `path:line[:col][:] rest`. The colon of a Windows drive letter is skipped.
fn colon_location(s: &str) -> Option<(&str, usize, usize, &str)> {
    for (i, _) in s.match_indices(':') {
        if i < 2 {
            continue;
        }
        let after = &s[i + 1..];
        let n = after.bytes().take_while(u8::is_ascii_digit).count();
        if n == 0 {
            continue;
        }
        let line = after[..n].parse().ok()?;
        let mut rest = &after[n..];
        let mut col = 1;
        if let Some(r) = rest.strip_prefix(':') {
            let m = r.bytes().take_while(u8::is_ascii_digit).count();
            if m > 0 {
                col = r[..m].parse().ok()?;
                rest = &r[m..];
                rest = rest.strip_prefix(':').unwrap_or(rest);
            } else {
                rest = r;
            }
        }
        return Some((&s[..i], line, col, rest.trim()));
    }
    None
}

/// `path(line[,col]): rest`
fn paren_location(s: &str) -> Option<(&str, usize, usize, &str)> {
    let close = s.find("):")?;
    let open = s[..close].rfind('(')?;
    let mut nums = s[open + 1..close].split(',');
    let line = nums.next()?.trim().parse().ok()?;
    let col = nums.next().and_then(|c| c.trim().parse().ok()).unwrap_or(1);
    Some((&s[..open], line, col, s[close + 2..].trim()))
}

fn python_frame(s: &str) -> Option<(String, usize)> {
    let r = s.strip_prefix("File \"")?;
    let (file, r) = r.split_once("\", line ")?;
    let n = r.bytes().take_while(u8::is_ascii_digit).count();
    Some((file.to_string(), r[..n].parse().ok()?))
}

fn is_python_exception(s: &str) -> bool {
    let name = s.split(':').next().unwrap_or("");
    !name.is_empty()
        && name.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '.')
        && (name.ends_with("Error") || name.ends_with("Exception") || name == "KeyboardInterrupt")
}

pub fn parse(output: &str) -> Vec<Diag> {
    let mut out: Vec<Diag> = Vec::new();
    let mut seen: HashSet<Diag> = HashSet::new();
    let mut rust: Option<(bool, String)> = None;
    let mut panic_at: Option<(String, usize, usize)> = None;
    let mut py: Option<(String, usize)> = None;

    for raw in output.lines() {
        if out.len() >= MAX_DIAGS {
            break;
        }
        let line = strip_ansi(raw);
        let t = line.trim();
        let mut push = |d: Diag| {
            if seen.insert(d.clone()) {
                out.push(d);
            }
        };

        if let Some((file, line, col)) = panic_at.take() {
            push(Diag { file, line, col, error: true, message: format!("panic: {t}") });
            continue;
        }
        if let Some(loc) = t.strip_prefix("--> ") {
            if let (Some((error, message)), Some((file, l, col, _))) = (rust.take(), colon_location(loc)) {
                push(Diag { file: file.to_string(), line: l, col, error, message });
            }
            continue;
        }
        if let Some(error) = severity(t) {
            rust = Some((error, message_of(t)));
            continue;
        }
        if t.starts_with("thread '") {
            if let Some((_, loc)) = t.split_once("panicked at ") {
                if let Some((file, l, col, _)) = colon_location(loc) {
                    panic_at = Some((file.to_string(), l, col));
                }
            }
            continue;
        }
        if let Some((file, l)) = python_frame(t) {
            // Frames inside installed libraries are not the user's code
            if !file.contains("site-packages") && !file.contains("lib/python") && !file.starts_with('<') {
                py = Some((file, l));
            }
            continue;
        }
        if !line.starts_with(' ') && is_python_exception(t) {
            if let Some((file, l)) = py.take() {
                push(Diag { file, line: l, col: 1, error: true, message: t.to_string() });
                continue;
            }
        }
        let found = paren_location(t)
            .filter(|(_, _, _, rest)| severity(rest).is_some())
            .or_else(|| colon_location(t));
        if let Some((file, l, col, rest)) = found {
            if !file.contains('.') {
                continue;
            }
            let error = match severity(rest) {
                Some(e) => e,
                None if file.ends_with(".go") && !rest.is_empty() => true,
                None => continue,
            };
            let message = if severity(rest).is_some() { message_of(rest) } else { rest.to_string() };
            push(Diag { file: file.to_string(), line: l, col, error, message });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(s: &str) -> (String, usize, usize, bool) {
        let d = parse(s);
        assert_eq!(d.len(), 1, "{d:?}");
        (d[0].file.clone(), d[0].line, d[0].col, d[0].error)
    }

    #[test]
    fn formats() {
        assert_eq!(one("error[E0425]: nope\n  --> src/main.rs:3:5\n"), ("src/main.rs".into(), 3, 5, true));
        assert_eq!(one("main.c:4:2: warning: unused"), ("main.c".into(), 4, 2, false));
        assert_eq!(one("./main.go:7:3: undefined: x"), ("./main.go".into(), 7, 3, true));
        assert_eq!(one("C:\\a\\P.cs(9,4): error CS1002: ; expected"), ("C:\\a\\P.cs".into(), 9, 4, true));
        assert_eq!(one("  File \"a.py\", line 2, in <module>\n    x\nNameError: x"), ("a.py".into(), 2, 1, true));
        assert!(parse("warning: `x` (bin) generated 1 warning\nServer at 127.0.0.1:8080").is_empty());
    }
}
