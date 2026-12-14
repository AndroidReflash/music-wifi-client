use eframe::egui::{self, Color32, Ui};

use crate::app::dialog::HotkeysCaptureState;
use crate::app::{update, App, Message};
use desktop_core::settings::{HotkeyAction, HotkeyBinding};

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
        ui.label(egui::RichText::new("Нажмите клавишу или сочетание (до 3 клавиш)").color(Color32::WHITE));
        ui.label(
            egui::RichText::new(format!("Действие: {}", hotkey_label(state.action)))
                .color(Color32::WHITE),
        );
        ui.label(egui::RichText::new(format!("Сейчас: {current}")).color(color));
        if !state.pressed.is_empty() {
            let pressing = state
                .pressed
                .iter()
                .map(|key| key.display_name())
                .collect::<Vec<_>>()
                .join("+");
            ui.label(egui::RichText::new(format!("Зажато: {pressing}")).color(Color32::WHITE));
        }
        muted_text(
            ui,
            concat!(
                "Зажмите нужные клавиши и отпустите - назначение\n",
                "автоматически применится; Применять можно\n",
                "до трёх клавиш. Esc — отмена.",
            ),
        );
        muted_text(
            ui,
            concat!(
                "Назначать можно любые клавиши, кнопки-пары (например\n",
                "Ctrl) это разные кнопки; если такое сочетание используется,\n",
                "то с предыдущего оно снимается. Нельзя назначить: Esc (отмена);\n",
                "клавиши, не порождающие событий (например Fn);\n",
                "клавиши, которые не видит система или перехватывает ОС;\n",
                "У кнопок не меняется приоритет: например Tab выделяет\n",
                "элемент на рабочем столе - при активном выделении\n",
                "сочетание клавиш с ней нормально работать не будет.",
            ),
        );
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
