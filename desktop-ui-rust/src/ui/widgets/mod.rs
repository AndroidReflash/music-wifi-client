use eframe::egui::{self, Align2, Color32, FontId, Rect, Response, Sense, Stroke, StrokeKind, Ui, Vec2};

use super::icons::{self, Icon};
use super::theme::alpha;

pub fn icon_button(ui: &mut Ui, size: f32, icon: Icon, color: Color32, aux: f32) -> Response {
    let side = size + 14.0;
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(side), Sense::click());
    if response.hovered() {
        ui.painter()
            .rect_filled(rect, 5.0, Color32::from_rgba_unmultiplied(255, 255, 255, 18));
    }
    icons::paint(ui.painter(), rect.shrink(7.0), icon, color, aux);
    response
}

pub fn action_button(ui: &mut Ui, label: &str, interface: Color32) -> Response {
    let width = (label.chars().count() as f32 * 8.0 + 24.0).max(90.0);
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 30.0), Sense::click());
    if response.hovered() {
        ui.painter()
            .rect_filled(rect, 0.0, Color32::from_rgba_unmultiplied(255, 255, 255, 16));
    }
    ui.painter()
        .rect_stroke(rect, 0.0, Stroke::new(1.0, interface), StrokeKind::Inside);
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(14.0),
        Color32::WHITE,
    );
    response
}

pub fn plain_button(ui: &mut Ui, label: &str) -> Response {
    let width = (label.chars().count() as f32 * 8.0 + 24.0).max(80.0);
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 30.0), Sense::click());
    if response.hovered() {
        ui.painter()
            .rect_filled(rect, 4.0, Color32::from_rgba_unmultiplied(255, 255, 255, 18));
    }
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(14.0),
        Color32::WHITE,
    );
    response
}

pub fn switch(ui: &mut Ui, value: bool, interface: Color32) -> bool {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(38.0, 20.0), Sense::click());
    let bg = if value {
        interface
    } else {
        Color32::from_rgb(90, 90, 90)
    };
    ui.painter().rect_filled(rect, 10.0, bg);
    let knob_x = if value {
        rect.right() - 10.0
    } else {
        rect.left() + 10.0
    };
    ui.painter()
        .circle_filled(egui::pos2(knob_x, rect.center().y), 7.0, Color32::WHITE);
    response.clicked()
}

pub fn switch_row(ui: &mut Ui, label: &str, value: bool, interface: Color32) -> bool {
    let mut toggled = false;
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(label).color(Color32::WHITE).size(14.0));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            toggled = switch(ui, value, interface);
        });
    });
    toggled
}

pub fn divider(ui: &mut Ui, height: f32, interface: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(1.0, height), Sense::hover());
    ui.painter().rect_filled(rect, 0.0, interface);
}

pub fn dim_background(ui: &Ui) {
    ui.painter().rect_filled(
        ui.ctx().viewport_rect(),
        0.0,
        Color32::from_rgba_unmultiplied(0, 0, 0, 175),
    );
}

pub fn row_background(painter: &egui::Painter, rect: Rect, selected: bool, hovered: bool, interface: Color32) {
    if hovered {
        painter.rect_filled(rect, 0.0, Color32::from_rgba_unmultiplied(255, 255, 255, 14));
    }
    if selected {
        painter.rect_stroke(rect, 0.0, Stroke::new(1.0, interface), StrokeKind::Inside);
    }
}

pub fn error_text(ui: &mut Ui, text: &str) {
    ui.label(
        egui::RichText::new(text)
            .size(12.0)
            .color(Color32::from_rgb(255, 115, 115)),
    );
}

pub fn muted_text(ui: &mut Ui, text: &str) {
    ui.label(
        egui::RichText::new(text)
            .size(11.0)
            .color(Color32::from_rgb(155, 155, 155)),
    );
}

pub fn hover_bg(color: Color32) -> Color32 {
    alpha(color, 30)
}
