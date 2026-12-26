/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

//! Files that can be run as programs: ask whether to run them or to edit them.

use super::*;
use crate::settings::LaunchChoice;
use std::io::Read;
use std::process::Command;

pub(crate) struct LaunchPrompt {
    path: PathBuf,
    can_edit: bool,
    remember: bool,
}

/// The key under which the choice is remembered, or `None` if the file cannot be run on this system.
fn launch_kind(path: &Path) -> Option<String> {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
    let known: &[&str] = if platform::IS_ANDROID {
        &["sh"]
    } else if cfg!(windows) {
        &["exe", "com", "bat", "cmd", "ps1", "vbs", "msi", "jar", "py", "sh"]
    } else {
        &["sh", "bash", "run", "appimage", "jar", "py"]
    };
    if known.contains(&ext.as_str()) {
        return Some(ext);
    }
    // Linux and macOS programs often have no extension
    #[cfg(all(unix, not(target_os = "android")))]
    {
        if is_executable(path) {
            let head = read_head(path);
            if head.starts_with(b"#!") || head.starts_with(b"\x7fELF") {
                return Some("program".into());
            }
        }
    }
    None
}

#[cfg(unix)]
fn is_executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(path).map_or(false, |m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

fn read_head(path: &Path) -> Vec<u8> {
    let mut buf = Vec::new();
    if let Ok(f) = std::fs::File::open(path) {
        let _ = f.take(8192).read_to_end(&mut buf);
    }
    buf
}

/// Compiled programs cannot be edited as text
fn is_binary(path: &Path) -> bool {
    read_head(path).contains(&0)
}

fn launch_command(path: &Path) -> Command {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
    let with = |program: &str, args: &[&str]| {
        let mut c = Command::new(program);
        c.args(args).arg(path);
        c
    };
    match ext.as_str() {
        "ps1" => with("powershell", &["-NoProfile", "-ExecutionPolicy", "RemoteSigned", "-File"]),
        "vbs" => with("cscript", &["//nologo"]),
        "msi" => with("msiexec", &["/i"]),
        "jar" => with("java", &["-jar"]),
        "py" => with(if cfg!(windows) { "python" } else { "python3" }, &[]),
        "sh" | "bash" | "run" => {
            #[cfg(unix)]
            {
                if !platform::IS_ANDROID && is_executable(path) {
                    // Runs with the interpreter from the first line of the script
                    return Command::new(path);
                }
            }
            with(if ext == "bash" { "bash" } else { "sh" }, &[])
        }
        // exe, com, bat, cmd, AppImage and programs without an extension
        _ => Command::new(path),
    }
}

impl App {
    /// Opening by the user (explorer, file dialog, drag and drop). Session restore and the like use `open_file`.
    pub(crate) fn open_file_by_user(&mut self, path: PathBuf) {
        // Programs are offered to run only from trusted folders
        if !self.trusted || !self.trust.is_trusted(&path) {
            self.open_file(path);
            return;
        }
        let Some(kind) = launch_kind(&path) else {
            self.open_file(path);
            return;
        };
        let can_edit = !is_binary(&path);
        match self.user.launch_choices.get(&kind).copied() {
            Some(LaunchChoice::Run) => self.launch_program(&path),
            Some(LaunchChoice::Edit) if can_edit => self.open_file(path),
            _ => self.launch_prompt = Some(LaunchPrompt { path, can_edit, remember: false }),
        }
    }

    pub(crate) fn is_launchable(&self, path: &Path) -> bool {
        launch_kind(path).is_some()
    }

    pub(crate) fn launch_program(&mut self, path: &Path) {
        if !self.trusted || !self.trust.is_trusted(path) {
            self.status = self.loc.err_to_start.clone();
            return;
        }
        let path = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
        let mut command = launch_command(&path);
        if let Some(dir) = path.parent() {
            command.current_dir(dir);
        }
        let title = format!("{} {}", self.loc.start_status_bar, name_of(&path));
        self.run_process(command, &path.display().to_string(), title);
    }

    pub(crate) fn dialog_launch(&mut self, ctx: &egui::Context) {
        let Some(mut p) = self.launch_prompt.take() else { return };
        let Some(kind) = launch_kind(&p.path) else { return };
        let (mut run, mut edit) = (false, false);
        let mut cancel = ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
        egui::Window::new(&self.loc.launch_title)
            .max_width(ctx.screen_rect().width() - 16.0)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.set_max_width(460.0);
                ui.label(RichText::new(name_of(&p.path)).monospace().strong());
                ui.label(&self.loc.launch_text);
                let what = if kind == "program" { String::new() } else { format!(" (.{kind})") };
                ui.checkbox(&mut p.remember, format!("{}{what}", self.loc.launch_remember));
                ui.horizontal(|ui| {
                    run = ui.button(&self.loc.launch_run).clicked();
                    if p.can_edit {
                        edit = ui.button(&self.loc.launch_edit).clicked();
                    }
                    cancel |= ui.button(&self.loc.cancel_btn).clicked();
                });
            });

        if (run || edit) && p.remember {
            let choice = if run { LaunchChoice::Run } else { LaunchChoice::Edit };
            self.user.launch_choices.insert(kind, choice);
            self.recompute();
            settings::save_json(&settings::user_settings_path(), &self.user);
        }
        if run {
            self.launch_program(&p.path);
        } else if edit {
            self.open_file(p.path);
        } else if !cancel {
            self.launch_prompt = Some(p);
        }
    }
}
