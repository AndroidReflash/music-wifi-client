use desktop_core::network::{NetworkNotice, NetworkStatus};

use super::playback_flow::PlaybackFlow;
use super::runtime::App;

pub(crate) struct NetworkFlow;

impl NetworkFlow {
    pub(crate) fn sync_source(app: &mut App) {
        if app.settings.is_local {
            Self::sync_local(app);
        } else {
            Self::sync_network(app);
        }
    }

    fn sync_local(app: &mut App) {
        app.network.handle.apply(false, String::new());
        app.network.status = NetworkStatus::Disconnected;
        app.network.error = None;
        app.network.generation = app.network.handle.generation();
        app.playback
            .handle
            .set_folder(app.settings.folder_address.clone());
        if let Some(player) = &app.playback.player {
            if let Err(error) = player.set_session(None) {
                app.error = Some(error.to_string());
            }
        }
    }

    fn sync_network(app: &mut App) {
        if let Some(watcher) = app.playback.handle.take_watcher() {
            watcher.stop();
        }
        app.network
            .handle
            .apply(true, app.settings.server_address.clone());
        app.network.generation = app.network.handle.generation();
        app.network.status = NetworkStatus::Connecting;
        app.network.error = None;
        app.playback.tracks.clear();
        app.playback.filtered.clear();
        app.playback.selected = None;
        app.playback.first_visible = 0;
        app.playback.bands.clear();
        app.cover.reset();
        let session = app
            .network
            .handle
            .session_for(&app.settings.server_address);
        if let Some(player) = &app.playback.player {
            if let Err(error) = player.set_session(session) {
                app.error = Some(error.to_string());
            }
            if let Err(error) = player.set_queue(Vec::new(), None) {
                app.error = Some(error.to_string());
            }
        }
        app.playback.refresh_snapshot();
    }

    pub(crate) fn handle_notice(
        app: &mut App,
        notice: NetworkNotice,
    ) {
        match notice {
            NetworkNotice::Status {
                generation,
                address,
                status,
                error,
            } => {
                if !Self::is_current(app, generation, &address) {
                    return;
                }
                let previous_error = app.network.error.clone();
                app.network.status = status.clone();
                app.network.error = error.clone();
                if matches!(status, NetworkStatus::Connected) {
                    if app.error == previous_error {
                        app.error = None;
                    }
                    Self::apply_session(app, &address);
                } else {
                    Self::drop_session(app);
                    if !app.playback.tracks.is_empty() {
                        PlaybackFlow::set_playlist(
                            app,
                            Vec::new(),
                            error,
                        );
                    } else if error.is_some() {
                        app.error = error;
                    }
                }
            }
            NetworkNotice::Playlist {
                generation,
                address,
                tracks,
            } => {
                if !Self::is_current(app, generation, &address) {
                    return;
                }
                PlaybackFlow::set_playlist(app, tracks, None);
            }
            NetworkNotice::SseRefresh {
                generation,
                address,
            } => {
                if !Self::is_current(app, generation, &address) {
                    return;
                }
                app.network.handle.refresh_playlist();
            }
        }
    }

    fn is_current(
        app: &App,
        generation: u64,
        address: &str,
    ) -> bool {
        generation == app.network.generation
            && !app.settings.is_local
            && address == app.settings.server_address.trim()
    }

    fn apply_session(app: &mut App, address: &str) {
        let session = app.network.handle.session_for(address);
        if let Some(player) = &app.playback.player {
            if let Err(error) = player.set_session(session) {
                app.error = Some(error.to_string());
            }
        }
    }

    fn drop_session(app: &mut App) {
        if let Some(player) = &app.playback.player {
            if let Err(error) = player.set_session(None) {
                app.error = Some(error.to_string());
            }
        }
    }
}
