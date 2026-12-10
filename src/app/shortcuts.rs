/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

//! Глобальные горячие клавиши.

use super::*;

impl App {
    pub(crate) fn shortcuts(&mut self, ctx: &egui::Context) {
        if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::Backtick)) {
            self.show_terminal = !self.show_terminal;
        }
        if self.term_focused { return; }

        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F1)) { self.show_about = true; }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F8)) { self.show_github = true; }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F2)) { self.show_settings = true; }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F5)) {
            let run_cmd = self.project.run_command.clone().unwrap_or_default();
            self.run_command(&run_cmd, false);
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F7)) {
            let build_cmd = self.project.build_command.clone().unwrap_or_default();
            self.run_command(&build_cmd, true);
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::S)) {
            self.save_all_tabs();
        }

        if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::F)) {
            self.show_find = true;
            self.focus_find = true;
            if let Some(tab) = self.tabs.get(self.active) {
                let id = egui::Id::new(("editor", tab.uid));
                if let Some((a, b)) = cursor_range(ctx, id) {
                    if a != b {
                        let slice = &tab.text[byte_idx(&tab.text, a)..byte_idx(&tab.text, b)];
                        if !slice.contains('\n') {
                            self.find_text = slice.to_string();
                        }
                    }
                }
            }
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::G)) {
            self.show_goto = true;
            self.focus_goto = true;
        }

        let cs = Modifiers::COMMAND.plus(Modifiers::SHIFT);
        if ctx.input_mut(|i| i.consume_key(cs, Key::G)) { self.show_side = true; self.side = Side::Git; }
        if ctx.input_mut(|i| i.consume_key(cs, Key::E)) { self.show_side = true; self.side = Side::Explorer; }
        if ctx.input_mut(|i| i.consume_key(cs, Key::O)) {
            if let Some(p) = rfd::FileDialog::new().pick_folder() { self.set_root(p); }
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::S)) { self.save_tab(self.active); }
        if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::O)) {
            if let Some(p) = rfd::FileDialog::new().pick_file() { self.open_file(p); }
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::W)) { self.request_close(self.active); }
        if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::B)) { self.show_side = !self.show_side; }
        if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::Comma)) { self.show_settings = true; } // Кома - запятая на украинском, или же буквально кома...
    }
}
