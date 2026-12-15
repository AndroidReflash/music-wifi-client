use std::sync::mpsc::{Receiver, Sender};

use desktop_core::network::{NetworkHandle, NetworkStatus};
use desktop_core::notify::NoticeTx;
use desktop_core::player::PlayerHandle;
use desktop_core::settings::{self, Settings};
use eframe::egui;

use crate::platform::hotkeys::{self, GlobalHotkeysState};

use super::cover_ui_state::CoverUiState;
use super::dialog::Dialog;
use super::hotkeys_ui_state::HotkeysUiState;
use super::message::Message;
use super::network_ui_state::NetworkUiState;
use super::playback_ui_state::PlaybackUiState;
use super::sound_ui_state::SoundUiState;

pub struct App {
    pub settings: Settings,
    pub playback: PlaybackUiState,
    pub cover: CoverUiState,
    pub network: NetworkUiState,
    pub sound: SoundUiState,
    pub hotkeys: HotkeysUiState,
    pub dialog: Option<Dialog>,
    pub tx: NoticeTx<Message>,
    pub rx: Receiver<Message>,
}

impl App {
    pub fn load(tx: Sender<Message>, rx: Receiver<Message>, ctx: egui::Context) -> Self {
        let wakeup = super::egui_wakeup(ctx);
        let settings = match settings::load() {
            Ok(settings) => settings,
            Err(error) => {
                eprintln!("musicwifi: {error}");
                Settings::default()
            }
        };

        let playback = PlayerHandle::start(
            settings.folder_address.clone(),
            wakeup.clone(),
        );
        let (network, network_notices) = NetworkHandle::start(wakeup.clone());

        let eq_bands_hz = vec![
            31.0, 62.0, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0, 16000.0,
        ];

        let (global_hotkeys, global_notices_rx) =
            hotkeys::spawn(wakeup.clone());
        let global_hotkeys_state = if settings.hotkeys_global
            && hotkeys::wayland_session()
        {
            GlobalHotkeysState::Unavailable(
                hotkeys::wayland::unavailable_reason(),
            )
        } else {
            GlobalHotkeysState::Off
        };
        if !(settings.hotkeys_global
            && hotkeys::wayland_session())
        {
            global_hotkeys.apply(
                settings.hotkeys_global,
                &settings.hotkeys,
            );
        }

        let autoplay_pending = settings.autoplay;
        let mut app = Self {
            settings,
            playback: PlaybackUiState::new(playback, autoplay_pending),
            cover: CoverUiState::new(),
            network: NetworkUiState::new(network, network_notices),
            sound: SoundUiState::new(eq_bands_hz, 12.0),
            hotkeys: HotkeysUiState::new(
                global_hotkeys,
                global_notices_rx,
                global_hotkeys_state,
            ),
            dialog: None,
            tx: NoticeTx::new(tx, wakeup),
            rx,
        };
        app.sync_source();
        app
    }

    pub fn sync_source(&mut self) {
        if self.settings.is_local {
            self.network.handle.apply(false, String::new());
            self.network.status = NetworkStatus::Disconnected;
            self.network.error = None;
            self.network.generation = self.network.handle.generation();
            self.playback
                .handle
                .set_folder(self.settings.folder_address.clone());
            if let Some(player) = &self.playback.player {
                let _ = player.set_session(None);
            }
        } else {
            if let Some(watcher) = self.playback.handle.take_watcher() {
                watcher.stop();
            }
            self.network
                .handle
                .apply(true, self.settings.server_address.clone());
            self.network.generation = self.network.handle.generation();
            self.network.status = NetworkStatus::Connecting;
            self.network.error = None;
            self.playback.tracks.clear();
            self.playback.selected_track = None;
            self.cover.image = None;
            self.cover.for_index = None;
            self.cover.texture = None;
            self.cover.texture_for = None;
            self.cover.loading = None;
            self.playback.smoothed_bands.clear();
            if let Some(player) = &self.playback.player {
                let session = self.network.handle.session_for(&self.settings.server_address);
                let _ = player.set_session(session);
            }
            if let Some(player) = &self.playback.player {
                let _ = player.set_queue(Vec::new(), None);
            }
        }
    }

    pub fn refresh_snapshot(&mut self) {
        self.playback.snapshot = self
            .playback
            .player
            .as_ref()
            .map(|player| player.snapshot());
        if self.playback.seek_drag.is_some() {
            if let (Some(drag), Some(snapshot)) =
                (
                    self.playback.seek_drag,
                    self.playback.snapshot.as_ref(),
                )
            {
                if let Some(duration) = snapshot.duration_ms {
                    if duration > 0 {
                        let actual = snapshot.position_ms as f32
                            / duration as f32;
                        if (actual - drag).abs() < 0.02 {
                            self.playback.seek_drag = None;
                        }
                    }
                }
            }
        }
    }

    pub fn current_track_index(&self) -> Option<usize> {
        self.playback
            .snapshot
            .as_ref()
            .and_then(|snapshot| snapshot.track_index)
            .map(|index| index as usize)
            .or(self.playback.selected_track)
    }

    pub fn is_animating(&self) -> bool {
        self.is_playing() || self.hotkeys.combo.is_repeating()
    }

    pub fn is_playing(&self) -> bool {
        self.playback
            .snapshot
            .as_ref()
            .map(|snapshot| {
                snapshot.state == player_core::PlayerState::Playing
            })
            .unwrap_or(false)
    }

    pub fn visible_tracks(&self) -> Vec<(usize, &player_core::TrackData)> {
        if self.playback.search_query.trim().is_empty() {
            self.playback.tracks.iter().enumerate().collect()
        } else {
            let query = self.playback.search_query.to_lowercase();
            self.playback
                .tracks
                .iter()
                .enumerate()
                .filter(|(_, track)| {
                    track.track_name.to_lowercase().contains(&query)
                })
                .collect()
        }
    }

    pub fn current_title(&self) -> String {
        let snapshot_index = self
            .playback
            .snapshot
            .as_ref()
            .and_then(|snapshot| snapshot.track_index)
            .map(|index| index as usize);
        let index = snapshot_index.or(self.playback.selected_track);
        if let Some(index) = index {
            if let Some(track) = self.playback.tracks.get(index) {
                return track.track_name.clone();
            }
        }
        if self.playback.player.is_none() {
            "плеер не подключён".to_owned()
        } else if !self.settings.is_local {
            match &self.network.status {
                NetworkStatus::Connecting => {
                    "подключение к серверу…".to_owned()
                }
                NetworkStatus::Connected
                    if self.playback.tracks.is_empty() =>
                {
                    "плейлист пуст".to_owned()
                }
                NetworkStatus::Connected => String::new(),
                NetworkStatus::Disconnected => self
                    .network
                    .error
                    .clone()
                    .unwrap_or_else(|| {
                        "сервер не подключён".to_owned()
                    }),
            }
        } else if self.playback.tracks.is_empty() {
            "папка не выбрана или пуста".to_owned()
        } else {
            String::new()
        }
    }

    pub fn progress(&self) -> f32 {
        if let Some(drag) = self.playback.seek_drag {
            return drag;
        }
        self.playback
            .snapshot
            .as_ref()
            .and_then(|snapshot| {
                let duration = snapshot.duration_ms?;
                if duration == 0 {
                    None
                } else {
                    Some(
                        (snapshot.position_ms as f32
                            / duration as f32)
                            .clamp(0.0, 1.0),
                    )
                }
            })
            .unwrap_or(0.0)
    }

    pub fn time_labels(&self) -> (String, String) {
        let snapshot = self.playback.snapshot.as_ref();
        let position =
            snapshot.map(|value| value.position_ms).unwrap_or(0);
        let duration = snapshot
            .and_then(|value| value.duration_ms)
            .unwrap_or(0);
        (format_ms(position), format_ms(duration))
    }

    pub fn effective_volume(&self) -> f32 {
        self.sound.volume_drag.unwrap_or(self.settings.volume)
    }
}

fn format_ms(ms: u64) -> String {
    let total = ms / 1000;
    let minutes = total / 60;
    let seconds = total % 60;
    format!("{minutes:02}:{seconds:02}")
}
