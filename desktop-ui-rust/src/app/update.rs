use std::path::Path;

use desktop_core::network::{NetworkNotice, NetworkStatus};
use player_core::{PlayerEvent, PlayerState};

use super::dialog::{
    ChangeIpState, ColorPickerState, DeleteTrackState, Dialog, EqualizerState, FolderPickerState,
};
use super::{audio, folder, keyboard, persist, playlist};
use super::{App, Message};

pub fn update(app: &mut App, message: Message) {
    match message {
        Message::PlayerReady(player) => {
            player.set_volume(app.settings.volume);
            let gains = audio::eq_gains(app);
            if let Err(error) = player.set_equalizer(gains) {
                app.sound.error = Some(error.to_string());
            }
            let device = if app.settings.output_device.trim().is_empty() {
                None
            } else {
                Some(app.settings.output_device.clone())
            };
            if let Err(error) = player.set_output_device(device) {
                app.sound.error = Some(error.to_string());
            }
            if let Err(error) = player.set_shuffle(app.settings.shuffle) {
                app.playback.player_error = Some(error.to_string());
            }
            if let Err(error) = player.set_repeat(persist::settings_repeat(app.settings.repeat)) {
                app.playback.player_error = Some(error.to_string());
            }
            if !app.settings.is_local {
                let session = app.network.handle.session_for(&app.settings.server_address);
                if let Err(error) = player.set_session(session) {
                    app.playback.player_error = Some(error.to_string());
                }
            }
            app.playback.player = Some(player);
            app.playback.player_error = None;
            playlist::apply_queue(app);
            app.refresh_snapshot();
            log::info!(
                "autoplay: player ready pending={} tracks={}",
                app.playback.autoplay_pending,
                app.playback.tracks.len()
            );
            playlist::maybe_autoplay(app);
        }
        Message::PlayerFailed(error) => {
            app.playback.player = None;
            app.playback.snapshot = None;
            app.playback.player_error = Some(error.to_string());
        }
        Message::PlayerEvent(event) => {
            if let PlayerEvent::Failed { error } = &event {
                app.playback.player_error = Some(error.to_string());
            }
            if matches!(
                event,
                PlayerEvent::PositionChanged | PlayerEvent::TrackStarted { .. } | PlayerEvent::TrackFinished
            ) {
                app.playback.seek_drag = None;
            }
            app.refresh_snapshot();
            if matches!(event, PlayerEvent::TrackStarted { .. } | PlayerEvent::TrackFinished | PlayerEvent::QueueFinished) {
                playlist::maybe_load_cover(app);
            }
        }
        Message::Bands(bands) => {
            app.playback.bands = bands;
        }
        Message::Playlist(tracks) => {
            if app.settings.is_local {
                log::info!("autoplay: local playlist len={} pending={} player={} track={:?}",
                 tracks.len(), app.playback.autoplay_pending, app.playback.player.is_some(),
                  app.playback.snapshot.as_ref().and_then(|s| s.track_index));
                playlist::set_playlist(app, tracks, None);
                playlist::maybe_autoplay(app);
                playlist::maybe_load_cover(app);
            }
        }
        Message::PlaylistFailed(reason) => {
            if app.settings.is_local {
                app.playback.playlist_error = Some(reason);
            }
        }
        Message::Tick => {
            let now = std::time::Instant::now();
            let dt = app
                .playback
                .last_tick
                .map(|prev| (now - prev).as_secs_f32())
                .unwrap_or(0.0);
            app.playback.last_tick = Some(now);

            keyboard::repeat_tick(app, now);

            app.refresh_snapshot();
            app.playback.marquee_scroll = (app.playback.marquee_scroll + dt).rem_euclid(10000.0);
            if app.is_playing() {
                app.playback.spin_deg = (app.playback.spin_deg + 200.0 * dt.min(0.25)) % 360.0;
            }
            if app.settings.show_visualizer && !app.playback.bands.is_empty() {
                crate::ui::screen::visualizer::smooth_bands(&mut app.playback.smoothed_bands, &app.playback.bands);
            }
            playlist::maybe_load_cover(app);
        }
        Message::SearchToggled => {
            app.playback.search_active = !app.playback.search_active;
            if !app.playback.search_active {
                app.playback.search_query.clear();
            }
        }
        Message::TrackPressed(index) => {
            app.playback.autoplay_pending = false;
            app.playback.selected_track = Some(index);
            app.playback.seek_drag = None;
            if let Some(player) = &app.playback.player {
                if let Err(error) = player.play_track(index as u32) {
                    app.playback.player_error = Some(error.to_string());
                }
            }
            playlist::maybe_load_cover(app);
        }
        Message::DeleteTrackOpen(index) => {
            app.dialog = Some(Dialog::DeleteTrack(DeleteTrackState { index }));
        }
        Message::DeleteTrackConfirm => {
            if let Some(Dialog::DeleteTrack(state)) = app.dialog.clone() {
                let path = app.playback.tracks.get(state.index).map(|track| track.track_url.clone());
                if let Some(path) = path {
                    if let Err(error) = std::fs::remove_file(&path) {
                        app.playback.player_error = Some(format!("Не удалось удалить трек: {error}"));
                    }
                }
            }
            app.dialog = None;
        }
        Message::DeleteTrackCancel => {
            app.dialog = None;
        }
        Message::TitlePressed => {
            app.playback.list_scroll_to = app.current_track_index();
        }
        Message::PlayPausePressed => {
            app.playback.autoplay_pending = false;
            if let Some(player) = &app.playback.player {
                let playing = app
                    .playback
                    .snapshot
                    .as_ref()
                    .map(|s| s.state == PlayerState::Playing)
                    .unwrap_or(false);
                let result = if playing { player.pause() } else { player.play() };
                if let Err(error) = result {
                    app.playback.player_error = Some(error.to_string());
                }
            }
        }
        Message::PreviousPressed => {
            app.playback.autoplay_pending = false;
            if let Some(player) = &app.playback.player {
                if let Err(error) = player.previous() {
                    app.playback.player_error = Some(error.to_string());
                }
            }
        }
        Message::NextPressed => {
            app.playback.autoplay_pending = false;
            if let Some(player) = &app.playback.player {
                if let Err(error) = player.next() {
                    app.playback.player_error = Some(error.to_string());
                }
            }
        }
        Message::ShufflePressed => {
            app.playback.autoplay_pending = false;
            app.settings.shuffle = !app.settings.shuffle;
            persist::save_shuffle(app);
            if let Some(player) = &app.playback.player {
                if let Err(error) = player.set_shuffle(app.settings.shuffle) {
                    app.playback.player_error = Some(error.to_string());
                }
            }
        }
        Message::RepeatPressed => {
            app.playback.autoplay_pending = false;
            app.settings.repeat = !app.settings.repeat;
            persist::save_repeat(app);
            if let Some(player) = &app.playback.player {
                if let Err(error) = player.set_repeat(persist::settings_repeat(app.settings.repeat)) {
                    app.playback.player_error = Some(error.to_string());
                }
            }
        }
        Message::SeekChanged(value) => {
            app.playback.seek_drag = Some(value.clamp(0.0, 1.0));
        }
        Message::SeekReleased => {
            app.playback.autoplay_pending = false;
            if let (Some(fraction), Some(player)) = (app.playback.seek_drag, &app.playback.player) {
                let duration_ms = app
                    .playback
                    .snapshot
                    .as_ref()
                    .and_then(|s| s.duration_ms)
                    .unwrap_or(0);
                if duration_ms > 0 {
                    let position_ms = (duration_ms as f64 * fraction as f64) as u64;
                    if let Err(error) = player.seek(position_ms) {
                        app.playback.player_error = Some(error.to_string());
                        app.playback.seek_drag = None;
                    }
                } else {
                    app.playback.seek_drag = None;
                }
            } else {
                app.playback.seek_drag = None;
            }
        }

        Message::MenuPressed => {
            app.dialog = Some(Dialog::ChangeIp(ChangeIpState::new(
                app.settings.server_address.clone(),
            )));
            audio::refresh_output_devices(app);
        }
        Message::EqualizerPressed => {
            app.dialog = Some(Dialog::Equalizer(EqualizerState {
                gains_db: audio::eq_gains(app),
            }));
        }
        Message::DialogDismiss => {
            app.dialog = None;
            app.hotkeys.combo.clear();
        }
        Message::ColorPickerOpen => {
            app.dialog = Some(Dialog::ColorPicker(ColorPickerState::new(
                app.settings.theme_color,
            )));
        }
        Message::ColorPickerCancel => {
            if let Some(Dialog::ColorPicker(state)) = &app.dialog {
                app.settings.theme_color = state.original;
                persist::save_theme_color(app);
            }
            app.dialog = Some(Dialog::ChangeIp(ChangeIpState::new(
                app.settings.server_address.clone(),
            )));
        }
        Message::ColorPickerApply => {
            app.dialog = Some(Dialog::ChangeIp(ChangeIpState::new(
                app.settings.server_address.clone(),
            )));
        }
        Message::ColorPickerSvChanged(s, v) => {
            if let Some(Dialog::ColorPicker(state)) = &mut app.dialog {
                state.hsv.s = s.clamp(0.0, 1.0);
                state.hsv.v = v.clamp(0.0, 1.0);
                state.dragging_sv = true;
                app.settings.theme_color = state.hsv.to_theme();
                persist::save_theme_color(app);
            }
        }
        Message::ColorPickerHueChanged(h) => {
            if let Some(Dialog::ColorPicker(state)) = &mut app.dialog {
                state.hsv.h = h.rem_euclid(360.0);
                state.dragging_hue = true;
                app.settings.theme_color = state.hsv.to_theme();
                persist::save_theme_color(app);
            }
        }
        Message::ColorPickerDragEnd => {
            if let Some(Dialog::ColorPicker(state)) = &mut app.dialog {
                state.dragging_sv = false;
                state.dragging_hue = false;
            }
        }

        Message::IpInputChanged(value) => {
            if let Some(Dialog::ChangeIp(state)) = &mut app.dialog {
                state.ip_input = value;
            }
        }
        Message::SwitchLocalToggled => {
            app.settings.is_local = !app.settings.is_local;
            persist::save_is_local(app);
            app.sync_source();
        }
        Message::ApplyServerPressed => {
            if let Some(Dialog::ChangeIp(state)) = &app.dialog {
                app.settings.server_address = state.ip_input.clone();
                persist::save_server_address(app);
                if !app.settings.is_local {
                    app.sync_source();
                }
            }
        }
        Message::ShowVisualizerToggled(value) => {
            app.settings.show_visualizer = value;
            persist::save_show_visualizer(app);
        }
        Message::ShowCoverToggled(value) => {
            app.settings.show_cover = value;
            persist::save_show_cover(app);
        }
        Message::ShowCoverImageToggled(value) => {
            app.settings.show_cover_image = value;
            persist::save_show_cover_image(app);
        }
        Message::VisualizerRingToggled(value) => {
            app.settings.visualizer_ring = value;
            persist::save_visualizer_ring(app);
        }
        Message::CoverSmallToggled(value) => {
            app.settings.cover_small = value;
            persist::save_cover_small(app);
        }
        Message::AutoplayToggled(value) => {
            app.settings.autoplay = value;
            persist::save_autoplay(app);
            app.playback.autoplay_pending = value;
            if value {
                playlist::maybe_autoplay(app);
            }
        }

        Message::CoverLoaded { index, image } => {
            if app.cover.loading == Some(index) {
                app.cover.loading = None;
                app.cover.for_index = Some(index);
                app.cover.image = image;
            }
        }

        Message::SoundRefreshRequested => {
            audio::refresh_output_devices(app);
        }
        Message::OutputDevicesLoaded(result) => match result {
            Ok(devices) => {
                app.sound.output_devices = devices;
                app.sound.error = None;
            }
            Err(error) => {
                app.sound.error = Some(error);
            }
        },
        Message::OutputDevicePicked(name) => {
            app.settings.output_device = name.clone();
            persist::save_output_device(app);
            audio::set_output_device(app, name);
        }
        Message::OutputDeviceApplied(result) => {
            if let Err(error) = result {
                app.sound.error = Some(error);
            } else {
                app.sound.error = None;
            }
        }
        Message::VolumeChanged(value) => {
            let value = value.clamp(0.0, 1.0);
            app.sound.volume_drag = Some(value);
            if let Some(player) = &app.playback.player {
                player.set_volume(value);
            }
        }
        Message::VolumeReleased => {
            if let Some(value) = app.sound.volume_drag.take() {
                app.settings.volume = value;
                persist::save_volume(app);
                if let Some(player) = &app.playback.player {
                    player.set_volume(value);
                }
            }
        }

        Message::EqualizerBandChanged(index, value) => {
            if let Some(Dialog::Equalizer(state)) = &mut app.dialog {
                if let Some(gain) = state.gains_db.get_mut(index) {
                    *gain = value;
                }
            }
        }
        Message::EqualizerBandReleased => {
            if let Some(Dialog::Equalizer(state)) = &app.dialog {
                let gains = state.gains_db.clone();
                app.settings.equalizer = gains.clone();
                persist::save_equalizer(app);
                if let Some(player) = &app.playback.player {
                    let _ = player.set_equalizer(gains);
                }
            }
        }
        Message::EqualizerResetPressed => {
            if let Some(Dialog::Equalizer(state)) = &mut app.dialog {
                state.gains_db.fill(0.0);
                let gains = state.gains_db.clone();
                app.settings.equalizer = gains.clone();
                persist::save_equalizer(app);
                if let Some(player) = &app.playback.player {
                    let _ = player.set_equalizer(gains);
                }
            }
        }

        Message::FolderPickerOpen => {
            let start = folder::folder_start(app);
            app.dialog = Some(Dialog::FolderPicker(FolderPickerState::loading(start.clone())));
            folder::load_folder(app, start);
        }
        Message::FolderPickerUp => {
            if let Some(Dialog::FolderPicker(state)) = &app.dialog {
                let parent = state
                    .current
                    .parent()
                    .map(Path::to_path_buf)
                    .unwrap_or_else(|| state.current.clone());
                app.dialog = Some(Dialog::FolderPicker(FolderPickerState::loading(parent.clone())));
                folder::load_folder(app, parent);
            }
        }
        Message::FolderPickerEnter(path) => {
            app.dialog = Some(Dialog::FolderPicker(FolderPickerState::loading(path.clone())));
            folder::load_folder(app, path);
        }
        Message::FolderPickerLoaded { path, entries } => {
            if let Some(Dialog::FolderPicker(state)) = &mut app.dialog {
                if state.current == path {
                    state.loading = false;
                    match entries {
                        Ok(items) => {
                            state.entries = items;
                            state.error = None;
                        }
                        Err(error) => {
                            state.entries.clear();
                            state.error = Some(error);
                        }
                    }
                }
            }
        }
        Message::FolderPickerApply => {
            if let Some(Dialog::FolderPicker(state)) = &app.dialog {
                app.settings.folder_address = state.current.to_string_lossy().into_owned();
                persist::save_folder_address(app);
                folder::restart_watcher(app);
            }
            app.dialog = None;
        }

        Message::HotkeyCaptureOpen(action) => {
            keyboard::capture_open(app, action);
        }
        Message::HotkeyCaptured(binding) => {
            keyboard::captured(app, binding);
        }
        Message::HotkeyGlobalToggled(value) => {
            keyboard::global_toggled(app, value);
        }

        Message::KeyPressed { key, repeat } => {
            keyboard::key_pressed(app, key, repeat);
        }
        Message::KeyReleased(key) => {
            keyboard::key_released(app, key);
        }
        Message::WindowUnfocused => {
            keyboard::window_unfocused(app);
        }
        Message::GlobalHotkey(notice) => {
            keyboard::global_notice(app, notice);
        }

        Message::Network(notice) => match notice {
            NetworkNotice::Status {
                generation,
                address,
                status,
                error,
            } => {
                if generation != app.network.generation || app.settings.is_local || address != app.settings.server_address.trim() {
                    // stale response
                } else {
                app.network.status = status.clone();
                app.network.error = error.clone();
                if matches!(status, NetworkStatus::Connected) {
                    let session = app.network.handle.session_for(&address);
                    if let Some(player) = &app.playback.player {
                        if let Err(err) = player.set_session(session) {
                            app.playback.player_error = Some(err.to_string());
                        }
                    }
                } else {
                    if let Some(player) = &app.playback.player {
                        let _ = player.set_session(None);
                    }
                    if !app.playback.tracks.is_empty() {
                        playlist::set_playlist(app, Vec::new(), error.clone());
                    } else {
                        app.playback.playlist_error = error;
                    }
                }
                }
            }
            NetworkNotice::Playlist {
                generation,
                address,
                tracks,
            } => {
                if generation != app.network.generation || app.settings.is_local || address != app.settings.server_address.trim() {
                    // stale response
                } else {
                    log::info!("autoplay: network playlist len={} pending={} player={} track={:?}",
                     tracks.len(), app.playback.autoplay_pending, app.playback.player.is_some(),
                     app.playback.snapshot.as_ref().and_then(|s| s.track_index)
                     );
                    playlist::set_playlist(app, tracks, None);
                    playlist::maybe_autoplay(app);
                    playlist::maybe_load_cover(app);
                }
            }
            NetworkNotice::SseRefresh {
                generation,
                address,
            } => {
                if generation != app.network.generation || app.settings.is_local || address != app.settings.server_address.trim() {
                    // stale response
                } else {
                    app.network.handle.refresh_playlist();
                }
            }
        },

    }
}


