use eframe::egui::{self, Align, Color32, FontId, Layout, Pos2, Rect, ScrollArea, Sense, Ui, Vec2};

use crate::app::dialog::FolderPickerState;
use crate::app::{update, App, Message};

use crate::ui::icons::{self, Icon};
use crate::ui::theme::interface;
use crate::ui::widgets::{action_button, error_text, icon_button, plain_button};

pub fn folder_picker(app: &mut App, ui: &mut Ui, state: &FolderPickerState) {
    let color = interface(app);
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new("Выбери папку с музыкой").color(Color32::WHITE));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if icon_button(ui, 18.0, Icon::Close, Color32::WHITE, 0.0).clicked() {
                update(app, Message::DialogDismiss);
            }
        });
    });
    ui.label(
        egui::RichText::new(format!("Текущий путь: {}", state.current.display()))
            .size(12.0)
            .color(Color32::WHITE),
    );
    ui.add_space(4.0);
    ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
        ui.set_width(440.0);
        if state.current.parent().is_some() {
            if folder_row(ui, ".. (Назад)", false).clicked() {
                update(app, Message::FolderPickerUp);
            }
        }
        if state.loading {
            ui.label(egui::RichText::new("загрузка...").color(Color32::WHITE));
        }
        if let Some(error) = &state.error {
            error_text(ui, error);
        }
        for path in &state.entries {
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("?");
            if folder_row(ui, name, true).clicked() {
                update(app, Message::FolderPickerEnter(path.clone()));
            }
        }
    });
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        if action_button(ui, "Применить", color).clicked() {
            update(app, Message::FolderPickerApply);
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if plain_button(ui, "Отмена").clicked() {
                update(app, Message::DialogDismiss);
            }
        });
    });
}

fn folder_row(ui: &mut Ui, label: &str, folder: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 34.0), Sense::click());
    if response.hovered() {
        ui.painter()
            .rect_filled(rect, 2.0, Color32::from_rgba_unmultiplied(255, 255, 255, 14));
    }
    let mut x = rect.left() + 8.0;
    if folder {
        icons::paint(
            ui.painter(),
            Rect::from_center_size(Pos2::new(x + 9.0, rect.center().y), Vec2::splat(18.0)),
            Icon::Folder,
            Color32::WHITE,
            0.0,
        );
        x += 26.0;
    }
    ui.painter().text(
        Pos2::new(x, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        FontId::proportional(14.0),
        Color32::WHITE,
    );
    response
}
