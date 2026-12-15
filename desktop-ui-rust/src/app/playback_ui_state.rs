use std::sync::Arc;
use std::time::Instant;

use desktop_core::player::PlayerHandle;
use player_core::{Player, PlayerSnapshot, TrackData};

pub struct PlaybackUiState {
    pub handle: PlayerHandle,
    pub player: Option<Arc<Player>>,
    pub tracks: Vec<TrackData>,
    pub snapshot: Option<PlayerSnapshot>,
    pub bands: Vec<f64>,
    pub smoothed_bands: Vec<f32>,
    pub spin_deg: f32,
    pub last_tick: Option<Instant>,
    pub player_error: Option<String>,
    pub playlist_error: Option<String>,
    pub list_scroll_to: Option<usize>,
    pub search_active: bool,
    pub search_query: String,
    pub selected_track: Option<usize>,
    pub seek_drag: Option<f32>,
    pub marquee_scroll: f32,
    pub autoplay_pending: bool,
}

impl PlaybackUiState {
    pub fn new(
        handle: PlayerHandle,
        autoplay_pending: bool,
    ) -> Self {
        Self {
            handle,
            player: None,
            tracks: Vec::new(),
            snapshot: None,
            bands: Vec::new(),
            smoothed_bands: Vec::new(),
            spin_deg: 0.0,
            last_tick: None,
            player_error: None,
            playlist_error: None,
            list_scroll_to: None,
            search_active: false,
            search_query: String::new(),
            selected_track: None,
            seek_drag: None,
            marquee_scroll: 0.0,
            autoplay_pending,
        }
    }
}
