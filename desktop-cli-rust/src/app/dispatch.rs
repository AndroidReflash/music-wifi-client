use crossterm::event::{
    Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers,
};
use desktop_core::global_hotkeys::GlobalHotkeysState;
use desktop_core::settings::sql::write::{
    set_hotkeys_default, set_terminal_hotkeys_default,
};
use desktop_core::settings::HotkeyAction;

use crate::constants::{
    BOTTOM_BORDER, EQ_STEP_DB, LIST_TOP, SETTINGS_FIXED_ROWS,
};
use crate::dialog::Dialog;
use crate::keys;
use crate::ui;
use crate::view::View;

use super::runtime::App;

pub(crate) struct Dispatch;

impl Dispatch {
    pub(crate) fn handle_loop_input(
        app: &mut App,
        event: Event,
    ) {
        match event {
            Event::Key(key) => Self::handle_key(app, key),
            Event::Resize(width, height) => {
                app.frame.resize(width, height);
                app.renderer.invalidate();
            }
            _ => {}
        }
    }

    fn handle_key(app: &mut App, key: KeyEvent) {
        if key.kind != KeyEventKind::Press {
            return;
        }
        if key.modifiers.contains(KeyModifiers::CONTROL)
            && matches!(key.code, KeyCode::Char('c'))
        {
            app.running = false;
            return;
        }
        if let Some(dialog) = app.dialog {
            Self::key_dialog(app, dialog, key);
            return;
        }
        if app.playback.search_active {
            Self::key_search(app, key);
            return;
        }
        match app.view {
            View::Tracks => Self::key_tracks(app, key),
            View::Equalizer => Self::key_equalizer(app, key),
            View::Devices => Self::key_devices(app, key),
        }
    }

    fn key_tracks(app: &mut App, key: KeyEvent) {
        if Self::global_owns_key(app, &key) {
            return;
        }
        let use_global = Self::global_active(app);
        if !use_global {
            if let Some(action) = keys::action_for(
                &app.settings.terminal_hotkeys,
                &key,
            ) {
                app.run_action(action);
                return;
            }
        } else if keys::global_binding_from_event(&key)
            .is_some_and(|binding| {
                app.settings
                    .hotkeys
                    .values()
                    .any(|bound| bound == &binding)
            })
        {
            return;
        }
        if !key.modifiers.is_empty() {
            return;
        }
        match key.code {
            KeyCode::Up => app.move_selection(-1),
            KeyCode::Down => app.move_selection(1),
            KeyCode::PageUp => {
                let step = Self::track_page_step(app);
                app.move_selection(-step);
            }
            KeyCode::PageDown => {
                let step = Self::track_page_step(app);
                app.move_selection(step);
            }
            KeyCode::Home => app.select_first(),
            KeyCode::End => app.select_last(),
            KeyCode::Enter => app.play_selected(),
            KeyCode::Esc => app.running = false,
            KeyCode::Delete => app.open_delete_confirm(),
            KeyCode::F(2) => app.open_settings(),
            KeyCode::Char('/') => {
                app.playback.search_active = true;
            }
            KeyCode::Char(character) => {
                match character.to_ascii_lowercase() {
                    'e' => app.open_equalizer(),
                    'd' => app.open_devices(),
                    'q' => app.running = false,
                    _ => {}
                }
            }
            _ => {}
        }
    }

    fn global_active(app: &App) -> bool {
        app.settings.hotkeys_global
            && matches!(
                app.global_hotkeys_ui.state,
                GlobalHotkeysState::Active { .. }
            )
    }

    fn global_owns_key(app: &App, key: &KeyEvent) -> bool {
        if !Self::global_active(app) {
            return false;
        }
        let Some(binding) = keys::global_binding_from_event(key)
        else {
            return false;
        };
        app.settings
            .hotkeys
            .values()
            .any(|bound| bound == &binding)
    }

    fn key_search(app: &mut App, key: KeyEvent) {
        match key.code {
            KeyCode::Esc => {
                app.playback.search_active = false;
                app.playback.search_query.clear();
                app.playback.rebuild_filtered();
            }
            KeyCode::Enter => {
                app.playback.search_active = false;
            }
            KeyCode::Backspace => {
                app.playback.search_query.pop();
                app.playback.rebuild_filtered();
            }
            KeyCode::Char(character) => {
                if key.modifiers.contains(KeyModifiers::CONTROL)
                    || key.modifiers.contains(KeyModifiers::ALT)
                {
                    return;
                }
                app.playback.search_query.push(character);
                app.playback.rebuild_filtered();
            }
            _ => {}
        }
    }

    fn key_dialog(app: &mut App, dialog: Dialog, key: KeyEvent) {
        match dialog {
            Dialog::Settings => Self::key_settings(app, key),
            Dialog::GlobalHotkeys => {
                Self::key_global_hotkeys(app, key);
            }
            Dialog::DeleteConfirm(index) => {
                Self::key_delete_confirm(app, index, key);
            }
            Dialog::HotkeyCapture(action) => {
                Self::key_hotkey_capture(app, action, key);
            }
            Dialog::GlobalHotkeyCapture(action) => {
                Self::key_global_hotkey_capture(app, action, key);
            }
            Dialog::ServerAddress => {
                Self::key_server_address(app, key);
            }
            Dialog::FolderPicker => {
                Self::key_folder_picker(app, key);
            }
        }
    }

    fn key_delete_confirm(
        app: &mut App,
        index: usize,
        key: KeyEvent,
    ) {
        match key.code {
            KeyCode::Char('y') | KeyCode::Char('Y') | KeyCode::Enter => {
                app.confirm_delete(index);
            }
            KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
                app.dialog = None;
            }
            _ => {}
        }
    }

    fn key_settings(app: &mut App, key: KeyEvent) {
        let total = SETTINGS_FIXED_ROWS + HotkeyAction::ALL.len();
        match key.code {
            KeyCode::Up => {
                let current = app.settings_ui.selected as isize;
                app.settings_ui.selected =
                    (current - 1).clamp(0, (total - 1) as isize)
                        as usize;
            }
            KeyCode::Down => {
                let current = app.settings_ui.selected as isize;
                app.settings_ui.selected =
                    (current + 1).clamp(0, (total - 1) as isize)
                        as usize;
            }
            KeyCode::PageUp => {
                let step = Self::panel_page_step(app);
                let current = app.settings_ui.selected as isize;
                app.settings_ui.selected = (current - step)
                    .clamp(0, (total - 1) as isize)
                    as usize;
            }
            KeyCode::PageDown => {
                let step = Self::panel_page_step(app);
                let current = app.settings_ui.selected as isize;
                app.settings_ui.selected = (current + step)
                    .clamp(0, (total - 1) as isize)
                    as usize;
            }
            KeyCode::Home => app.settings_ui.selected = 0,
            KeyCode::End => app.settings_ui.selected = total - 1,
            KeyCode::Esc | KeyCode::F(2) => app.dialog = None,
            KeyCode::Enter => app.activate_setting_row(),
            KeyCode::Delete => app.clear_setting_binding(),
            _ => {}
        }
    }

    fn key_hotkey_capture(
        app: &mut App,
        action: HotkeyAction,
        key: KeyEvent,
    ) {
        if key.code == KeyCode::Esc && key.modifiers.is_empty() {
            app.dialog = Some(Dialog::Settings);
            return;
        }
        let Some(binding) = keys::single_binding_from_event(&key)
        else {
            app.error = Some("terminal hotkey must be a single key".to_owned());
            return;
        };
        let bindings = &mut app.settings.terminal_hotkeys;
        bindings.retain(|other, value| {
            *other == action || value != &binding
        });
        bindings.insert(action, binding);
        app.error = None;
        if let Err(error) = set_terminal_hotkeys_default(
            &app.settings.terminal_hotkeys,
        ) {
            app.error = Some(error.to_string());
        }
        app.dialog = Some(Dialog::Settings);
    }

    fn key_global_hotkeys(app: &mut App, key: KeyEvent) {
        let total = HotkeyAction::ALL.len();
        match key.code {
            KeyCode::Up => {
                let current =
                    app.global_hotkeys_ui.selected as isize;
                app.global_hotkeys_ui.selected = (current - 1)
                    .clamp(0, (total - 1) as isize)
                    as usize;
            }
            KeyCode::Down => {
                let current =
                    app.global_hotkeys_ui.selected as isize;
                app.global_hotkeys_ui.selected = (current + 1)
                    .clamp(0, (total - 1) as isize)
                    as usize;
            }
            KeyCode::PageUp => {
                let step = Self::panel_page_step(app);
                let current =
                    app.global_hotkeys_ui.selected as isize;
                app.global_hotkeys_ui.selected = (current - step)
                    .clamp(0, (total - 1) as isize)
                    as usize;
            }
            KeyCode::PageDown => {
                let step = Self::panel_page_step(app);
                let current =
                    app.global_hotkeys_ui.selected as isize;
                app.global_hotkeys_ui.selected = (current + step)
                    .clamp(0, (total - 1) as isize)
                    as usize;
            }
            KeyCode::Home => {
                app.global_hotkeys_ui.selected = 0;
            }
            KeyCode::End => {
                app.global_hotkeys_ui.selected = total - 1;
            }
            KeyCode::Enter => {
                if let Some(action) = HotkeyAction::ALL
                    .get(app.global_hotkeys_ui.selected)
                    .copied()
                {
                    app.begin_global_capture(action);
                }
            }
            KeyCode::Delete => {
                if let Some(action) = HotkeyAction::ALL
                    .get(app.global_hotkeys_ui.selected)
                    .copied()
                {
                    app.settings.hotkeys.remove(&action);
                    if let Err(error) = set_hotkeys_default(
                        &app.settings.hotkeys,
                    ) {
                        app.error = Some(error.to_string());
                    }
                    app.sync_global_hotkeys();
                }
            }
            KeyCode::Esc => {
                app.error = None;
                app.dialog = Some(Dialog::Settings);
            }
            _ => {}
        }
    }

    fn key_global_hotkey_capture(
        app: &mut App,
        _action: HotkeyAction,
        key: KeyEvent,
    ) {
        if key.code == KeyCode::Esc && key.modifiers.is_empty() {
            app.cancel_global_capture();
        }
    }

    fn key_server_address(app: &mut App, key: KeyEvent) {
        match key.code {
            KeyCode::Esc => {
                app.error = None;
                app.dialog = Some(Dialog::Settings);
            }
            KeyCode::Enter => {
                app.apply_server_address();
            }
            KeyCode::Backspace => {
                app.settings_ui.server_input.pop();
            }
            KeyCode::Char(character) => {
                if key.modifiers.contains(KeyModifiers::CONTROL)
                    || key.modifiers.contains(KeyModifiers::ALT)
                {
                    return;
                }
                app.settings_ui.server_input.push(character);
            }
            _ => {}
        }
    }

    fn key_folder_picker(app: &mut App, key: KeyEvent) {
        let total = app.folder_total_rows();
        match key.code {
            KeyCode::Up => {
                let current =
                    app.settings_ui.folder_selected as isize;
                app.settings_ui.folder_selected = (current - 1)
                    .clamp(0, (total.max(1) - 1) as isize)
                    as usize;
            }
            KeyCode::Down => {
                let current =
                    app.settings_ui.folder_selected as isize;
                app.settings_ui.folder_selected = (current + 1)
                    .clamp(0, (total.max(1) - 1) as isize)
                    as usize;
            }
            KeyCode::PageUp => {
                let step = Self::panel_page_step(app);
                let current =
                    app.settings_ui.folder_selected as isize;
                app.settings_ui.folder_selected = (current - step)
                    .clamp(0, (total.max(1) - 1) as isize)
                    as usize;
            }
            KeyCode::PageDown => {
                let step = Self::panel_page_step(app);
                let current =
                    app.settings_ui.folder_selected as isize;
                app.settings_ui.folder_selected = (current + step)
                    .clamp(0, (total.max(1) - 1) as isize)
                    as usize;
            }
            KeyCode::Home => app.settings_ui.folder_selected = 0,
            KeyCode::End => {
                app.settings_ui.folder_selected =
                    total.saturating_sub(1);
            }
            KeyCode::Enter => app.enter_folder_row(),
            KeyCode::Esc => {
                app.error = None;
                app.dialog = Some(Dialog::Settings);
            }
            KeyCode::Char('a') | KeyCode::Char('A') => {
                app.apply_folder();
            }
            KeyCode::Char('r') | KeyCode::Char('R') => {
                app.request_folder_list();
            }
            _ => {}
        }
    }

    fn key_equalizer(app: &mut App, key: KeyEvent) {
        if key.modifiers.contains(KeyModifiers::CONTROL)
            || key.modifiers.contains(KeyModifiers::ALT)
        {
            return;
        }
        match key.code {
            KeyCode::Up => app.move_eq(-1),
            KeyCode::Down => app.move_eq(1),
            KeyCode::Left => app.adjust_eq(-EQ_STEP_DB),
            KeyCode::Right => app.adjust_eq(EQ_STEP_DB),
            KeyCode::Esc => app.view = View::Tracks,
            KeyCode::Char('0') => app.reset_equalizer(),
            KeyCode::Char(character) => {
                match character.to_ascii_lowercase() {
                    'e' => app.view = View::Tracks,
                    'q' => app.running = false,
                    _ => {}
                }
            }
            _ => {}
        }
    }

    fn key_devices(app: &mut App, key: KeyEvent) {
        if key.modifiers.contains(KeyModifiers::CONTROL)
            || key.modifiers.contains(KeyModifiers::ALT)
        {
            return;
        }
        match key.code {
            KeyCode::Up => app.move_device(-1),
            KeyCode::Down => app.move_device(1),
            KeyCode::Enter => app.apply_device_selection(),
            KeyCode::Esc => app.view = View::Tracks,
            KeyCode::Char(character) => {
                match character.to_ascii_lowercase() {
                    'd' => app.view = View::Tracks,
                    'r' => app.refresh_devices(),
                    'q' => app.running = false,
                    _ => {}
                }
            }
            _ => {}
        }
    }

    fn track_page_step(app: &App) -> isize {
        let hint_rows =
            ui::hint_rows_for(app, app.frame.width());
        ui::track_rows(app, hint_rows) as isize
    }

    fn panel_page_step(app: &App) -> isize {
        let hint_rows =
            ui::hint_rows_for(app, app.frame.width());
        let rows = app
            .frame
            .height()
            .saturating_sub(hint_rows)
            .saturating_sub(LIST_TOP + BOTTOM_BORDER);
        rows.max(1) as isize
    }
}
