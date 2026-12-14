use player_core::TrackData;

use super::status::NetworkStatus;

#[derive(Clone, Debug)]
pub enum NetworkNotice {
    Status {
        generation: u64,
        address: String,
        status: NetworkStatus,
        error: Option<String>,
    },
    Playlist {
        generation: u64,
        address: String,
        tracks: Vec<TrackData>,
    },
    SseRefresh {
        generation: u64,
        address: String,
    },
}
