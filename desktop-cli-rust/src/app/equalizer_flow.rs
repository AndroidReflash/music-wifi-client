use desktop_core::settings::sql::write::set_equalizer_default;

use crate::view::View;

use super::runtime::App;

pub(crate) struct EqualizerFlow;

impl EqualizerFlow {
    pub(crate) fn open(app: &mut App) {
        app.view = View::Equalizer;
        app.equalizer.open();
    }

    pub(crate) fn move_selection(app: &mut App, delta: isize) {
        app.equalizer.move_selection(delta);
    }

    pub(crate) fn adjust(app: &mut App, delta: f32) {
        app.error = app.equalizer.adjust(
            delta,
            app.playback.player.as_ref(),
        );
        app.settings.equalizer = app.equalizer.gains.clone();
        if let Err(error) = set_equalizer_default(
            &app.settings.equalizer,
        ) {
            app.error = Some(error.to_string());
        }
    }

    pub(crate) fn reset(app: &mut App) {
        app.error = app.equalizer.reset(
            app.playback.player.as_ref(),
        );
        app.settings.equalizer = app.equalizer.gains.clone();
        if let Err(error) = set_equalizer_default(
            &app.settings.equalizer,
        ) {
            app.error = Some(error.to_string());
        }
    }
}
