/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

//! Update check through GitHub releases. The request is made by the system `curl`
//! (no extra libraries), so on Android the check is switched off.

use super::*;
use crate::version;

const API_URL: &str = "https://api.github.com/repos/K1sh-M1sh-Studio/RustCode/releases/latest";
const RELEASES_URL: &str = "https://github.com/K1sh-M1sh-Studio/RustCode/releases";

#[derive(Clone)]
pub(crate) struct UpdateInfo {
    pub(crate) tag: String,
    pub(crate) url: String,
}

/// "v1.4.0" -> [1, 4, 0]; "1.3.0 (Release)" -> [1, 3, 0].
fn parse_ver(s: &str) -> Vec<u64> {
    let s = s.trim().trim_start_matches(|c: char| c == 'v' || c == 'V');
    let s: String = s.chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
    s.split('.').filter(|p| !p.is_empty()).map(|p| p.parse().unwrap_or(0)).collect()
}

fn is_newer(latest: &str, current: &str) -> bool {
    let (a, b) = (parse_ver(latest), parse_ver(current));
    if a.is_empty() {
        return false;
    }
    for i in 0..a.len().max(b.len()) {
        let x = a.get(i).copied().unwrap_or(0);
        let y = b.get(i).copied().unwrap_or(0);
        if x != y {
            return x > y;
        }
    }
    false
}

/// `Ok(Some(..))` - a newer release exists, `Ok(None)` - this is the latest version.
fn fetch_update() -> Result<Option<UpdateInfo>, String> {
    let mut cmd = std::process::Command::new("curl");
    cmd.args([
        "-sSL",
        "--max-time",
        "12",
        "-H",
        "Accept: application/vnd.github+json",
        "-H",
        "User-Agent: RustCode-update-check",
        "-w",
        "\n%{http_code}",
        API_URL,
    ])
    .stdin(std::process::Stdio::null())
    .stdout(std::process::Stdio::piped())
    .stderr(std::process::Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    let out = cmd.output().map_err(|e| format!("curl: {e}"))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(if err.is_empty() { "curl".to_string() } else { err });
    }
    let body = String::from_utf8_lossy(&out.stdout).to_string();
    let (json, code) = body.rsplit_once('\n').ok_or_else(|| "empty response".to_string())?;
    match code.trim() {
        "200" => {}
        "404" => return Ok(None),
        c => return Err(format!("HTTP {c}")),
    }
    let v: serde_json::Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
    let tag = v.get("tag_name").and_then(|t| t.as_str()).ok_or_else(|| "no tag_name".to_string())?;
    if !is_newer(tag, version::get_version()) {
        return Ok(None);
    }
    let url = v.get("html_url").and_then(|u| u.as_str()).unwrap_or(RELEASES_URL).to_string();
    Ok(Some(UpdateInfo { tag: tag.to_string(), url }))
}

impl App {
    pub(crate) fn start_update_check(&mut self, manual: bool) {
        if platform::IS_ANDROID {
            if manual {
                self.status = self.loc.update_failed.clone();
            }
            return;
        }
        if self.update_checking {
            return;
        }
        self.update_checking = true;
        if manual {
            self.status = self.loc.update_checking.clone();
        }
        let ctx = self.ctx.clone();
        self.bg(&ctx, move |tx| {
            let result = fetch_update();
            let _ = tx.send(Msg::Update { result, manual });
        });
    }

    /// The first check happens once, after the program has started.
    pub(crate) fn poll_updates(&mut self) {
        if !self.update_started {
            self.update_started = true;
            self.start_update_check(false);
        }
    }

    pub(crate) fn on_update_result(&mut self, result: Result<Option<UpdateInfo>, String>, manual: bool) {
        self.update_checking = false;
        match result {
            Ok(Some(info)) => {
                if manual {
                    self.status = format!("{} {}", self.loc.update_available, info.tag);
                }
                self.update = Some(info);
            }
            Ok(None) => {
                if manual {
                    self.status = self.loc.update_latest.clone();
                }
            }
            Err(e) => {
                if manual {
                    self.status = format!("{}: {e}", self.loc.update_failed);
                }
            }
        }
    }

    /// The "Update" button next to the window buttons; it opens the release page.
    pub(crate) fn update_button(&mut self, ui: &mut egui::Ui) {
        let Some(info) = self.update.clone() else { return };
        let text = RichText::new(&self.loc.update_btn_label).strong().color(Color32::from_rgb(0x3F, 0xB9, 0x50));
        let hover = format!("{} {}\n{}", self.loc.update_available, info.tag, self.loc.update_hover);
        if ui.add(egui::Button::new(text)).on_hover_text(hover).clicked() {
            platform::open_url(&info.url);
        }
        ui.add_space(8.0);
    }
}
