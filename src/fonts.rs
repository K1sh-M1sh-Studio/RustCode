/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

//! Fonts for Android: the default egui fonts look thin and jagged on phone screens,
//! so a regular-weight UI font and a code font with full Cyrillic coverage are bundled.

use eframe::egui::{self, FontData, FontFamily, FontId, TextStyle};

static UI_FONT: &[u8] = include_bytes!("../assets/fonts/LiberationSans-Regular.ttf");
static CODE_FONT: &[u8] = include_bytes!("../assets/fonts/DejaVuSansMono.ttf");

pub fn install(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();

    let mut ui_data = FontData::from_static(UI_FONT);
    ui_data.tweak.scale = 1.08;

    let mut code_data = FontData::from_static(CODE_FONT);
    code_data.tweak.scale = 1.08;

    fonts.font_data.insert("rustcode-ui".to_owned(), ui_data.into());
    fonts.font_data.insert("rustcode-code".to_owned(), code_data.into());

    if let Some(list) = fonts.families.get_mut(&FontFamily::Proportional) {
        list.insert(0, "rustcode-ui".to_owned());
    }
    /*
    if let Some(list) = fonts.families.get_mut(&FontFamily::Monospace) {
        list.insert(0, "rustcode-code".to_owned());
    }
    */
    ctx.set_fonts(fonts);

    ctx.all_styles_mut(|style| {
        style.text_styles.insert(TextStyle::Body, FontId::new(15.5, FontFamily::Proportional));
        style.text_styles.insert(TextStyle::Button, FontId::new(15.5, FontFamily::Proportional));
        style.text_styles.insert(TextStyle::Small, FontId::new(13.0, FontFamily::Proportional));
        style.text_styles.insert(TextStyle::Heading, FontId::new(20.0, FontFamily::Proportional));
        style.text_styles.insert(TextStyle::Monospace, FontId::new(15.0, FontFamily::Monospace));
    });
}
