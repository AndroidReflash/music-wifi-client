use desktop_core::settings::sql::write::{
    set_bool_default, set_render_mode_default,
    set_string_default, set_terminal_hotkeys_default,
};
use desktop_core::settings::{HotkeyAction, SettingsDbError};

use crate::constants::{
    SETTINGS_FIXED_ROWS, SETTINGS_ROW_AUTOPLAY,
    SETTINGS_ROW_COVER, SETTINGS_ROW_COVER_RENDER,
    SETTINGS_ROW_FOLDER, SETTINGS_ROW_GLOBAL_BINDINGS,
    SETTINGS_ROW_GLOBAL_HOTKEYS, SETTINGS_ROW_SERVER,
    SETTINGS_ROW_SOURCE, SETTINGS_ROW_VISUALIZER,
    SETTINGS_ROW_VISUALIZER_RENDER,
    SETTINGS_ROW_VISUALIZER_RING,
};
use crate::dialog::Dialog;

use super::runtime::App;

pub(crate) struct SettingsFlow;

impl SettingsFlow {
    pub(crate) fn open(app: &mut App) {
        app.dialog = Some(Dialog::Settings);
        app.settings_ui.selected = 0;
        app.settings_ui.first = 0;
    }

    pub(crate) fn save_error(
        app: &mut App,
        result: Result<(), SettingsDbError>,
    ) {
        if let Err(error) = result {
            app.error = Some(error.to_string());
        }
    }

    pub(crate) fn open_server_address(app: &mut App) {
        app.dialog = Some(Dialog::ServerAddress);
        app.settings_ui
            .open_server_input(&app.settings.server_address);
        app.error = None;
    }

    pub(crate) fn apply_server_address(app: &mut App) {
        app.settings.server_address = app
            .settings_ui
            .server_input
            .trim()
            .to_owned();
        Self::save_error(
            app,
            set_string_default(
                "server_address",
                &app.settings.server_address,
            ),
        );
        if !app.settings.is_local {
            app.sync_source();
        }
        app.dialog = Some(Dialog::Settings);
    }

    pub(crate) fn activate_row(app: &mut App) {
        if app.settings_ui.selected == SETTINGS_ROW_FOLDER {
            app.open_folder_picker();
            return;
        }
        if app.settings_ui.selected == SETTINGS_ROW_SOURCE {
            app.settings.is_local = !app.settings.is_local;
            Self::save_error(
                app,
                set_bool_default(
                    "is_local",
                    app.settings.is_local,
                ),
            );
            app.sync_source();
            return;
        }
        if app.settings_ui.selected == SETTINGS_ROW_SERVER {
            app.open_server_address();
            return;
        }
        if app.settings_ui.selected == SETTINGS_ROW_AUTOPLAY {
            app.settings.autoplay = !app.settings.autoplay;
            Self::save_error(
                app,
                set_bool_default(
                    "autoplay",
                    app.settings.autoplay,
                ),
            );
            app.playback.autoplay_pending =
                app.settings.autoplay;
            if app.settings.autoplay {
                app.maybe_autoplay();
            }
            return;
        }
        if app.settings_ui.selected == SETTINGS_ROW_GLOBAL_HOTKEYS {
            app.settings.hotkeys_global =
                !app.settings.hotkeys_global;
            Self::save_error(
                app,
                set_bool_default(
                    "hotkeys_global",
                    app.settings.hotkeys_global,
                ),
            );
            app.sync_global_hotkeys();
            return;
        }
        if app.settings_ui.selected
            == SETTINGS_ROW_GLOBAL_BINDINGS
        {
            app.open_global_hotkeys();
            return;
        }
        if app.settings_ui.selected == SETTINGS_ROW_VISUALIZER {
            app.settings.show_visualizer =
                !app.settings.show_visualizer;
            Self::save_error(
                app,
                set_bool_default(
                    "show_visualizer",
                    app.settings.show_visualizer,
                ),
            );
            return;
        }
        if app.settings_ui.selected
            == SETTINGS_ROW_VISUALIZER_RING
        {
            app.settings.visualizer_ring =
                !app.settings.visualizer_ring;
            Self::save_error(
                app,
                set_bool_default(
                    "visualizer_ring",
                    app.settings.visualizer_ring,
                ),
            );
            return;
        }
        if app.settings_ui.selected
            == SETTINGS_ROW_VISUALIZER_RENDER
        {
            app.settings.visualizer_render_mode =
                app.settings.visualizer_render_mode.next();
            Self::save_error(
                app,
                set_render_mode_default(
                    "visualizer_render_mode",
                    app.settings.visualizer_render_mode,
                ),
            );
            return;
        }
        if app.settings_ui.selected == SETTINGS_ROW_COVER {
            app.settings.show_cover_image =
                !app.settings.show_cover_image;
            Self::save_error(
                app,
                set_bool_default(
                    "show_cover_image",
                    app.settings.show_cover_image,
                ),
            );
            return;
        }
        if app.settings_ui.selected == SETTINGS_ROW_COVER_RENDER {
            app.settings.cover_render_mode =
                app.settings.cover_render_mode.next();
            Self::save_error(
                app,
                set_render_mode_default(
                    "cover_render_mode",
                    app.settings.cover_render_mode,
                ),
            );
            return;
        }
        let action_index = app
            .settings_ui
            .selected
            .saturating_sub(SETTINGS_FIXED_ROWS);
        if let Some(action) =
            HotkeyAction::ALL.get(action_index).copied()
        {
            app.dialog = Some(Dialog::HotkeyCapture(action));
        }
    }

    pub(crate) fn clear_binding(app: &mut App) {
        if app.settings_ui.selected < SETTINGS_FIXED_ROWS {
            return;
        }
        let action_index = app
            .settings_ui
            .selected
            .saturating_sub(SETTINGS_FIXED_ROWS);
        if let Some(action) =
            HotkeyAction::ALL.get(action_index).copied()
        {
            app.settings.terminal_hotkeys.remove(&action);
            Self::save_error(
                app,
                set_terminal_hotkeys_default(
                    &app.settings.terminal_hotkeys,
                ),
            );
        }
    }
}
