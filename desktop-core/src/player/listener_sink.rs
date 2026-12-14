use player_core::{PlayerEvent, PlayerListener};

use super::notice::PlayerNotice;
use crate::notify::NoticeTx;

pub(super) struct PlayerListenerSink {
    pub(super) sender: NoticeTx<PlayerNotice>,
}

impl PlayerListener for PlayerListenerSink {
    fn on_event(&self, event: PlayerEvent) {
        let _ = self.sender.send(PlayerNotice::Event(event));
    }
}
