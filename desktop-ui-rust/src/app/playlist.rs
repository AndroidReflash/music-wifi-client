use std::thread;

use desktop_core::player::decode_cover;

use super::{App, Message};



pub fn apply_queue(app: &mut App) {
    let Some(player) = app.playback.player.as_ref() else {
        return;
    };
    let result = player.set_queue(app.playback.tracks.clone(), None);
    if let Err(error) = result {
        app.playback.player_error = Some(error.to_string());
    }
}


pub fn set_playlist(app: &mut App, tracks: Vec<player_core::TrackData>, error: Option<String>) {
    app.playback.tracks = tracks;
    app.playback.playlist_error = error;
    app.playback.selected_track = None;
    app.cover.image = None;
    app.cover.for_index = None;
    app.cover.texture = None;
    app.cover.texture_for = None;
    app.cover.loading = None;
    app.playback.smoothed_bands.clear();
    apply_queue(app);
    app.refresh_snapshot();
}


pub fn maybe_autoplay(app: &mut App) {
    if !app.playback.autoplay_pending || app.playback.tracks.is_empty() {
        log::info!("autoplay: skip pending={} tracks={}", app.playback.autoplay_pending, app.playback.tracks.len());
        return;
    }
    let Some(player) = app.playback.player.as_ref() else {
        log::info!("autoplay: skip no player");
        return;
    };
    let track_index = app.playback.snapshot.as_ref().and_then(|s| s.track_index);
    if track_index.is_some() {
        log::info!("autoplay: skip already playing track={track_index:?}");
        app.playback.autoplay_pending = false;
        return;
    }
    let Some(index) = random_index(app.playback.tracks.len()) else {
        return;
    };
    let index = index as u32;
    log::info!("autoplay: start track {index}/{}", app.playback.tracks.len());
    app.playback.autoplay_pending = false;
    if let Err(error) = player.play_track(index) {
        log::info!("autoplay: play_track failed: {error}");
        app.playback.player_error = Some(error.to_string());
        return;
    }
    maybe_load_cover(app);
}


pub fn random_index(len: usize) -> Option<usize> {
    if len == 0 {
        return None;
    }
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.subsec_nanos() as usize)
        .unwrap_or(0);
    Some((nanos ^ (std::process::id() as usize)) % len)
}


pub fn maybe_load_cover(app: &mut App) {
    if !app.settings.show_cover_image {
        return;
    }
    let Some(index) = app.current_track_index() else {
        return;
    };
    if app.cover.for_index == Some(index) || app.cover.loading == Some(index) {
        return;
    }
    let Some(track) = app.playback.tracks.get(index) else {
        return;
    };
    let uri = track.track_url.clone();
    app.cover.loading = Some(index);
    let tx = app.tx.clone();
    thread::spawn(move || {
        let image = decode_cover(uri);
        let _ = tx.send(Message::CoverLoaded { index, image });
    });
}
