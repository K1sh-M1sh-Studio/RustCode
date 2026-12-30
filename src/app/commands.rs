/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

use super::*;
use std::io::Read;

impl App {
    pub(crate) fn update_suggestions(&mut self) {
        self.all_suggestions.clear();
        let mut seen = std::collections::HashSet::new();

        for tab in &self.tabs {
            for word in tab.text.split(|c: char| !c.is_alphanumeric() && c != '_') {
                if word.len() > 2 && !seen.contains(word) {
                    seen.insert(word.to_string());
                    self.all_suggestions.push(word.to_string());
                }
            }
        }

        if let Some(root) = &self.root {
            if let Ok(entries) = std::fs::read_dir(root) {
                for entry in entries.flatten() {
                    if let Some(name) = entry.file_name().to_str() {
                        let word = name.split('.').next().unwrap_or(name);
                        if word.len() > 2 && !seen.contains(word) {
                            seen.insert(word.to_string());
                            self.all_suggestions.push(word.to_string());
                        }
                    }
                }
            }
        }
        self.all_suggestions.sort();
        self.all_suggestions.truncate(200);
    }

    pub(crate) fn run_command(&mut self, cmd_str: &str, is_build: bool) {
        if !self.trusted {
            self.status = self.loc.err_to_start.clone();
            return;
        }
        let Some(root) = &self.root else { return };

        let cmd = if cmd_str.is_empty() {
            let ext = self.tabs.get(self.active).map(|t| t.ext.as_str()).unwrap_or("");
            if ext == "rs" { if is_build { "cargo build".into() } else { "cargo run".into() } }
            else if ext == "py" { "python".into() }
            else if ext == "go" { "go run .".into() }
            else if ext == "c" || ext == "cpp" { "gcc main.c -o main && ./main".into() }
            else {
                self.status = self.loc.err_unknown_type.clone();
                return;
            }
        } else {
            cmd_str.to_string()
        };

        let mut command = if cfg!(windows) {
            let mut c = std::process::Command::new("cmd");
            c.args(["/C", cmd.as_str()]);
            c
        } else {
            let mut c = std::process::Command::new("sh");
            c.args(["-c", cmd.as_str()]);
            c
        };
        command.current_dir(root);
        let title = if is_build { &self.loc.compil_status_bar } else { &self.loc.start_status_bar };
        let title = format!("{title} {cmd}");
        self.run_process(command, &cmd, title);
    }

    /// Starts a process and streams its output to the "Output" panel.
    pub(crate) fn run_process(&mut self, mut command: std::process::Command, shown: &str, title: String) {
        if self.running {
            self.status = self.loc.running.clone();
            return;
        }
        self.output_log.clear();
        self.problems.clear();
        self.show_problems = false;
        self.output_log.push_str(&format!("> {shown}\n"));
        self.show_output = true;

        command
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped());
        // Own process group, so that "Stop" also ends the programs started by the command
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            command.process_group(0);
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x0800_0000);
        }

        let mut child = match command.spawn() {
            Ok(c) => c,
            Err(e) => {
                self.output_log.push_str(&format!("{}: {}\n", &self.loc.unsuccessfully_start, e));
                self.status = self.loc.unsuccessfully_start.clone();
                return;
            }
        };
        self.running = true;
        self.active_task_title = title;
        self.run_pid = Some(child.id());
        self.status = self.loc.running.clone();
        self.task_done_at = None;

        // The editor stays responsive: output is streamed by reader threads, and a waiter thread reports the exit
        let tx = self.tx.clone();
        let ctx = self.ctx.clone();
        let mut readers = Vec::new();
        if let Some(out) = child.stdout.take() {
            readers.push(spawn_reader(out, tx.clone(), ctx.clone()));
        }
        if let Some(err) = child.stderr.take() {
            readers.push(spawn_reader(err, tx.clone(), ctx.clone()));
        }
        thread::spawn(move || {
            let result = loop {
                match child.try_wait() {
                    Ok(Some(status)) => break Ok(status),
                    Ok(None) => thread::sleep(Duration::from_millis(40)),
                    Err(e) => break Err(e.to_string()),
                }
            };
            for r in readers {
                let _ = r.join();
            }
            let _ = tx.send(Msg::RunDone { result });
            ctx.request_repaint();
        });

    }

    /// Stops the running command together with the programs it started.
    pub(crate) fn stop_command(&mut self) {
        if let Some(pid) = self.run_pid {
            kill_tree(pid);
        }
    }
}

fn kill_tree(pid: u32) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let _ = std::process::Command::new("taskkill")
            .args(["/PID", &pid.to_string(), "/T", "/F"])
            .creation_flags(0x0800_0000)
            .output();
    }
    #[cfg(unix)]
    {
        let _ = std::process::Command::new("kill").args(["-TERM", "--", &format!("-{pid}")]).status();
    }
}

/// Returns the valid UTF-8 part of `buf`; an incomplete character at the end stays in the buffer.
fn take_utf8(buf: &mut Vec<u8>) -> String {
    match std::str::from_utf8(buf) {
        Ok(s) => {
            let s = s.to_string();
            buf.clear();
            s
        }
        Err(e) if e.error_len().is_none() => {
            let n = e.valid_up_to();
            let s = String::from_utf8_lossy(&buf[..n]).into_owned();
            buf.drain(..n);
            s
        }
        Err(_) => {
            let s = String::from_utf8_lossy(buf).into_owned();
            buf.clear();
            s
        }
    }
}

fn spawn_reader<R: Read + Send + 'static>(mut r: R, tx: Sender<Msg>, ctx: egui::Context) -> thread::JoinHandle<()> {
    thread::spawn(move || {
        let mut buf = [0u8; 4096];
        let mut pending: Vec<u8> = Vec::new();
        loop {
            match r.read(&mut buf) {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    pending.extend_from_slice(&buf[..n]);
                    let text = take_utf8(&mut pending);
                    if !text.is_empty() {
                        let _ = tx.send(Msg::RunText(text));
                        ctx.request_repaint();
                    }
                }
            }
        }
        if !pending.is_empty() {
            let _ = tx.send(Msg::RunText(String::from_utf8_lossy(&pending).into_owned()));
            ctx.request_repaint();
        }
    })
}
