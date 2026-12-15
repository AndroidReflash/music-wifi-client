use desktop_core::global_hotkeys::{
    GlobalHotkeyNotice, GlobalHotkeysState,
};
use desktop_core::settings::sql::write::set_hotkeys_default;
use desktop_core::settings::{
    HotkeyAction, HotkeyBinding, MAX_COMBO_KEYS,
};

use crate::dialog::Dialog;
use crate::global_hotkeys;

use super::runtime::App;

pub(crate) struct HotkeysFlow;

impl HotkeysFlow {
    pub(crate) fn open(app: &mut App) {
        app.dialog = Some(Dialog::GlobalHotkeys);
        app.global_hotkeys_ui.selected = 0;
        app.global_hotkeys_ui.first = 0;
        app.error = None;
    }

    pub(crate) fn handle_notice(
        app: &mut App,
        notice: GlobalHotkeyNotice,
    ) {
        match notice {
            GlobalHotkeyNotice::Status(state) => {
                Self::handle_status(app, state);
            }
            GlobalHotkeyNotice::Action(action) => {
                app.run_action(action);
            }
            GlobalHotkeyNotice::Capture { key, pressed } => {
                app.handle_global_capture_key(key, pressed);
            }
        }
    }

    fn handle_status(
        app: &mut App,
        state: GlobalHotkeysState,
    ) {
        let unavailable = matches!(
            &state,
            GlobalHotkeysState::Unavailable(_)
        );
        app.global_hotkeys_ui.state = state;
        if unavailable
            && matches!(
                app.dialog,
                Some(Dialog::GlobalHotkeyCapture(_))
            )
        {
            Self::finish_capture(app);
            app.error = Some("unavailable".to_owned());
            app.dialog = Some(Dialog::GlobalHotkeys);
        }
    }

    pub(crate) fn sync(app: &mut App) {
        if app.settings.hotkeys_global
            && global_hotkeys::wayland_session()
        {
            app.global_hotkeys_ui.state =
                GlobalHotkeysState::Unavailable(
                    "unavailable".to_owned(),
                );
            return;
        }
        app.global_hotkeys_ui.handle.apply(
            app.settings.hotkeys_global,
            &app.settings.hotkeys,
        );
        if !app.settings.hotkeys_global {
            app.global_hotkeys_ui.state = GlobalHotkeysState::Off;
        }
    }

    pub(crate) fn begin_capture(
        app: &mut App,
        action: HotkeyAction,
    ) {
        if matches!(
            app.global_hotkeys_ui.state,
            GlobalHotkeysState::Unavailable(_)
        ) {
            app.error = Some("unavailable".to_owned());
            return;
        }
        app.global_hotkeys_ui.capture_pressed.clear();
        app.global_hotkeys_ui.capture_max.clear();
        app.global_hotkeys_ui.capture_committed = false;
        app.error = None;
        app.dialog = Some(Dialog::GlobalHotkeyCapture(action));
        app.global_hotkeys_ui.handle.start_capture();
    }

    pub(crate) fn cancel_capture(app: &mut App) {
        Self::finish_capture(app);
        app.error = None;
        app.dialog = Some(Dialog::GlobalHotkeys);
    }

    pub(crate) fn finish_capture(app: &mut App) {
        app.global_hotkeys_ui.handle.stop_capture();
        app.global_hotkeys_ui.capture_pressed.clear();
        app.global_hotkeys_ui.capture_max.clear();
        app.global_hotkeys_ui.capture_committed = false;
    }

    pub(crate) fn handle_capture_key(
        app: &mut App,
        key: desktop_core::settings::PhysicalKeyId,
        pressed: bool,
    ) {
        if !matches!(
            app.dialog,
            Some(Dialog::GlobalHotkeyCapture(_))
        ) {
            return;
        }
        if pressed && key.is_escape() {
            Self::cancel_capture(app);
            return;
        }
        if app.global_hotkeys_ui.capture_committed {
            return;
        }
        if pressed {
            if !app
                .global_hotkeys_ui
                .capture_pressed
                .insert(key)
            {
                return;
            }
            if app.global_hotkeys_ui.capture_pressed.len()
                > app.global_hotkeys_ui.capture_max.len()
            {
                app.global_hotkeys_ui.capture_max =
                    app.global_hotkeys_ui.capture_pressed.clone();
            }
            if app.global_hotkeys_ui.capture_max.len()
                >= MAX_COMBO_KEYS
            {
                Self::commit_capture(app);
            }
        } else {
            app.global_hotkeys_ui.capture_pressed.remove(&key);
            if !app.global_hotkeys_ui.capture_max.is_empty() {
                Self::commit_capture(app);
            }
        }
    }

    fn commit_capture(app: &mut App) {
        if app.global_hotkeys_ui.capture_committed {
            return;
        }
        let Some(Dialog::GlobalHotkeyCapture(action)) =
            app.dialog
        else {
            return;
        };
        let Some(binding) = HotkeyBinding::new(
            app.global_hotkeys_ui
                .capture_max
                .iter()
                .copied(),
        ) else {
            app.error = Some(
                "глобальная клавиша не распознана".to_owned(),
            );
            Self::finish_capture(app);
            app.dialog = Some(Dialog::GlobalHotkeys);
            return;
        };

        let replaced = binding.clone();
        app.settings
            .hotkeys
            .retain(|other, value| *other == action || *value != replaced);
        app.settings.hotkeys.insert(action, binding);
        app.global_hotkeys_ui.capture_committed = true;
        app.error = None;
        if let Err(error) =
            set_hotkeys_default(&app.settings.hotkeys)
        {
            app.error = Some(error.to_string());
        }
        Self::finish_capture(app);
        Self::sync(app);
        app.dialog = Some(Dialog::GlobalHotkeys);
    }
}
