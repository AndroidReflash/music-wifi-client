use eframe::egui::{self, Align2, Ui, Vec2};

use crate::app::dialog::Dialog;
use crate::app::App;

use super::{dialogs, screen, widgets};

pub fn view(app: &mut App, ui: &mut Ui) {
    screen::layout(app, ui);

    let Some(dialog) = app.dialog.clone() else {
        return;
    };

    widgets::dim_background(ui);
    if let Dialog::DeleteTrack(state) = &dialog {
        dialogs::delete_track(app, ui, state);
        return;
    }
    let (size, title) = match &dialog {
        Dialog::ChangeIp(_) => (Vec2::new(470.0, 540.0), "Настройки"),
        Dialog::Equalizer(_) => (Vec2::new(520.0, 360.0), "Эквалайзер"),
        Dialog::FolderPicker(_) => (Vec2::new(520.0, 450.0), "Папка"),
        Dialog::ColorPicker(_) => (Vec2::new(330.0, 340.0), "Цветовая гамма"),
        Dialog::HotkeysCapture(_) => (Vec2::new(370.0, 260.0), "Горячая клавиша"),
        Dialog::DeleteTrack(_) => unreachable!(),
    };

    egui::Window::new(title)
        .id(egui::Id::unique("app_dialog")) // egui 0.37 id helper warning handled at callsite-level if needed
        .title_bar(false)
        .resizable(false)
        .collapsible(false)
        .fixed_size(size)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .show(ui.ctx(), |ui| {
            ui.set_width(size.x - 20.0);
            match &dialog {
                Dialog::ChangeIp(state) => dialogs::change_ip(app, ui, state),
                Dialog::Equalizer(state) => dialogs::equalizer(app, ui, state),
                Dialog::FolderPicker(state) => dialogs::folder_picker(app, ui, state),
                Dialog::ColorPicker(state) => dialogs::color_picker(app, ui, state),
                Dialog::HotkeysCapture(state) => dialogs::hotkeys(app, ui, state),
                Dialog::DeleteTrack(_) => unreachable!(),
            }
        });
}
