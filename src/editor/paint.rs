/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

//! Отрисовка поверх текстовой области: направляющие отступов и номера строк.

use eframe::egui::{self, pos2, Align2, Color32, FontId};

/// Вертикальные направляющие отступов.
pub fn indent_guides(
    ui: &egui::Ui,
    galley: &egui::Galley,
    galley_pos: egui::Pos2,
    fg: Color32,
    tab_size: usize,
    cw: f32,
) {
    let painter = ui.painter();
    let clip = ui.clip_rect();
    let guide_color = fg.gamma_multiply(0.15);
    let stroke = egui::Stroke::new(1.0_f32, guide_color);
    for row in &galley.rows {
        let y_min = galley_pos.y + row.rect.min.y;
        let y_max = galley_pos.y + row.rect.max.y;
        if y_max < clip.min.y || y_min > clip.max.y {
            continue;
        }

        let mut has_text = false;
        for glyph in &row.glyphs {
            if glyph.chr != ' ' && glyph.chr != '\t' {
                has_text = true;
                break;
            }
        }
        if !has_text {
            continue;
        }

        let mut leading_spaces = 0;
        for glyph in &row.glyphs {
            if glyph.chr == ' ' {
                leading_spaces += 1;
            } else if glyph.chr == '\t' {
                leading_spaces += tab_size;
            } else {
                break;
            }
        }
        let levels = leading_spaces / tab_size.max(1);
        for l in 1..=levels {
            let x = galley_pos.x + (l * tab_size) as f32 * cw;
            painter.vline(x, y_min..=y_max, stroke);
        }
    }
}

/// Номера строк в левой колонке (`gutter`).
pub fn line_numbers(
    ui: &egui::Ui,
    galley: &egui::Galley,
    galley_pos: egui::Pos2,
    gutter: egui::Rect,
    fg: Color32,
    font: &FontId,
    rh: f32,
) {
    let painter = ui.painter();
    let clip = ui.clip_rect();
    let col = fg.gamma_multiply(0.45);
    let mut n = 1usize;
    let mut newline = true;
    for row in &galley.rows {
        let y = galley_pos.y + row.rect.min.y;
        if newline {
            if y + rh >= clip.min.y && y <= clip.max.y {
                painter.text(pos2(gutter.max.x - 6.0, y), Align2::RIGHT_TOP, n.to_string(), font.clone(), col);
            }
            n += 1;
        }
        newline = row.ends_with_newline;
        if y > clip.max.y {
            break;
        }
    }
}
