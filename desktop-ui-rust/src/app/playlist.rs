use std::thread;

use super::{App, CoverImage, Message};



pub fn apply_queue(app: &mut App) {
    let Some(player) = app.player.as_ref() else {
        return;
    };
    let result = player.set_queue(app.tracks.clone(), None);
    if let Err(error) = result {
        app.player_error = Some(error.to_string());
    }
}


pub fn set_playlist(app: &mut App, tracks: Vec<player_core::TrackData>, error: Option<String>) {
    app.tracks = tracks;
    app.playlist_error = error;
    app.selected_track = None;
    app.cover = None;
    app.cover_for_index = None;
    app.cover_texture = None;
    app.cover_texture_for = None;
    app.cover_loading = None;
    app.smoothed_bands.clear();
    apply_queue(app);
    app.refresh_snapshot();
}


pub fn maybe_autoplay(app: &mut App) {
    if !app.autoplay_pending || app.tracks.is_empty() {
        log::info!("autoplay: skip pending={} tracks={}", app.autoplay_pending, app.tracks.len());
        return;
    }
    let Some(player) = app.player.as_ref() else {
        log::info!("autoplay: skip no player");
        return;
    };
    let track_index = app.snapshot.as_ref().and_then(|s| s.track_index);
    if track_index.is_some() {
        log::info!("autoplay: skip already playing track={track_index:?}");
        app.autoplay_pending = false;
        return;
    }
    let Some(index) = random_index(app.tracks.len()) else {
        return;
    };
    let index = index as u32;
    log::info!("autoplay: start track {index}/{}", app.tracks.len());
    app.autoplay_pending = false;
    if let Err(error) = player.play_track(index) {
        log::info!("autoplay: play_track failed: {error}");
        app.player_error = Some(error.to_string());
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
    if app.cover_for_index == Some(index) || app.cover_loading == Some(index) {
        return;
    }
    let Some(track) = app.tracks.get(index) else {
        return;
    };
    let uri = track.track_url.clone();
    app.cover_loading = Some(index);
    let tx = app.tx.clone();
    thread::spawn(move || {
        let image = decode_cover(uri);
        let _ = tx.send(Message::CoverLoaded { index, image });
    });
}


pub fn decode_cover(uri: String) -> Option<CoverImage> {
    let bytes = player_core::track_cover(uri).ok().flatten()?;
    let image = image::load_from_memory(&bytes).ok()?.into_rgba8();
    let (width, height) = image.dimensions();
    Some(CoverImage {
        width: width as usize,
        height: height as usize,
        pixels: image.into_raw(),
    })
}
