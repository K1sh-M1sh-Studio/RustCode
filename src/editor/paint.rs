/* K1sh-M1sh Members - License MIT */
/* © 2026, K1sh-M1sh Members */

use eframe::egui::{self, pos2, Align2, Color32, FontId};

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

/// Wavy underline and a gutter dot for lines with errors or warnings; hovering shows the message.
pub fn problem_marks(
    ui: &egui::Ui,
    galley: &egui::Galley,
    galley_pos: egui::Pos2,
    gutter: Option<egui::Rect>,
    marks: &[(usize, bool, String)],
    id: egui::Id,
) {
    let clip = ui.clip_rect();
    let mut n = 1usize;
    let mut first_row = true;
    for row in &galley.rows {
        let line = n;
        let is_first = first_row;
        first_row = row.ends_with_newline;
        if row.ends_with_newline {
            n += 1;
        }
        let y_min = galley_pos.y + row.rect.min.y;
        let y_max = galley_pos.y + row.rect.max.y;
        if !is_first || y_max < clip.min.y || y_min > clip.max.y {
            continue;
        }
        let here: Vec<&(usize, bool, String)> = marks.iter().filter(|m| m.0 == line).collect();
        if here.is_empty() {
            continue;
        }
        let color = if here.iter().any(|m| m.1) {
            Color32::from_rgb(224, 82, 82)
        } else {
            Color32::from_rgb(214, 160, 40)
        };
        let start = row.glyphs.iter().find(|g| !g.chr.is_whitespace()).map_or(0.0, |g| g.pos.x);
        let x0 = galley_pos.x + start;
        let x1 = (galley_pos.x + row.rect.max.x).max(x0 + 24.0);
        let points: Vec<egui::Pos2> = (0..=((x1 - x0) / 3.0) as usize)
            .map(|i| pos2(x0 + i as f32 * 3.0, y_max - if i % 2 == 0 { 0.0 } else { 2.5 }))
            .collect();
        ui.painter().add(egui::Shape::line(points, egui::Stroke::new(1.0_f32, color)));

        let text = here.iter().map(|m| m.2.as_str()).collect::<Vec<_>>().join("\n");
        let under = egui::Rect::from_min_max(pos2(x0, y_max - 5.0), pos2(x1, y_max + 1.0));
        let _ = ui.interact(under, id.with(("problem", line)), egui::Sense::hover()).on_hover_text(&text);
        if let Some(g) = gutter {
            let center = pos2(g.min.x + 4.0, (y_min + y_max) / 2.0);
            ui.painter().circle_filled(center, 3.0, color);
            let dot = egui::Rect::from_center_size(center, egui::vec2(10.0, 10.0));
            let _ = ui.interact(dot, id.with(("problem_dot", line)), egui::Sense::hover()).on_hover_text(&text);
        }
    }
}
