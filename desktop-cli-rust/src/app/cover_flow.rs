use super::runtime::App;

pub(crate) struct CoverFlow;

impl CoverFlow {
    pub(crate) fn maybe_load(app: &mut App) {
        let index = app.playback.current_track_index();
        let error = app.cover.maybe_load(
            app.settings.show_cover_image,
            index,
            &app.playback.tracks,
            &app.sender,
        );
        if let Some(error) = error {
            app.error = Some(error);
        }
    }
}
