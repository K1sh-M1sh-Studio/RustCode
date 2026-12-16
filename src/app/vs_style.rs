/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

use eframe::egui::{self, Color32, CornerRadius, Stroke};

#[derive(Clone, Copy)]
pub struct Palette {
    pub chrome: Color32,
    pub tab_strip: Color32,
    pub panel: Color32,
    pub tab_active: Color32,
    pub tab_active_text: Color32,
    pub tab_inactive_text: Color32,
    pub status_bg: Color32,
    pub status_text: Color32,
    pub hover: Color32,
    pub border: Color32,
    pub text: Color32,
    pub run_green: Color32,
}

pub fn palette(dark: bool) -> Palette {
    if dark {
        Palette {
            chrome: Color32::from_rgb(0x2D, 0x2D, 0x30),
            tab_strip: Color32::from_rgb(0x25, 0x25, 0x26),
            panel: Color32::from_rgb(0x25, 0x25, 0x26),
            tab_active: Color32::from_rgb(0x2E, 0x8B, 0x57),
            tab_active_text: Color32::WHITE,
            tab_inactive_text: Color32::from_rgb(0xCC, 0xCC, 0xCC),
            status_bg: Color32::from_rgb(0x2E, 0x8B, 0x57),
            status_text: Color32::WHITE,
            hover: Color32::from_rgb(0x3E, 0x3E, 0x40),
            border: Color32::from_rgb(0x3F, 0x3F, 0x46),
            text: Color32::from_rgb(0xF1, 0xF1, 0xF1),
            run_green: Color32::from_rgb(0x4E, 0xC9, 0x4E),
        }
    } else {
        Palette {
            chrome: Color32::from_rgb(0xE9, 0xF5, 0xEC),
            tab_strip: Color32::from_rgb(0xCF, 0xE8, 0xD6),
            panel: Color32::from_rgb(0xF7, 0xFC, 0xF8),
            tab_active: Color32::from_rgb(0x2E, 0x8B, 0x57),
            tab_active_text: Color32::WHITE,
            tab_inactive_text: Color32::from_rgb(0x1E, 0x1E, 0x1E),
            status_bg: Color32::from_rgb(0x25, 0x6E, 0x45),
            status_text: Color32::WHITE,
            hover: Color32::from_rgb(0xC9, 0xE6, 0xD1),
            border: Color32::from_rgb(0xCC, 0xDB, 0xCF),
            text: Color32::from_rgb(0x1E, 0x1E, 0x1E),
            run_green: Color32::from_rgb(0x1E, 0x8A, 0x1E),
        }
    }
}

pub fn apply(ctx: &egui::Context, dark: bool) {
    let pal = palette(dark);
    let mut v = if dark { egui::Visuals::dark() } else { egui::Visuals::light() };
    let sq = CornerRadius::same(2);

    v.panel_fill = pal.panel;
    v.window_fill = pal.panel;
    v.extreme_bg_color = if dark { Color32::from_rgb(0x1E, 0x1E, 0x1E) } else { Color32::WHITE };
    v.faint_bg_color = pal.chrome;
    v.window_stroke = Stroke::new(1.0_f32, pal.border);
    v.window_corner_radius = sq;
    v.menu_corner_radius = sq;
    v.selection.bg_fill = if dark {
        Color32::from_rgb(0x26, 0x5E, 0x3B)
    } else {
        Color32::from_rgb(0xAD, 0xEB, 0xC2)
    };
    v.selection.stroke = Stroke::new(
        1.0_f32,
        if dark {
            Color32::from_rgb(0x4E, 0xC9, 0x70)
        } else {
            Color32::from_rgb(0x1E, 0x8A, 0x44)
        },
    );

    v.widgets.noninteractive.bg_fill = pal.panel;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, pal.border);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, pal.text);
    v.widgets.noninteractive.corner_radius = sq;

    v.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
    v.widgets.inactive.bg_stroke = Stroke::NONE;
    v.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, pal.text);
    v.widgets.inactive.corner_radius = sq;

    v.widgets.hovered.weak_bg_fill = pal.hover;
    v.widgets.hovered.bg_fill = pal.hover;
    v.widgets.hovered.bg_stroke = Stroke::NONE;
    v.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, pal.text);
    v.widgets.hovered.corner_radius = sq;

    v.widgets.active.weak_bg_fill = pal.hover;
    v.widgets.active.bg_fill = pal.hover;
    v.widgets.active.bg_stroke = Stroke::NONE;
    v.widgets.active.fg_stroke = Stroke::new(1.0_f32, pal.text);
    v.widgets.active.corner_radius = sq;

    v.widgets.open.weak_bg_fill = pal.hover;
    v.widgets.open.corner_radius = sq;

    ctx.style_mut(|s| {
        s.visuals = v;
        s.animation_time = 0.1;
        if crate::platform::IS_ANDROID {
            crate::platform::touch_style(s);
        }
    });
}

/* Мне нравиться стиль Visual Studio, так что, я решил его не много скопировать, но вставить свой родной цвет - зелённый! */
