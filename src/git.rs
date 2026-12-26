/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Clone, Debug)]
pub struct GitFile {
    pub x: char,
    pub y: char,
    pub path: String,
}

impl GitFile {
    pub fn staged(&self) -> bool {
        self.x != ' ' && self.x != '?' && self.x != '!'
    }
    pub fn unstaged(&self) -> bool {
        self.y != ' '
    }
    pub fn untracked(&self) -> bool {
        self.x == '?'
    }
}

#[derive(Clone, Default)]
pub struct GitState {
    pub top: PathBuf,
    pub prefix: String,
    pub branch: String,
    pub upstream: String,
    pub ahead: u32,
    pub behind: u32,
    pub files: Vec<GitFile>,
    pub branches: Vec<String>,
}

#[derive(Clone)]
pub enum Status {
    NotRepo,
    Repo(GitState),
    Error(String),
}

fn cmd(dir: &Path) -> Command {
    let mut c = Command::new("git");
    c.current_dir(dir)
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_OPTIONAL_LOCKS", "0");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    c
}

pub fn run(dir: &Path, args: &[&str]) -> Result<String, String> {
    let o = cmd(dir)
        .args(args)
        .output()
        .map_err(|e| format!("git not found or error starting: {e}"))?;
    let so = String::from_utf8_lossy(&o.stdout).to_string();
    let se = String::from_utf8_lossy(&o.stderr).to_string();
    if o.status.success() {
        Ok(if so.trim().is_empty() { se } else { so })
    } else {
        Err(if se.trim().is_empty() { so } else { se })
    }
}

fn num_after(s: &str, key: &str) -> u32 {
    s.find(key)
        .map(|i| {
            s[i + key.len()..]
                .chars()
                .take_while(|c| c.is_ascii_digit())
                .collect::<String>()
                .parse()
                .unwrap_or(0)
        })
        .unwrap_or(0)
}

pub fn status(root: &Path) -> Status {
    let out = match run(root, &["status", "--porcelain=v1", "-b", "-z"]) {
        Ok(o) => o,
        Err(e) => {
            return if e.contains("not a git repository") {
                Status::NotRepo
            } else {
                Status::Error(e)
            }
        }
    };
    let mut st = GitState::default();
    st.prefix = run(root, &["rev-parse", "--show-prefix"])
        .unwrap_or_default()
        .trim()
        .to_string();
    let top = run(root, &["rev-parse", "--show-toplevel"]).unwrap_or_default();
    st.top = if top.trim().is_empty() { root.to_path_buf() } else { PathBuf::from(top.trim()) };

    let mut it = out.split('\0');
    while let Some(e) = it.next() {
        if e.is_empty() {
            continue;
        }
        if let Some(h) = e.strip_prefix("## ") {
            if let Some(b) = h.strip_prefix("No commits yet on ") {
                st.branch = b.to_string();
            } else {
                let (name, rest) = match h.split_once("...") {
                    Some((n, r)) => (n, r),
                    None => (h, ""),
                };
                st.branch = name.to_string();
                st.upstream = rest.split(' ').next().unwrap_or("").to_string();
                st.ahead = num_after(rest, "ahead ");
                st.behind = num_after(rest, "behind ");
            }
            continue;
        }
        if e.len() < 4 || !e.is_char_boundary(3) {
            continue;
        }
        let b = e.as_bytes();
        let (x, y) = (b[0] as char, b[1] as char);
        if x == 'R' || x == 'C' || y == 'R' || y == 'C' {
            it.next();
        }
        st.files.push(GitFile { x, y, path: e[3..].to_string() });
    }

    st.branches = run(root, &["branch", "--format=%(refname:short)"])
        .unwrap_or_default()
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty() && !l.starts_with('('))
        .collect();
    Status::Repo(st)
}

#[derive(Clone)]
pub struct Commit {
    pub hash: String,
    pub parents: Vec<String>,
    pub author: String,
    pub email: String,
    pub date: String,
    pub refs: Vec<String>,
    pub subject: String,
    pub body: String,
}

#[derive(Clone)]
pub struct FileStat {
    pub added: String,
    pub removed: String,
    pub path: String,
}

/// A piece of a branch line inside one history row. `from` is the column at the start, `to` at the end.
pub struct Segment {
    pub from: usize,
    pub to: usize,
    pub part: Part,
    pub color: usize,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Part {
    Full,
    Top,
    Bottom,
}

pub struct GraphRow {
    pub col: usize,
    pub color: usize,
    pub segments: Vec<Segment>,
}

pub fn history(top: &Path, limit: usize) -> Result<Vec<Commit>, String> {
    let n = limit.to_string();
    let out = run(top, &[
        "log", "--date-order", "--decorate=full", "-n", &n,
        "--date=format:%d.%m.%Y %H:%M",
        "--pretty=format:%H%x1f%P%x1f%an%x1f%ae%x1f%ad%x1f%D%x1f%s%x1f%b%x1e",
        "--branches", "--remotes", "--tags", "HEAD", "--",
    ])?;
    Ok(out
        .split('\x1e')
        .filter_map(|rec| {
            let f: Vec<&str> = rec.trim_start().split('\x1f').collect();
            if f.len() != 8 {
                return None;
            }
            Some(Commit {
                hash: f[0].to_string(),
                parents: f[1].split_whitespace().map(str::to_string).collect(),
                author: f[2].to_string(),
                email: f[3].to_string(),
                date: f[4].to_string(),
                refs: f[5].split(", ").filter(|r| !r.is_empty()).map(str::to_string).collect(),
                subject: f[6].to_string(),
                body: f[7].trim().to_string(),
            })
        })
        .collect())
}

pub fn commit_files(top: &Path, hash: &str) -> Result<Vec<FileStat>, String> {
    let out = run(top, &[
        "-c", "core.quotepath=false", "show", "--numstat", "--format=",
        "--no-renames", "--diff-merges=first-parent", hash, "--",
    ])?;
    Ok(out
        .lines()
        .filter_map(|l| {
            let mut p = l.splitn(3, '\t');
            Some(FileStat {
                added: p.next()?.to_string(),
                removed: p.next()?.to_string(),
                path: p.next()?.to_string(),
            })
        })
        .collect())
}

/// Places commits (children before parents) into columns. Returns the rows and the number of columns.
pub fn graph(commits: &[Commit]) -> (Vec<GraphRow>, usize) {
    // Each lane waits for a certain commit and keeps its color
    let mut lanes: Vec<Option<(&str, usize)>> = Vec::new();
    let mut next_color = 0;
    let mut width = 1;
    let mut rows = Vec::with_capacity(commits.len());

    fn free_lane(lanes: &mut Vec<Option<(&str, usize)>>) -> usize {
        match lanes.iter().position(Option::is_none) {
            Some(i) => i,
            None => {
                lanes.push(None);
                lanes.len() - 1
            }
        }
    }

    for c in commits {
        let hash = c.hash.as_str();
        let waiting = lanes.iter().position(|l| matches!(l, Some((h, _)) if *h == hash));
        let col = waiting.unwrap_or_else(|| free_lane(&mut lanes));
        let color = match (waiting, &lanes[col]) {
            (Some(_), Some((_, color))) => *color,
            _ => {
                next_color += 1;
                next_color - 1
            }
        };

        let mut segments = Vec::new();
        for (i, lane) in lanes.iter_mut().enumerate() {
            let Some((h, lane_color)) = *lane else { continue };
            if h == hash {
                segments.push(Segment { from: i, to: col, part: Part::Top, color: lane_color });
                *lane = None;
            } else {
                segments.push(Segment { from: i, to: i, part: Part::Full, color: lane_color });
            }
        }

        for (n, parent) in c.parents.iter().enumerate() {
            let parent = parent.as_str();
            let existing = lanes.iter().enumerate().find_map(|(i, l)| match l {
                Some((h, color)) if *h == parent => Some((i, *color)),
                _ => None,
            });
            let (to, line_color) = match existing {
                Some(found) => found,
                None => {
                    let (to, line_color) = if n == 0 {
                        (col, color)
                    } else {
                        next_color += 1;
                        (free_lane(&mut lanes), next_color - 1)
                    };
                    lanes[to] = Some((parent, line_color));
                    (to, line_color)
                }
            };
            segments.push(Segment { from: col, to, part: Part::Bottom, color: line_color });
        }

        width = width.max(lanes.len()).max(col + 1);
        while matches!(lanes.last(), Some(None)) {
            lanes.pop();
        }
        rows.push(GraphRow { col, color, segments });
    }
    (rows, width)
}
