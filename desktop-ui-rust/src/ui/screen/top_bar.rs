use eframe::egui::{
    self, Align, Align2, Color32, FontId, Frame, Layout, TextEdit, Ui, Vec2,
};

use crate::app::{update, App, Message};

use crate::ui::icons::Icon;
use crate::ui::widgets::icon_button;

pub fn top_bar(app: &mut App, ui: &mut Ui, _interface: Color32) {
    ui.set_min_height(60.0);
    if app.playback.search_active {
        search_bar(app, ui);
    } else {
        status_bar(app, ui);
    }
}

fn search_bar(app: &mut App, ui: &mut Ui) {
    ui.horizontal_centered(|ui| {
        ui.add_space(10.0);
        if icon_button(ui, 24.0, Icon::Search, Color32::WHITE, 0.0).clicked() {}
        ui.add_space(12.0);
        let close_width = 56.0;
        let width = (ui.available_width() - close_width).max(80.0);
        ui.add_sized(
            [width, 34.0],
            TextEdit::singleline(&mut app.playback.search_query)
                .font(FontId::proportional(16.0))
                .hint_text("Поиск треков...")
                .frame(Frame::NONE)
                .align(Align2::LEFT_CENTER),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add_space(10.0);
            if icon_button(ui, 24.0, Icon::Close, Color32::WHITE, 0.0).clicked() {
                update(app, Message::SearchToggled);
            }
        });
    });
}

fn status_bar(app: &mut App, ui: &mut Ui) {
    let count = app.playback.tracks.len();
    let current_index = app
        .playback
        .snapshot
        .as_ref()
        .and_then(|s| s.track_index)
        .map(|i| i as usize)
        .or(app.playback.selected_track);
    let current = current_index
        .map(|i| i + 1)
        .map(|n| format!("{n} / {count}"))
        .unwrap_or_else(|| format!("{count}"));

    let rect = ui.max_rect();
    let third = rect.width() / 3.0;
    let left = egui::Rect::from_min_size(rect.min, Vec2::new(third, rect.height()));
    let center = egui::Rect::from_min_size(egui::pos2(rect.left() + third, rect.top()), Vec2::new(third, rect.height()));
    let right = egui::Rect::from_min_size(egui::pos2(rect.left() + third * 2.0, rect.top()), Vec2::new(rect.width() - third * 2.0, rect.height()));

    ui.scope_builder(egui::UiBuilder::new().max_rect(left).layout(Layout::left_to_right(Align::Center)), |ui| {
        ui.add_space(10.0);
        if icon_button(ui, 24.0, Icon::Search, Color32::WHITE, 0.0).clicked() {
            update(app, Message::SearchToggled);
        }
    });
    ui.scope_builder(egui::UiBuilder::new().max_rect(center).layout(Layout::left_to_right(Align::Center)), |ui| {
        ui.add_space((ui.available_width() * 0.5 - 38.0).max(0.0));
        if icon_button(ui, 28.0, Icon::Menu, Color32::WHITE, 0.0).clicked() {
            update(app, Message::MenuPressed);
        }
        ui.add_space(10.0);
        if icon_button(ui, 28.0, Icon::Equalizer, Color32::WHITE, 0.0).clicked() {
            update(app, Message::EqualizerPressed);
        }
    });
    ui.scope_builder(egui::UiBuilder::new().max_rect(right).layout(Layout::right_to_left(Align::Center)), |ui| {
        ui.add_space(10.0);
        ui.label(
            egui::RichText::new(current)
                .size(20.0)
                .color(Color32::WHITE),
        );
    });
}
