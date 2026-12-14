use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};

use player_core::FolderWatcher;

use super::notice::PlayerNotice;
use super::start::{lock, start_player, start_watcher};
use crate::notify::{NoticeTx, Wakeup};

pub struct PlayerHandle {
    notices: Receiver<PlayerNotice>,
    bands: Receiver<Vec<f64>>,
    sender: NoticeTx<PlayerNotice>,
    watcher: Arc<Mutex<Option<Arc<FolderWatcher>>>>,
    watcher_generation: Arc<AtomicU64>,
}

impl PlayerHandle {
    pub fn start(folder_path: String, wakeup: Wakeup) -> Self {
        let (sender_tx, notices) = mpsc::channel();
        let (bands_tx, bands) = mpsc::channel();
        let sender = NoticeTx::new(sender_tx, wakeup.clone());
        let bands_sender = NoticeTx::new(bands_tx, wakeup);
        let watcher = Arc::new(Mutex::new(None));
        let watcher_generation = Arc::new(AtomicU64::new(0));

        start_player(sender.clone(), bands_sender);
        start_watcher(
            folder_path,
            sender.clone(),
            watcher.clone(),
            watcher_generation.clone(),
        );

        Self {
            notices,
            bands,
            sender,
            watcher,
            watcher_generation,
        }
    }

    pub fn try_recv_notice(&self) -> Option<PlayerNotice> {
        self.notices.try_recv().ok()
    }

    pub fn drain_bands(&self) -> Option<Vec<f64>> {
        let mut latest = None;
        while let Ok(bands) = self.bands.try_recv() {
            latest = Some(bands);
        }
        latest
    }

    pub fn set_folder(&self, folder_path: String) {
        self.watcher_generation.fetch_add(1, Ordering::SeqCst);
        if let Some(watcher) = lock(&self.watcher).take() {
            watcher.stop();
        }
        start_watcher(
            folder_path,
            self.sender.clone(),
            self.watcher.clone(),
            self.watcher_generation.clone(),
        );
    }

    pub fn take_watcher(&self) -> Option<Arc<FolderWatcher>> {
        self.watcher_generation.fetch_add(1, Ordering::SeqCst);
        lock(&self.watcher).take()
    }

    pub fn stop(&self) {
        if let Some(watcher) = self.take_watcher() {
            watcher.stop();
        }
    }
}

impl Drop for PlayerHandle {
    fn drop(&mut self) {
        self.stop();
    }
}
