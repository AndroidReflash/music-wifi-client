use std::sync::Arc;
use std::time::Instant;

use desktop_core::player::PlayerHandle;
use player_core::{Player, PlayerSnapshot, PlayerState, RepeatMode, TrackData};

use crate::constants::{
    MAX_VOLUME, MIN_VOLUME, SEEK_STEP_MS, VOLUME_STEP,
};
use desktop_core::settings::Settings;

pub struct PlaybackState {
    pub(crate) handle: PlayerHandle,
    pub(crate) player: Option<Arc<Player>>,
    pub(crate) tracks: Vec<TrackData>,
    pub(crate) snapshot: Option<PlayerSnapshot>,
    pub(crate) selected: Option<usize>,
    pub(crate) first_visible: usize,
    pub(crate) filtered: Vec<usize>,
    pub(crate) search_active: bool,
    pub(crate) search_query: String,
    pub(crate) bands: Vec<f64>,
    pub(crate) position_base_ms: u64,
    pub(crate) position_at: Instant,
    pub(crate) position_live: bool,
    pub(crate) autoplay_pending: bool,
}

impl PlaybackState {
    pub(crate) fn new(handle: PlayerHandle) -> Self {
        Self {
            handle,
            player: None,
            tracks: Vec::new(),
            snapshot: None,
            selected: None,
            first_visible: 0,
            filtered: Vec::new(),
            search_active: false,
            search_query: String::new(),
            bands: Vec::new(),
            position_base_ms: 0,
            position_at: Instant::now(),
            position_live: false,
            autoplay_pending: false,
        }
    }

    pub(crate) fn current_track_index(&self) -> Option<usize> {
        self.snapshot
            .as_ref()
            .and_then(|snapshot| snapshot.track_index)
            .and_then(|index| usize::try_from(index).ok())
            .or(self.selected)
    }

    pub(crate) fn position_ms(&self) -> u64 {
        let Some(snapshot) = &self.snapshot else {
            return 0;
        };
        let position = if self.position_live {
            let elapsed = self
                .position_at
                .elapsed()
                .as_millis()
                .min(u128::from(u64::MAX)) as u64;
            self.position_base_ms.saturating_add(elapsed)
        } else {
            snapshot.position_ms
        };
        match snapshot.duration_ms {
            Some(duration) => position.min(duration),
            None => position,
        }
    }

    pub(crate) fn refresh_snapshot(&mut self) {
        self.snapshot = self
            .player
            .as_ref()
            .map(|player| player.snapshot());
        self.position_base_ms = self
            .snapshot
            .as_ref()
            .map(|snapshot| snapshot.position_ms)
            .unwrap_or(0);
        self.position_at = Instant::now();
        self.position_live = self
            .snapshot
            .as_ref()
            .map(|snapshot| snapshot.state == PlayerState::Playing)
            .unwrap_or(false);
    }

    pub(crate) fn rebuild_filtered(&mut self) {
        if self.search_query.trim().is_empty() {
            self.filtered = (0..self.tracks.len()).collect();
        } else {
            let query = self.search_query.to_lowercase();
            self.filtered = self
                .tracks
                .iter()
                .enumerate()
                .filter(|(_, track)| {
                    track.track_name.to_lowercase().contains(&query)
                })
                .map(|(index, _)| index)
                .collect();
        }
        self.selected = self.filtered.first().copied();
        self.first_visible = 0;
    }

    pub(crate) fn move_selection(&mut self, delta: isize) {
        if self.filtered.is_empty() {
            self.selected = None;
            return;
        }
        let position = self
            .selected
            .and_then(|index| {
                self.filtered.iter().position(|item| *item == index)
            })
            .unwrap_or(0) as isize;
        let last = (self.filtered.len() - 1) as isize;
        let next = (position + delta).clamp(0, last) as usize;
        self.selected = self.filtered.get(next).copied();
    }

    pub(crate) fn select_first(&mut self) {
        self.selected = self.filtered.first().copied();
    }

    pub(crate) fn select_last(&mut self) {
        self.selected = self.filtered.last().copied();
    }

    pub(crate) fn apply_queue(&mut self) -> Option<String> {
        let Some(player) = &self.player else {
            return None;
        };
        let result = player.set_queue(self.tracks.clone(), None);
        result.err().map(|error| error.to_string())
    }

    pub(crate) fn play_selected(&mut self) -> Option<String> {
        self.autoplay_pending = false;
        let index = self.selected?;
        let index = match u32::try_from(index) {
            Ok(index) => index,
            Err(_) => {
                return Some("track index is too large".to_owned());
            }
        };
        let Some(player) = &self.player else {
            return Some("player not ready".to_owned());
        };
        if let Err(error) = player.play_track(index) {
            return Some(error.to_string());
        }
        self.refresh_snapshot();
        None
    }

    pub(crate) fn play_pause(&mut self) -> Option<String> {
        self.autoplay_pending = false;
        let Some(player) = &self.player else {
            return Some("player not ready".to_owned());
        };
        let result = match self
            .snapshot
            .as_ref()
            .map(|snapshot| snapshot.state)
        {
            Some(PlayerState::Playing) => player.pause(),
            _ => player.play(),
        };
        if let Err(error) = result {
            return Some(error.to_string());
        }
        self.refresh_snapshot();
        None
    }

    pub(crate) fn next_track(&mut self) -> Option<String> {
        self.autoplay_pending = false;
        let Some(player) = &self.player else {
            return Some("player not ready".to_owned());
        };
        if let Err(error) = player.next() {
            return Some(error.to_string());
        }
        self.refresh_snapshot();
        None
    }

    pub(crate) fn previous_track(&mut self) -> Option<String> {
        self.autoplay_pending = false;
        let Some(player) = &self.player else {
            return Some("player not ready".to_owned());
        };
        if let Err(error) = player.previous() {
            return Some(error.to_string());
        }
        self.refresh_snapshot();
        None
    }

    pub(crate) fn seek_by(
        &mut self,
        forward: bool,
    ) -> Option<String> {
        self.autoplay_pending = false;
        let Some(player) = &self.player else {
            return Some("player not ready".to_owned());
        };
        let position = self.position_ms();
        let target = if forward {
            position.saturating_add(SEEK_STEP_MS)
        } else {
            position.saturating_sub(SEEK_STEP_MS)
        };
        if let Err(error) = player.seek(target) {
            return Some(error.to_string());
        }
        self.refresh_snapshot();
        None
    }

    pub(crate) fn adjust_volume(
        &mut self,
        settings: &mut Settings,
        up: bool,
    ) -> Option<String> {
        let delta = if up { VOLUME_STEP } else { -VOLUME_STEP };
        settings.volume = (settings.volume + delta)
            .clamp(MIN_VOLUME, MAX_VOLUME);
        let Some(player) = &self.player else {
            return None;
        };
        player.set_volume(settings.volume);
        None
    }

    pub(crate) fn toggle_shuffle(
        &mut self,
        settings: &mut Settings,
    ) -> Option<String> {
        self.autoplay_pending = false;
        settings.shuffle = !settings.shuffle;
        let Some(player) = &self.player else {
            return None;
        };
        player
            .set_shuffle(settings.shuffle)
            .err()
            .map(|error| error.to_string())
    }

    pub(crate) fn toggle_repeat(
        &mut self,
        settings: &mut Settings,
    ) -> Option<String> {
        self.autoplay_pending = false;
        settings.repeat = !settings.repeat;
        let Some(player) = &self.player else {
            return None;
        };
        let repeat = if settings.repeat {
            RepeatMode::One
        } else {
            RepeatMode::Off
        };
        player
            .set_repeat(repeat)
            .err()
            .map(|error| error.to_string())
    }

    pub(crate) fn on_ready(
        &mut self,
        player: Arc<Player>,
        settings: &Settings,
        eq_gains: &[f32],
    ) -> Option<String> {
        player.set_volume(settings.volume);
        if let Err(error) = player.set_equalizer(eq_gains.to_vec()) {
            return Some(error.to_string());
        }
        let device = if settings.output_device.trim().is_empty() {
            None
        } else {
            Some(settings.output_device.clone())
        };
        if let Err(error) = player.set_output_device(device) {
            return Some(error.to_string());
        }
        if let Err(error) = player.set_shuffle(settings.shuffle) {
            return Some(error.to_string());
        }
        let repeat = if settings.repeat {
            RepeatMode::One
        } else {
            RepeatMode::Off
        };
        if let Err(error) = player.set_repeat(repeat) {
            return Some(error.to_string());
        }
        self.player = Some(player);
        self.apply_queue()
    }
}
