use std::sync::Arc;

use player_core::{Player, PlayerError, PlayerEvent, TrackData};

pub enum PlayerNotice {
    Ready(Arc<Player>),
    Failed(PlayerError),
    Event(PlayerEvent),
    Playlist(Vec<TrackData>),
    PlaylistFailed(String),
}
