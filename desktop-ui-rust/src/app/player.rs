use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread;

use eframe::egui;

use super::repaint::RepaintTx;

use player_core::{
    BandsListener, FolderWatcher, FolderWatcherCallback, Player, PlayerError, PlayerEvent,
    PlayerListener, TrackData,
};

pub enum PlayerNotice {
    Ready(Arc<Player>),
    Failed(PlayerError),
    Event(PlayerEvent),
    Playlist(Vec<TrackData>),
    PlaylistFailed(String),
}

pub struct PlayerHandle {
    notices: Receiver<PlayerNotice>,
    bands: Receiver<Vec<f64>>,
    sender: RepaintTx<PlayerNotice>,
    watcher: Arc<Mutex<Option<Arc<FolderWatcher>>>>,
    watcher_generation: Arc<AtomicU64>,
}

impl PlayerHandle {
    pub fn start(folder_path: String, ctx: egui::Context) -> Self {
        let (sender_tx, notices) = mpsc::channel();
        let (bands_tx, bands) = mpsc::channel();
        let sender = RepaintTx::new(sender_tx, ctx.clone());
        let bands_sender = RepaintTx::new(bands_tx, ctx);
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

struct PlayerListenerSink {
    sender: RepaintTx<PlayerNotice>,
}

impl PlayerListener for PlayerListenerSink {
    fn on_event(&self, event: PlayerEvent) {
        send(&self.sender, PlayerNotice::Event(event));
    }
}

struct BandsListenerSink {
    sender: RepaintTx<Vec<f64>>,
}

impl BandsListener for BandsListenerSink {
    fn on_bands(&self, bands: Vec<f64>) {
        let _ = self.sender.send(bands);
    }
}

struct FolderWatcherSink {
    sender: RepaintTx<PlayerNotice>,
}

impl FolderWatcherCallback for FolderWatcherSink {
    fn on_changed(&self, tracks: Vec<TrackData>) {
        send(&self.sender, PlayerNotice::Playlist(tracks));
    }
}

fn start_player(sender: RepaintTx<PlayerNotice>, bands_sender: RepaintTx<Vec<f64>>) {
    let thread_sender = sender.clone();

    let spawned = thread::Builder::new()
        .name("player-startup".to_owned())
        .spawn(move || {
            let result = Player::new(
                Box::new(PlayerListenerSink {
                    sender: thread_sender.clone(),
                }),
                Box::new(BandsListenerSink {
                    sender: bands_sender,
                }),
                None,
            );

            match result {
                Ok(player) => send(&thread_sender, PlayerNotice::Ready(player)),
                Err(error) => send(&thread_sender, PlayerNotice::Failed(error)),
            }
        });

    if let Err(error) = spawned {
        send(
            &sender,
            PlayerNotice::Failed(PlayerError::Gone {
                reason: format!("поток плеера не запустился: {error}"),
            }),
        );
    }
}

fn start_watcher(
    folder_path: String,
    sender: RepaintTx<PlayerNotice>,
    watcher: Arc<Mutex<Option<Arc<FolderWatcher>>>>,
    generation: Arc<AtomicU64>,
) {
    if folder_path.trim().is_empty() {
        return;
    }

    let current_generation = generation.load(Ordering::SeqCst);
    let thread_sender = sender.clone();

    let spawned = thread::Builder::new()
        .name("folder-watcher".to_owned())
        .spawn(move || {
            if !Path::new(&folder_path).is_dir() {
                send(
                    &thread_sender,
                    PlayerNotice::PlaylistFailed(format!("папка не найдена: {folder_path}")),
                );
                return;
            }

            let instance = FolderWatcher::new(
                folder_path,
                Box::new(FolderWatcherSink {
                    sender: thread_sender,
                }),
            );

            let mut slot = lock(&watcher);
            if generation.load(Ordering::SeqCst) == current_generation {
                *slot = Some(instance);
            } else {
                drop(slot);
                instance.stop();
            }
        });

    if let Err(error) = spawned {
        send(
            &sender,
            PlayerNotice::PlaylistFailed(format!("поток наблюдателя не запустился: {error}")),
        );
    }
}

fn send(sender: &RepaintTx<PlayerNotice>, notice: PlayerNotice) {
    let _ = sender.send(notice);
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|error| error.into_inner())
}
