use eframe::egui::{self, Align2, Color32, RichText, Stroke, Ui, Vec2};

use crate::app::dialog::DeleteTrackState;
use crate::app::{update, App, Message};
use crate::ui::theme::interface;
use crate::ui::widgets::action_button;

/**
 * Подтверждение удаления. Окно — `Area`, а не `Window` с заданным размером: тогда его ширина
 * складывается из кнопок и отступов, а высота — из текста и кнопок, без подгонки числами.
 */
pub fn delete_track(app: &mut App, ui: &mut Ui, _state: &DeleteTrackState) {
    let color = interface(app);
    egui::Area::new(egui::Id::unique("delete_track_dialog"))
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .show(ui.ctx(), |ui| {
            egui::Frame::NONE
                .fill(Color32::BLACK)
                .stroke(Stroke::new(1.0, Color32::WHITE))
                .inner_margin(egui::Margin {
                    left: 10,
                    right: 10,
                    top: 10,
                    bottom: 10,
                })
                .show(ui, |ui| {
                    ui.vertical_centered(|ui| {
                        ui.label(RichText::new("Удалить?").color(Color32::WHITE));
                    });
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 0.0;
                        if action_button(ui, "Да", color).clicked() {
                            update(app, Message::DeleteTrackConfirm);
                        }
                        if action_button(ui, "Нет", color).clicked() {
                            update(app, Message::DeleteTrackCancel);
                        }
                    });
                });
        });
}
