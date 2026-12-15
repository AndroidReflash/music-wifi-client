use desktop_core::player::PlayerNotice;
use player_core::PlayerEvent;

use super::hotkeys_flow::HotkeysFlow;
use super::network_flow::NetworkFlow;
use super::playback_flow::PlaybackFlow;
use super::runtime::App;

pub(crate) struct NoticesFlow;

impl NoticesFlow {
    pub(crate) fn drain(app: &mut App) {
        while let Some(notice) =
            app.playback.handle.try_recv_notice()
        {
            Self::on_notice(app, notice);
        }
        if let Some(bands) = app.playback.handle.drain_bands() {
            app.playback.bands = bands;
        }
        while let Ok(notice) =
            app.global_hotkeys_ui.notices.try_recv()
        {
            HotkeysFlow::handle_notice(app, notice);
        }
        while let Ok(notice) = app.network.notices.try_recv() {
            NetworkFlow::handle_notice(app, notice);
        }
        app.playback.refresh_snapshot();
    }

    fn on_notice(app: &mut App, notice: PlayerNotice) {
        match notice {
            PlayerNotice::Ready(player) => {
                app.error = None;
                let error = app.playback.on_ready(
                    player,
                    &app.settings,
                    &app.equalizer.gains,
                );
                if let Some(error) = error {
                    app.error = Some(error);
                }
                if !app.settings.is_local {
                    if let Some(player) = &app.playback.player {
                        let session = app
                            .network
                            .handle
                            .session_for(&app.settings.server_address);
                        if let Err(error) = player.set_session(session)
                        {
                            app.error = Some(error.to_string());
                        }
                    }
                }
                app.playback.refresh_snapshot();
                app.maybe_autoplay();
            }
            PlayerNotice::Failed(error) => {
                app.playback.player = None;
                app.playback.snapshot = None;
                app.error = Some(error.to_string());
            }
            PlayerNotice::Event(event) => {
                if let PlayerEvent::Failed { error } = &event {
                    app.error = Some(error.to_string());
                }
                app.playback.refresh_snapshot();
            }
            PlayerNotice::Playlist(tracks) => {
                if app.settings.is_local {
                    PlaybackFlow::set_playlist(app, tracks, None);
                }
            }
            PlayerNotice::PlaylistFailed(reason) => {
                if app.settings.is_local {
                    app.error = Some(reason);
                }
            }
        }
    }
}
