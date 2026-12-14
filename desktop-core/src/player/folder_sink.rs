use player_core::{FolderWatcherCallback, TrackData};

use super::notice::PlayerNotice;
use crate::notify::NoticeTx;

pub(super) struct FolderWatcherSink {
    pub(super) sender: NoticeTx<PlayerNotice>,
}

impl FolderWatcherCallback for FolderWatcherSink {
    fn on_changed(&self, tracks: Vec<TrackData>) {
        let _ = self.sender.send(PlayerNotice::Playlist(tracks));
    }
}
