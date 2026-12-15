use desktop_core::settings::sql::write::set_string_default;

use crate::view::View;

use super::runtime::App;

pub(crate) struct DevicesFlow;

impl DevicesFlow {
    pub(crate) fn open(app: &mut App) {
        app.view = View::Devices;
        app.devices.selected = 0;
        app.devices.first = 0;
        Self::refresh(app);
    }

    pub(crate) fn move_selection(app: &mut App, delta: isize) {
        app.devices.move_selection(delta);
    }

    pub(crate) fn refresh(app: &mut App) {
        if let Some(error) = app.devices.refresh(&app.sender) {
            app.error = Some(error);
        }
    }

    pub(crate) fn loaded(
        app: &mut App,
        result: Result<Vec<String>, String>,
    ) {
        if let Some(error) =
            app.devices.loaded(result, &app.settings.output_device)
        {
            app.error = Some(error);
        }
    }

    pub(crate) fn apply_selection(app: &mut App) {
        let name = app.devices.selected_name();
        let result = app
            .devices
            .apply_selected(app.playback.player.as_ref());
        match result {
            Some(error) => app.error = Some(error),
            None => {
                app.settings.output_device = name;
                if let Err(error) = set_string_default(
                    "output_device",
                    &app.settings.output_device,
                ) {
                    app.error = Some(error.to_string());
                    return;
                }
                app.error = None;
                app.view = View::Tracks;
            }
        }
    }
}
