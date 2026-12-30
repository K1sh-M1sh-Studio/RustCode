/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

//! Extra fonts: bundled ones for Android, and a system font with Chinese characters.

use eframe::egui::{self, FontData, FontFamily};

#[cfg(target_os = "android")]
use eframe::egui::{FontId, TextStyle};

#[cfg(target_os = "android")]
static UI_FONT: &[u8] = include_bytes!("../assets/fonts/LiberationSans-Regular.ttf");

/// `(path, face index inside the font collection)`
const CJK_FONTS: &[(&str, u32)] = &[
    ("C:/Windows/Fonts/msyh.ttc", 0),
    ("C:/Windows/Fonts/simhei.ttf", 0),
    ("/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc", 2),
    ("/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc", 2),
    ("/usr/share/fonts/google-noto-cjk/NotoSansCJK-Regular.ttc", 2),
    ("/usr/share/fonts/truetype/wqy/wqy-microhei.ttc", 0),
    ("/System/Library/Fonts/Hiragino Sans GB.ttc", 0),
    ("/System/Library/Fonts/STHeiti Light.ttc", 0),
    ("/system/fonts/NotoSansCJK-Regular.ttc", 2),
];

/// Sets up the fonts. With `cjk`, a system Chinese font is added as a fallback.
pub fn install(ctx: &egui::Context, cjk: bool) {
    let mut fonts = egui::FontDefinitions::default();

    #[cfg(target_os = "android")]
    {
        let mut ui_data = FontData::from_static(UI_FONT);
        ui_data.tweak.scale = 1.08;
        fonts.font_data.insert("rustcode-ui".to_owned(), ui_data.into());
        if let Some(list) = fonts.families.get_mut(&FontFamily::Proportional) {
            list.insert(0, "rustcode-ui".to_owned());
        }
    }

    if cjk {
        let found = CJK_FONTS.iter().find_map(|&(path, index)| std::fs::read(path).ok().map(|b| (b, index)));
        if let Some((bytes, index)) = found {
            let mut data = FontData::from_owned(bytes);
            data.index = index;
            fonts.font_data.insert("cjk".to_owned(), data.into());
            for family in [FontFamily::Proportional, FontFamily::Monospace] {
                if let Some(list) = fonts.families.get_mut(&family) {
                    list.push("cjk".to_owned());
                }
            }
        }
    }
    ctx.set_fonts(fonts);

    #[cfg(target_os = "android")]
    ctx.all_styles_mut(|style| {
        style.text_styles.insert(TextStyle::Body, FontId::new(15.5, FontFamily::Proportional));
        style.text_styles.insert(TextStyle::Button, FontId::new(15.5, FontFamily::Proportional));
        style.text_styles.insert(TextStyle::Small, FontId::new(13.0, FontFamily::Proportional));
        style.text_styles.insert(TextStyle::Heading, FontId::new(20.0, FontFamily::Proportional));
        style.text_styles.insert(TextStyle::Monospace, FontId::new(15.0, FontFamily::Monospace));
    });
}
