# 3. Languages and program localization
### Existing languages:
RustCode already includes languages such as English and Russian. You can edit the languages in the `localization/` folder.

Adding your own language is quite simple.

---

### Adding your own language:
1. Copy the localization JSON file from the `localization/` folder; you can choose any language you like.
2. Organize it - add your translation.
3. Go to the `i18n.rs` script and add your two‑letter language code to this file:
```rust
pub enum Language {
    En,
    Ru,
    /* YOUR LANGUAGE */
}
```
```rust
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
            Language::Ru => "Русский"
            /* YOUR LANGUAGE */
        }
    }
}
```
```rust
impl Loc {
    pub fn load(lang: Language) -> Self {
        let raw = match lang {
            Language::Ru => include_str!("../localization/ru.json"),
            Language::En => include_str!("../localization/en.json"),
            /* YOUR LANGUAGE */
        };
        serde_json::from_str(raw).expect("Invalid localization JSON")
    }
}
```
4. Fix the Dropdown in the settings:
```rust
                ui.push_id("settings_lang_combo", |ui| {
                    egui::ComboBox::from_label(&self.loc.settings_language)
                        .selected_text(s.language.label())
                        .show_ui(ui, |ui| {
                            if ui.selectable_value(&mut s.language, Language::Ru, Language::Ru.label()).changed() {
                                self.loc = Loc::load(Language::Ru);
                                changed = true;
                            }
                            if ui.selectable_value(&mut s.language, Language::En, Language::En.label()).changed() {
                                self.loc = Loc::load(Language::En);
                                changed = true;
                            }
                            if ui.selectable_value(&mut s.language, Language::/* YOUR LANGUAGE */, Language::/* YOUR LANGUAGE */.label()).changed() {
                                self.loc = Loc::load(Language::/* YOUR LANGUAGE */);
                                changed = true;
                            }
                        });
                });
```

After that, your localization is complete, you can use it!