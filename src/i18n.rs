/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    En,
    Ru,
    Uk,
}

impl Default for Language {
    fn default() -> Self {
        Self::from_system()
    }
}

impl Language {
    pub fn from_system() -> Self {
        if let Some(locale) = sys_locale::get_locale() {
            if locale.to_lowercase().starts_with("ru") {
                return Language::Ru;
            }
        }
        Language::En
    }

    pub fn label(&self) -> &'static str {
        match self {
            Language::En => "English",
            Language::Ru => "Русский",
            Language::Uk => "Україський"
        }
    }
}

#[allow(dead_code)]
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)] // This is necessary so that Rust doesn’t panic when a translation string is missing and simply substitutes an empty string.
pub struct Loc {
    pub ready: String,
    pub running: String,
    pub stop_run: String,
    pub loading: String,
    pub menu: String,
    pub small_screen: String,
    pub small_screen_hint: String,
    pub small_screen_ok: String,
    pub pick_file_title: String,
    pub pick_folder_title: String,
    pub pick_save_title: String,
    pub pick_choose_folder: String,
    pub pick_up: String,
    pub pick_home: String,
    pub pick_storage: String,
    pub pick_file_name: String,
    pub pick_save: String,
    pub pick_cancel: String,
    pub pick_empty: String,
    pub pick_error: String,
    pub edit: String,
    pub status_ln: String,
    pub status_ch: String,
    pub well_done: String,
    pub settings_auto_save: String,
    pub settings_theme: String,
    pub settings_language: String,
    pub big_file_error: String,
    pub err_to_open: String,
    pub cannot_be_save: String,
    pub save: String,
    pub err_save: String,
    pub err_create_a_file: String,
    pub uncorrect_name: String,
    pub err_to_create: String,
    pub err_to_start: String,
    pub err_unknown_type: String,
    pub successfully_start: String,
    pub unsuccessfully_start: String,
    pub git_ready: String,
    pub git_error: String,
    pub err_start_terminal: String,
    pub new_file: String,
    pub new_folder: String,
    pub folder_not_open: String,
    pub open_folder: String,
    pub update: String,
    pub git_turn_off: String,
    pub open_a_folder: String,
    pub trust_folder: String,
    pub not_git_repo: String,
    pub init_repo: String,
    pub branch: String,
    pub new_branch: String,
    pub create: String,
    pub commit_msg: String,
    pub history: String,
    pub in_index: String,
    pub remove_from_index: String,
    pub changes: String,
    pub cancel_changes: String,
    pub unnamed: String,
    pub limited_mode: String,
    pub file: String,
    pub open_file: String,
    pub btn_settings: String,
    pub btn_store: String,
    pub view: String,
    pub sidebar: String,
    pub terminal: String,
    pub output: String,
    pub start_bar: String,
    pub start_btn: String,
    pub compil: String,
    pub reference: String,
    pub about: String,
    pub report_a_bug: String,
    pub spaces: String,
    pub output_text: String,
    pub clearning_btn: String,
    pub hide_btn: String,
    pub terminal_text: String,
    pub err_trust_terminal: String,
    pub welcome_cap: String,
    pub welcome_text: String,
    pub about_text_1: String,
    pub about_text_2: String,
    pub about_text_3: String,
    pub unsaved: String,
    pub unsaved_text: String,
    pub save_unsaved_btn: String,
    pub unsave_unsaved_btn: String,
    pub cancel_btn: String,
    pub store_text: String,
    pub appear_leter: String,
    pub search_replace: String,
    pub search: String,
    pub replace: String,
    pub find_below: String,
    pub found: String,
    pub nothing_found: String,
    pub replace_btn: String,
    pub replace_all: String,
    pub replaced: String,
    pub go_to_line: String,
    pub line: String,
    pub go_btn: String,
    pub unsaved_confirm: String,
    pub unsave_confirm: String,
    pub cancel: String,
    pub unsaved_scripts_name: String,
    pub btn_yes: String,
    pub btn_no: String,
    pub trust_folder_text: String,
    pub editing: String,
    pub checkbox_subfolders: String,
    pub to_trust: String,
    pub limited_mod_btn: String,
    pub settings_window: String,
    pub user: String,
    pub project: String,
    pub settings_font_size: String,
    pub settings_tab_size: String,
    pub settings_insert_spaces: String,
    pub settings_word_wrap: String,
    pub settings_line_numbers: String,
    pub settings_indent_guides: String,
    pub terminal_shell: String,
    pub build_command: String,
    pub run_command: String,
    pub revoke_trust: String,
    pub trust_project: String,
    pub save_button_an_file: String,
    pub open_file_button_an_file: String,
    pub save_all: String,
    pub save_all_button: String,
    pub error_autosave: String,
    pub ctx_undo: String,
    pub ctx_redo: String,
    pub ctx_cut: String,
    pub ctx_copy: String,
    pub ctx_paste: String,
    pub ctx_delete: String,
    pub ctx_select_all: String,
    pub ctx_find: String,
    pub ctx_go_to_line: String,
    pub push_failed_title: String,
    pub push_failed_text: String,
    pub push_force_hint: String,
    pub push_continue_anyway: String,
    pub update_git_btn_hover: String,
    pub update_btn_hover: String,
    pub report_a_bug_btn_down: String,
    pub qa_engineer: String,
    pub warning_start: String,
    pub git_branch_text: String,
    pub incoming_changes: String,
    pub outgoing_changes: String,
    pub start_btn_hover: String,
    pub compil_hover: String,
    pub idea_button: String,
    pub idea_hover: String,
    pub known_bugs: String,
    pub todo_title: String,
    pub todo_empty: String,
    pub todo_scanning: String,
    pub todo_need_folder: String,
    pub todo_filter_hint: String,
    pub todo_refresh_hover: String,
    pub detach_panel: String,
    pub dock_panel: String,
    pub task_logs: String,
    pub compil_status_bar: String,
    pub start_status_bar: String,
    pub rename_label: String,
    pub rename_text: String,
    pub confirm_delete: String,
    pub delete_file_text: String,
    pub object_can_use: String,
    pub task_comp: String,
    pub ex_log: String,
    pub copy_text: String,
    pub rename_btn: String,
    pub name_already: String,
    pub update_btn_label: String,
    pub update_available: String,
    pub update_hover: String,
    pub update_check: String,
    pub update_latest: String,
    pub update_failed: String,
    pub update_checking: String
}

impl Loc {
    pub fn load(lang: Language) -> Self {
        let raw = match lang {
            Language::Ru => include_str!("../localization/ru.json"),
            Language::En => include_str!("../localization/en.json"),
            Language::Uk => include_str!("../localization/uk.json"),
        };
        serde_json::from_str(raw).expect("Invalid localization JSON")
    }
}
