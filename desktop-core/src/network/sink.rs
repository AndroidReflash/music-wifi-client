use std::sync::atomic::AtomicU64;
use std::sync::Arc;

use player_core::SseCallback;

use super::notice::NetworkNotice;
use super::run::is_stale;
use crate::notify::NoticeTx;

pub(super) struct Sink {
    pub(super) generation: u64,
    pub(super) address: String,
    pub(super) sender: NoticeTx<NetworkNotice>,
    pub(super) generation_arc: Arc<AtomicU64>,
}

impl SseCallback for Sink {
    fn on_event(&self, _message: String) {
        if is_stale(self.generation, &self.generation_arc) {
            return;
        }
        let notice = NetworkNotice::SseRefresh {
            generation: self.generation,
            address: self.address.clone(),
        };
        let _ = self.sender.send(notice);
    }
}
