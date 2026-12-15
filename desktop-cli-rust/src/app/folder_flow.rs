use std::fs::remove_file;
use std::path::PathBuf;

use desktop_core::settings::sql::write::set_string_default;

use crate::dialog::Dialog;

use super::runtime::App;

pub(crate) struct FolderFlow;

impl FolderFlow {
    pub(crate) fn open_delete_confirm(app: &mut App) {
        let Some(index) = app.playback.selected else {
            app.error = Some("no track selected".to_owned());
            return;
        };
        app.dialog = Some(Dialog::DeleteConfirm(index));
    }

    pub(crate) fn confirm_delete(app: &mut App, index: usize) {
        app.dialog = None;
        let Some(track) = app.playback.tracks.get(index) else {
            return;
        };
        let path = track.track_url.clone();
        match remove_file(&path) {
            Ok(()) => {
                app.error = None;
            }
            Err(error) => {
                app.error = Some(format!(
                    "failed to delete track: {error}"
                ));
            }
        }
    }


    pub(crate) fn open_folder_picker(app: &mut App) {
        app.dialog = Some(Dialog::FolderPicker);
        app.settings_ui
            .open_folder_picker(&app.settings.folder_address);
        app.error = None;
        Self::request_folder_list(app);
    }

    pub(crate) fn request_folder_list(app: &mut App) {
        if let Some(error) =
            app.settings_ui.request_folder_list(&app.sender)
        {
            app.error = Some(error);
        }
    }

    pub(crate) fn folder_listed(
        app: &mut App,
        path: PathBuf,
        result: Result<Vec<PathBuf>, String>,
    ) {
        if app.dialog != Some(Dialog::FolderPicker) {
            return;
        }
        if let Some(error) =
            app.settings_ui.folder_listed(path, result)
        {
            app.error = Some(error);
        }
    }

    pub(crate) fn enter_folder_row(app: &mut App) {
        let Some(path) = app.settings_ui.selected_folder_entry()
        else {
            return;
        };
        Self::navigate_folder(app, path);
    }

    fn navigate_folder(
        app: &mut App,
        path: PathBuf,
    ) {
        app.settings_ui.folder_path = path;
        app.settings_ui.folder_entries.clear();
        app.settings_ui.folder_selected = 0;
        app.settings_ui.folder_first = 0;
        app.error = None;
        Self::request_folder_list(app);
    }

    pub(crate) fn apply_folder(app: &mut App) {
        let selected = app.settings_ui.folder_path.clone();
        app.settings.folder_address =
            selected.display().to_string();
        if let Err(error) = set_string_default(
            "folder_address",
            &app.settings.folder_address,
        ) {
            app.error = Some(error.to_string());
        }
        app.playback.handle.set_folder(
            app.settings.folder_address.clone(),
        );
        app.playback.tracks.clear();
        app.playback.filtered.clear();
        app.playback.selected = None;
        app.playback.first_visible = 0;
        app.cover.reset();
        app.playback.bands.clear();
        if let Some(player) = &app.playback.player {
            if let Err(error) =
                player.set_queue(Vec::new(), None)
            {
                app.error = Some(error.to_string());
            }
        }
        app.dialog = Some(Dialog::Settings);
    }
}
