use std::process;
use std::time::{SystemTime, UNIX_EPOCH};

use desktop_core::settings::sql::write::{
    set_bool_default, set_f32_default,
};
use desktop_core::settings::HotkeyAction;
use player_core::TrackData;

use super::runtime::App;

pub(crate) struct PlaybackFlow;

impl PlaybackFlow {
    pub(crate) fn run_action(app: &mut App, action: HotkeyAction) {
        match action {
            HotkeyAction::Shuffle => Self::toggle_shuffle(app),
            HotkeyAction::Previous => Self::previous_track(app),
            HotkeyAction::PlayPause => Self::play_pause(app),
            HotkeyAction::Next => Self::next_track(app),
            HotkeyAction::Repeat => Self::toggle_repeat(app),
            HotkeyAction::Rewind => Self::seek_by(app, false),
            HotkeyAction::Forward => Self::seek_by(app, true),
            HotkeyAction::VolumeDown => {
                Self::adjust_volume(app, false);
            }
            HotkeyAction::VolumeUp => {
                Self::adjust_volume(app, true);
            }
        }
    }

    pub(crate) fn move_selection(app: &mut App, delta: isize) {
        app.playback.move_selection(delta);
    }

    pub(crate) fn select_first(app: &mut App) {
        app.playback.select_first();
    }

    pub(crate) fn select_last(app: &mut App) {
        app.playback.select_last();
    }

    pub(crate) fn play_selected(app: &mut App) {
        app.error = app.playback.play_selected();
    }

    pub(crate) fn play_pause(app: &mut App) {
        app.error = app.playback.play_pause();
    }

    pub(crate) fn next_track(app: &mut App) {
        app.error = app.playback.next_track();
    }

    pub(crate) fn previous_track(app: &mut App) {
        app.error = app.playback.previous_track();
    }

    pub(crate) fn seek_by(app: &mut App, forward: bool) {
        app.error = app.playback.seek_by(forward);
    }

    pub(crate) fn adjust_volume(app: &mut App, up: bool) {
        app.error = app
            .playback
            .adjust_volume(&mut app.settings, up);
        if let Err(error) = set_f32_default(
            "volume",
            app.settings.volume,
        ) {
            app.error = Some(error.to_string());
        }
    }

    pub(crate) fn toggle_shuffle(app: &mut App) {
        app.error = app.playback.toggle_shuffle(&mut app.settings);
        if let Err(error) = set_bool_default(
            "shuffle",
            app.settings.shuffle,
        ) {
            app.error = Some(error.to_string());
        }
    }

    pub(crate) fn toggle_repeat(app: &mut App) {
        app.error = app.playback.toggle_repeat(&mut app.settings);
        if let Err(error) = set_bool_default(
            "repeat",
            app.settings.repeat,
        ) {
            app.error = Some(error.to_string());
        }
    }

    pub(crate) fn set_playlist(
        app: &mut App,
        tracks: Vec<TrackData>,
        error: Option<String>,
    ) {
        app.playback.tracks = tracks;
        app.playback.rebuild_filtered();
        app.cover.reset();
        let apply_error = app.playback.apply_queue();
        if let Some(error) = error.or(apply_error) {
            app.error = Some(error);
        }
        app.playback.refresh_snapshot();
        Self::maybe_autoplay(app);
    }

    pub(crate) fn maybe_autoplay(app: &mut App) {
        if !app.playback.autoplay_pending
            || app.playback.tracks.is_empty()
        {
            return;
        }
        let Some(player) = app.playback.player.clone() else {
            return;
        };
        let playing = app
            .playback
            .snapshot
            .as_ref()
            .and_then(|snapshot| snapshot.track_index)
            .is_some();
        if playing {
            app.playback.autoplay_pending = false;
            return;
        }
        let Some(index) = random_index(app.playback.tracks.len())
        else {
            return;
        };
        let Ok(index) = u32::try_from(index) else {
            return;
        };
        app.playback.autoplay_pending = false;
        if let Err(error) = player.play_track(index) {
            app.error = Some(error.to_string());
            return;
        }
        app.playback.refresh_snapshot();
    }
}

fn random_index(len: usize) -> Option<usize> {
    if len == 0 {
        return None;
    }
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.subsec_nanos() as usize)
        .unwrap_or(0);
    Some((nanos ^ (process::id() as usize)) % len)
}
