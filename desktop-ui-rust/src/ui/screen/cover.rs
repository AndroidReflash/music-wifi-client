use std::f32::consts::PI;

use eframe::egui::{self, Color32, ColorImage, Painter, Pos2, Rect, Shape, Stroke, TextureOptions, Ui, Vec2};

use crate::app::App;

use crate::ui::icons::{self, Icon};
use crate::ui::theme::alpha;

use super::visualizer;

pub fn draw(ui: &mut Ui, app: &mut App, rect: Rect, interface: Color32) {
    let current = app.current_track_index();
    let cover_visible = app.settings.show_cover_image
        && matches!(
            (app.cover.image.as_ref(), current, app.cover.for_index),
            (Some(_), Some(current), Some(for_index)) if for_index == current
        );
    let note_visible = !cover_visible && !app.settings.show_cover && !app.settings.show_visualizer;

    let painter = ui.painter().with_clip_rect(rect);
    let center = rect.center();

    if note_visible {
        icons::paint(
            &painter,
            Rect::from_center_size(center, Vec2::splat(rect.width().min(rect.height()) * 0.55)),
            Icon::Note,
            interface,
            0.0,
        );
    }

    if cover_visible {
        if let (Some(current), Some(for_index)) = (current, app.cover.for_index) {
            if for_index == current && app.cover.texture_for != Some(current) {
                if let Some(image) = app.cover.image.as_ref() {
                    let color_image = ColorImage::from_rgba_unmultiplied(
                        [image.width, image.height],
                        &image.pixels,
                    );
                    let texture = ui.ctx().load_texture(
                        format!("cover-{current}"),
                        color_image,
                        TextureOptions::LINEAR,
                    );
                    app.cover.texture = Some(texture);
                    app.cover.texture_for = Some(current);
                }
            }
        }
        if let (Some(texture), Some(image)) = (app.cover.texture.as_ref(), app.cover.image.as_ref()) {
            let side = rect.width().min(rect.height());
            let image_rect = Rect::from_center_size(center, Vec2::splat(side)).shrink(1.0);
            let uv = square_crop_uv(image.width as f32, image.height as f32);
            painter.image(texture.id(), image_rect, uv, Color32::WHITE);
        }
    }

    if app.settings.show_cover {
        draw_vinyl(&painter, rect, center, interface, app.settings.cover_small, app.playback.spin_deg);
    }

    visualizer::draw(ui, app, rect, center, interface);
}

fn draw_vinyl(painter: &Painter, rect: Rect, center: Pos2, color: Color32, small: bool, spin_deg: f32) {
    let share = if small { 0.45 } else { 1.0 };
    let side = rect.width().min(rect.height()) * share;
    let thin = 1.0;
    let stroke = Stroke::new(thin, color);

    painter.circle_stroke(center, side * 0.48, Stroke::new(thin * 1.5, color));
    painter.circle_stroke(center, side * 0.16, Stroke::new(thin * 1.5, color));
    painter.circle_stroke(center, side * 0.03, stroke);

    for share in [0.28_f32, 0.34, 0.40] {
        let radius = side * share;
        draw_arc(painter, center, radius, spin_deg + 225.0 - 22.5, 45.0, stroke);
        draw_arc(painter, center, radius, spin_deg + 45.0 - 22.5, 45.0, stroke);
    }
    let _ = alpha(color, 255);
}

fn square_crop_uv(width: f32, height: f32) -> Rect {
    if width <= 0.0 || height <= 0.0 {
        return Rect::from_min_max(Pos2::ZERO, egui::pos2(1.0, 1.0));
    }
    if width > height {
        let inset = (width - height) / (2.0 * width);
        Rect::from_min_max(egui::pos2(inset, 0.0), egui::pos2(1.0 - inset, 1.0))
    } else if height > width {
        let inset = (height - width) / (2.0 * height);
        Rect::from_min_max(egui::pos2(0.0, inset), egui::pos2(1.0, 1.0 - inset))
    } else {
        Rect::from_min_max(Pos2::ZERO, egui::pos2(1.0, 1.0))
    }
}

fn draw_arc(painter: &Painter, center: Pos2, radius: f32, start_deg: f32, sweep_deg: f32, stroke: Stroke) {
    let steps = 24;
    let points = (0..=steps)
        .map(|i| {
            let a = (start_deg + sweep_deg * i as f32 / steps as f32) * PI / 180.0;
            center + Vec2::new(a.cos(), a.sin()) * radius
        })
        .collect();
    painter.add(Shape::line(points, stroke));
}
