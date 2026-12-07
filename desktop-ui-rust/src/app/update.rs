use std::path::Path;

use player_core::{PlayerEvent, PlayerState};

use crate::repository::{NetworkNotice, NetworkStatus};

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
                app.sound_error = Some(error.to_string());
            }
            let device = if app.settings.output_device.trim().is_empty() {
                None
            } else {
                Some(app.settings.output_device.clone())
            };
            if let Err(error) = player.set_output_device(device) {
                app.sound_error = Some(error.to_string());
            }
            if let Err(error) = player.set_shuffle(app.settings.shuffle) {
                app.player_error = Some(error.to_string());
            }
            if let Err(error) = player.set_repeat(persist::settings_repeat(app.settings.repeat)) {
                app.player_error = Some(error.to_string());
            }
            if !app.settings.is_local {
                let session = app.network.session_for(&app.settings.server_address);
                if let Err(error) = player.set_session(session) {
                    app.player_error = Some(error.to_string());
                }
            }
            app.player = Some(player);
            app.player_error = None;
            playlist::apply_queue(app);
            app.refresh_snapshot();
            log::info!(
                "autoplay: player ready pending={} tracks={}",
                app.autoplay_pending,
                app.tracks.len()
            );
            playlist::maybe_autoplay(app);
        }
        Message::PlayerFailed(error) => {
            app.player = None;
            app.snapshot = None;
            app.player_error = Some(error.to_string());
        }
        Message::PlayerEvent(event) => {
            if let PlayerEvent::Failed { error } = &event {
                app.player_error = Some(error.to_string());
            }
            if matches!(
                event,
                PlayerEvent::PositionChanged | PlayerEvent::TrackStarted { .. } | PlayerEvent::TrackFinished
            ) {
                app.seek_drag = None;
            }
            app.refresh_snapshot();
            if matches!(event, PlayerEvent::TrackStarted { .. } | PlayerEvent::TrackFinished | PlayerEvent::QueueFinished) {
                playlist::maybe_load_cover(app);
            }
        }
        Message::Bands(bands) => {
            app.bands = bands;
        }
        Message::Playlist(tracks) => {
            if app.settings.is_local {
                log::info!("autoplay: local playlist len={} pending={} player={} track={:?}",
                 tracks.len(), app.autoplay_pending, app.player.is_some(),
                  app.snapshot.as_ref().and_then(|s| s.track_index));
                playlist::set_playlist(app, tracks, None);
                playlist::maybe_autoplay(app);
                playlist::maybe_load_cover(app);
            }
        }
        Message::PlaylistFailed(reason) => {
            if app.settings.is_local {
                app.playlist_error = Some(reason);
            }
        }
        Message::Tick => {
            let now = std::time::Instant::now();
            let dt = app
                .last_tick
                .map(|prev| (now - prev).as_secs_f32())
                .unwrap_or(0.0);
            app.last_tick = Some(now);

            keyboard::repeat_tick(app, now);

            app.refresh_snapshot();
            app.marquee_scroll = (app.marquee_scroll + dt).rem_euclid(10000.0);
            if app.is_playing() {
                app.spin_deg = (app.spin_deg + 200.0 * dt.min(0.25)) % 360.0;
            }
            if app.settings.show_visualizer && !app.bands.is_empty() {
                crate::ui::screen::visualizer::smooth_bands(&mut app.smoothed_bands, &app.bands);
            }
            playlist::maybe_load_cover(app);
        }
        Message::SearchToggled => {
            app.search_active = !app.search_active;
            if !app.search_active {
                app.search_query.clear();
            }
        }
        Message::SearchQueryChanged(value) => {
            app.search_query = value;
        }
        Message::TrackPressed(index) => {
            app.autoplay_pending = false;
            app.selected_track = Some(index);
            app.seek_drag = None;
            if let Some(player) = &app.player {
                if let Err(error) = player.play_track(index as u32) {
                    app.player_error = Some(error.to_string());
                }
            }
            playlist::maybe_load_cover(app);
        }
        Message::DeleteTrackOpen(index) => {
            app.dialog = Some(Dialog::DeleteTrack(DeleteTrackState { index }));
        }
        Message::DeleteTrackConfirm => {
            if let Some(Dialog::DeleteTrack(state)) = app.dialog.clone() {
                let path = app.tracks.get(state.index).map(|track| track.track_url.clone());
                if let Some(path) = path {
                    if let Err(error) = std::fs::remove_file(&path) {
                        app.player_error = Some(format!("Не удалось удалить трек: {error}"));
                    }
                }
            }
            app.dialog = None;
        }
        Message::DeleteTrackCancel => {
            app.dialog = None;
        }
        Message::TitlePressed => {
            app.list_scroll_to = app.current_track_index();
        }
        Message::PlayPausePressed => {
            app.autoplay_pending = false;
            if let Some(player) = &app.player {
                let playing = app
                    .snapshot
                    .as_ref()
                    .map(|s| s.state == PlayerState::Playing)
                    .unwrap_or(false);
                let result = if playing { player.pause() } else { player.play() };
                if let Err(error) = result {
                    app.player_error = Some(error.to_string());
                }
            }
        }
        Message::PreviousPressed => {
            app.autoplay_pending = false;
            if let Some(player) = &app.player {
                if let Err(error) = player.previous() {
                    app.player_error = Some(error.to_string());
                }
            }
        }
        Message::NextPressed => {
            app.autoplay_pending = false;
            if let Some(player) = &app.player {
                if let Err(error) = player.next() {
                    app.player_error = Some(error.to_string());
                }
            }
        }
        Message::ShufflePressed => {
            app.autoplay_pending = false;
            app.settings.shuffle = !app.settings.shuffle;
            persist::save(app);
            if let Some(player) = &app.player {
                if let Err(error) = player.set_shuffle(app.settings.shuffle) {
                    app.player_error = Some(error.to_string());
                }
            }
        }
        Message::RepeatPressed => {
            app.autoplay_pending = false;
            app.settings.repeat = !app.settings.repeat;
            persist::save(app);
            if let Some(player) = &app.player {
                if let Err(error) = player.set_repeat(persist::settings_repeat(app.settings.repeat)) {
                    app.player_error = Some(error.to_string());
                }
            }
        }
        Message::SeekChanged(value) => {
            app.seek_drag = Some(value.clamp(0.0, 1.0));
        }
        Message::SeekReleased => {
            app.autoplay_pending = false;
            if let (Some(fraction), Some(player)) = (app.seek_drag, &app.player) {
                let duration_ms = app
                    .snapshot
                    .as_ref()
                    .and_then(|s| s.duration_ms)
                    .unwrap_or(0);
                if duration_ms > 0 {
                    let position_ms = (duration_ms as f64 * fraction as f64) as u64;
                    if let Err(error) = player.seek(position_ms) {
                        app.player_error = Some(error.to_string());
                        app.seek_drag = None;
                    }
                } else {
                    app.seek_drag = None;
                }
            } else {
                app.seek_drag = None;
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
            app.combo.clear();
        }
        Message::ColorPickerOpen => {
            app.dialog = Some(Dialog::ColorPicker(ColorPickerState::new(
                app.settings.theme_color,
            )));
        }
        Message::ColorPickerCancel => {
            if let Some(Dialog::ColorPicker(state)) = &app.dialog {
                app.settings.theme_color = state.original;
                persist::save(app);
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
                persist::save(app);
            }
        }
        Message::ColorPickerHueChanged(h) => {
            if let Some(Dialog::ColorPicker(state)) = &mut app.dialog {
                state.hsv.h = h.rem_euclid(360.0);
                state.dragging_hue = true;
                app.settings.theme_color = state.hsv.to_theme();
                persist::save(app);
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
            persist::save(app);
            app.sync_source();
        }
        Message::ApplyServerPressed => {
            if let Some(Dialog::ChangeIp(state)) = &app.dialog {
                app.settings.server_address = state.ip_input.clone();
                persist::save(app);
                if !app.settings.is_local {
                    app.sync_source();
                }
            }
        }
        Message::ShowVisualizerToggled(value) => {
            app.settings.show_visualizer = value;
            persist::save(app);
        }
        Message::ShowCoverToggled(value) => {
            app.settings.show_cover = value;
            persist::save(app);
        }
        Message::ShowCoverImageToggled(value) => {
            app.settings.show_cover_image = value;
            persist::save(app);
        }
        Message::VisualizerRingToggled(value) => {
            app.settings.visualizer_ring = value;
            persist::save(app);
        }
        Message::CoverSmallToggled(value) => {
            app.settings.cover_small = value;
            persist::save(app);
        }
        Message::AutoplayToggled(value) => {
            app.settings.autoplay = value;
            persist::save(app);
            app.autoplay_pending = value;
            if value {
                playlist::maybe_autoplay(app);
            }
        }

        Message::CoverLoaded { index, image } => {
            if app.cover_loading == Some(index) {
                app.cover_loading = None;
                app.cover_for_index = Some(index);
                app.cover = image;
            }
        }

        Message::SoundRefreshRequested => {
            audio::refresh_output_devices(app);
        }
        Message::OutputDevicesLoaded(result) => match result {
            Ok(devices) => {
                app.output_devices = devices;
                app.sound_error = None;
            }
            Err(error) => {
                app.sound_error = Some(error);
            }
        },
        Message::OutputDevicePicked(name) => {
            app.settings.output_device = name.clone();
            persist::save(app);
            audio::set_output_device(app, name);
        }
        Message::OutputDeviceApplied(result) => {
            if let Err(error) = result {
                app.sound_error = Some(error);
            } else {
                app.sound_error = None;
            }
        }
        Message::VolumeChanged(value) => {
            let value = value.clamp(0.0, 1.0);
            app.volume_drag = Some(value);
            if let Some(player) = &app.player {
                player.set_volume(value);
            }
        }
        Message::VolumeReleased => {
            if let Some(value) = app.volume_drag.take() {
                app.settings.volume = value;
                persist::save(app);
                if let Some(player) = &app.player {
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
        Message::EqualizerBandReleased(_) => {
            if let Some(Dialog::Equalizer(state)) = &app.dialog {
                let gains = state.gains_db.clone();
                app.settings.equalizer = gains.clone();
                persist::save(app);
                if let Some(player) = &app.player {
                    let _ = player.set_equalizer(gains);
                }
            }
        }
        Message::EqualizerResetPressed => {
            if let Some(Dialog::Equalizer(state)) = &mut app.dialog {
                state.gains_db.fill(0.0);
                let gains = state.gains_db.clone();
                app.settings.equalizer = gains.clone();
                persist::save(app);
                if let Some(player) = &app.player {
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
                persist::save(app);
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
                if generation != app.network_generation || app.settings.is_local || address != app.settings.server_address.trim() {
                    // stale response
                } else {
                app.network_status = status.clone();
                app.network_error = error.clone();
                if matches!(status, NetworkStatus::Connected) {
                    let session = app.network.session_for(&address);
                    if let Some(player) = &app.player {
                        if let Err(err) = player.set_session(session) {
                            app.player_error = Some(err.to_string());
                        }
                    }
                } else {
                    if let Some(player) = &app.player {
                        let _ = player.set_session(None);
                    }
                    if !app.tracks.is_empty() {
                        playlist::set_playlist(app, Vec::new(), error.clone());
                    } else {
                        app.playlist_error = error;
                    }
                }
                }
            }
            NetworkNotice::Playlist {
                generation,
                address,
                tracks,
            } => {
                if generation != app.network_generation || app.settings.is_local || address != app.settings.server_address.trim() {
                    // stale response
                } else {
                    log::info!("autoplay: network playlist len={} pending={} player={} track={:?}",
                     tracks.len(), app.autoplay_pending, app.player.is_some(),
                     app.snapshot.as_ref().and_then(|s| s.track_index)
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
                if generation != app.network_generation || app.settings.is_local || address != app.settings.server_address.trim() {
                    // stale response
                } else {
                    app.network.refresh_playlist();
                }
            }
        },

    }
}


