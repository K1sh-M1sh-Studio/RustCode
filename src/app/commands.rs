/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

//! Подсказки автодополнения и запуск/сборка проекта.

use super::*;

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

        self.output_log.clear();
        self.output_log.push_str(&format!("> {}\n", cmd));
        self.show_output = true;

        let output = if cfg!(windows) {
            std::process::Command::new("cmd").args(&["/C", &cmd]).current_dir(root).output()
        } else {
            std::process::Command::new("sh").args(&["-c", &cmd]).current_dir(root).output()
        };

        match output {
            Ok(out) => {
                let stdout = String::from_utf8_lossy(&out.stdout);
                self.output_log.push_str(&stdout);

                let stderr = String::from_utf8_lossy(&out.stderr);
                if !stderr.is_empty() {
                    self.output_log.push_str("\n--- STDERR ---\n");
                    self.output_log.push_str(&stderr);
                }

                let has_warnings = stdout.to_lowercase().contains("warning")
                    || stderr.to_lowercase().contains("warning");

                self.status = if !out.status.success() {
                    self.loc.unsuccessfully_start.clone()
                } else if has_warnings {
                    self.loc.warning_start.to_string()
                } else {
                    self.loc.successfully_start.clone()
                };
            }
            Err(e) => {
                self.output_log.push_str(&format!("{}: {}\n", &self.loc.unsuccessfully_start, e));
                self.status = self.loc.unsuccessfully_start.clone();
            }
        }
    }
}
