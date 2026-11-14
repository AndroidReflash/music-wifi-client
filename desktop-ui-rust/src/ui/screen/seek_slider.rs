use eframe::egui::{self, Color32, Sense, Ui, Vec2};

use crate::app::{update, App, Message};

pub fn seek_slider(app: &mut App, ui: &mut Ui, interface: Color32) {
    let (pos, dur) = app.time_labels();
    let value = app.progress();
    let width = ui.available_width();

    ui.vertical(|ui| {
        ui.set_width(width);
        let (changed, released) = slider_bar(ui, Vec2::new(width, 24.0), value, interface);
        if let Some(fraction) = changed {
            update(app, Message::SeekChanged(fraction));
        }
        if released {
            update(app, Message::SeekReleased);
        }
        ui.add_space(2.0);
        ui.vertical_centered(|ui| {
            ui.label(
                egui::RichText::new(format!("{pos}/{dur}"))
                    .size(12.0)
                    .color(Color32::from_rgba_unmultiplied(255, 255, 255, 180)),
            );
        });
    });
}

pub fn slider_bar(ui: &mut Ui, size: Vec2, value: f32, interface: Color32) -> (Option<f32>, bool) {
    let (rect, response) = ui.allocate_exact_size(size, Sense::click_and_drag());
    let rail = egui::Rect::from_center_size(rect.center(), Vec2::new(rect.width(), 2.0));
    ui.painter().rect_filled(
        rail,
        1.0,
        Color32::from_rgba_unmultiplied(255, 255, 255, 64),
    );
    let v = value.clamp(0.0, 1.0);
    let filled = egui::Rect::from_min_size(
        rail.left_top(),
        Vec2::new(rail.width() * v, rail.height()),
    );
    ui.painter().rect_filled(filled, 1.0, interface);
    let x = rail.left() + rail.width() * v;
    ui.painter().circle_filled(egui::pos2(x, rail.center().y), 5.0, interface);

    let changed = if response.dragged() || response.clicked() {
        response
            .interact_pointer_pos()
            .map(|pointer| ((pointer.x - rail.left()) / rail.width()).clamp(0.0, 1.0))
    } else {
        None
    };
    let released = response.drag_stopped() || response.clicked();
    (changed, released)
}
