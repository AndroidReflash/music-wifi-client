use eframe::egui::{self, Color32, Ui};

use crate::app::dialog::HotkeysCaptureState;
use crate::app::{update, App, Message};
use crate::settings::{HotkeyAction, HotkeyBinding};

use crate::ui::theme::interface;
use crate::ui::widgets::{action_button, muted_text, plain_button};

pub fn hotkeys(app: &mut App, ui: &mut Ui, state: &HotkeysCaptureState) {
    let color = interface(app);
    let current = app
        .settings
        .hotkeys
        .get(&state.action)
        .map(HotkeyBinding::to_string)
        .unwrap_or_else(|| "не назначена".to_owned());
    ui.vertical_centered(|ui| {
        ui.label(egui::RichText::new("Нажмите любую клавишу/сочетание клавиш").color(Color32::WHITE));
        ui.label(
            egui::RichText::new(format!("Действие: {}", hotkey_label(state.action)))
                .color(Color32::WHITE),
        );
        ui.label(egui::RichText::new(format!("Сейчас: {current}")).color(color));
        muted_text(ui, "Esc — отмена, любая другая — назначить");
        ui.add_space(8.0);
        if action_button(ui, "Убрать", color).clicked() {
            update(app, Message::HotkeyCaptured(None));
        }
        if plain_button(ui, "Отмена").clicked() {
            update(app, Message::DialogDismiss);
        }
    });
}

pub(super) fn hotkey_label(action: HotkeyAction) -> &'static str {
    match action {
        HotkeyAction::Shuffle => "Перемешать",
        HotkeyAction::Previous => "Предыдущий",
        HotkeyAction::PlayPause => "Воспроизведение",
        HotkeyAction::Next => "Следующий",
        HotkeyAction::Repeat => "Повторить",
        HotkeyAction::Rewind => "Назад на 5 секунд",
        HotkeyAction::Forward => "Вперёд на 5 секунд",
        HotkeyAction::VolumeDown => "Тише",
        HotkeyAction::VolumeUp => "Громче",
    }
}
