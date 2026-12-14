use eframe::egui::{self, Align, Color32, Layout, Pos2, Rect, Sense, Stroke, Ui, Vec2};

use crate::app::dialog::ColorPickerState;
use crate::app::{update, App, Message};
use desktop_core::settings::palette::hsv_to_rgb;

use crate::ui::icons::Icon;
use crate::ui::theme::interface;
use crate::ui::widgets::{action_button, icon_button, plain_button};

pub fn color_picker(app: &mut App, ui: &mut Ui, state: &ColorPickerState) {
    let color = interface(app);
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new("Цветовая гамма").color(Color32::WHITE));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if icon_button(ui, 18.0, Icon::Close, Color32::WHITE, 0.0).clicked() {
                update(app, Message::DialogDismiss);
            }
        });
    });
    ui.horizontal(|ui| {
        sv_area(app, ui, state);
        ui.add_space(8.0);
        hue_area(app, ui, state);
    });
    let preview = state.hsv.to_theme();
    let (r, g, b, _) = preview.rgba();
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::hover());
        ui.painter().rect_filled(rect, 0.0, Color32::from_rgb(r, g, b));
        ui.painter()
            .rect_stroke(rect, 0.0, Stroke::new(1.0, Color32::WHITE), egui::StrokeKind::Inside);
        ui.add_space(10.0);
        ui.label(egui::RichText::new(preview.to_hex()).color(Color32::WHITE));
    });
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        if action_button(ui, "Применить", color).clicked() {
            update(app, Message::ColorPickerApply);
        }
        if plain_button(ui, "Отмена").clicked() {
            update(app, Message::ColorPickerCancel);
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if plain_button(ui, "Назад").clicked() {
                update(app, Message::ColorPickerCancel);
            }
        });
    });
}

fn sv_area(app: &mut App, ui: &mut Ui, state: &ColorPickerState) {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(260.0, 180.0), Sense::click_and_drag());
    let cols = 60usize;
    let rows = 40usize;
    for y in 0..rows {
        let v = 1.0 - y as f32 / (rows - 1) as f32;
        for x in 0..cols {
            let s = x as f32 / (cols - 1) as f32;
            let (r, g, b) = hsv_to_rgb(state.hsv.h, s, v);
            let cell = Rect::from_min_size(
                Pos2::new(
                    rect.left() + rect.width() * x as f32 / cols as f32,
                    rect.top() + rect.height() * y as f32 / rows as f32,
                ),
                Vec2::new(rect.width() / cols as f32 + 1.0, rect.height() / rows as f32 + 1.0),
            );
            ui.painter().rect_filled(cell, 0.0, Color32::from_rgb(r, g, b));
        }
    }
    let marker = Pos2::new(
        rect.left() + state.hsv.s * rect.width(),
        rect.top() + (1.0 - state.hsv.v) * rect.height(),
    );
    ui.painter().circle_stroke(marker, 6.0, Stroke::new(2.0, Color32::WHITE));
    ui.painter().circle_stroke(marker, 7.0, Stroke::new(1.0, Color32::BLACK));
    if response.dragged() || response.clicked() {
        if let Some(pos) = response.interact_pointer_pos() {
            let s = ((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0);
            let v = 1.0 - ((pos.y - rect.top()) / rect.height()).clamp(0.0, 1.0);
            update(app, Message::ColorPickerSvChanged(s, v));
        }
    }
    if response.drag_stopped() {
        update(app, Message::ColorPickerDragEnd);
    }
}

fn hue_area(app: &mut App, ui: &mut Ui, state: &ColorPickerState) {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(22.0, 180.0), Sense::click_and_drag());
    let strips = 120usize;
    for i in 0..strips {
        let y0 = rect.top() + rect.height() * i as f32 / strips as f32;
        let y1 = rect.top() + rect.height() * (i + 1) as f32 / strips as f32;
        let hue = 360.0 * i as f32 / strips as f32;
        let (r, g, b) = hsv_to_rgb(hue, 1.0, 1.0);
        ui.painter().rect_filled(
            Rect::from_min_max(Pos2::new(rect.left(), y0), Pos2::new(rect.right(), y1)),
            0.0,
            Color32::from_rgb(r, g, b),
        );
    }
    let y = rect.top() + (state.hsv.h.rem_euclid(360.0) / 360.0) * rect.height();
    ui.painter()
        .line_segment([Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)], Stroke::new(2.0, Color32::WHITE));
    if response.dragged() || response.clicked() {
        if let Some(pos) = response.interact_pointer_pos() {
            let h = ((pos.y - rect.top()) / rect.height()).clamp(0.0, 1.0) * 360.0;
            update(app, Message::ColorPickerHueChanged(h));
        }
    }
    if response.drag_stopped() {
        update(app, Message::ColorPickerDragEnd);
    }
}
