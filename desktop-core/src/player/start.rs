use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread;

use player_core::{FolderWatcher, Player, PlayerError};

use super::bands_sink::BandsListenerSink;
use super::folder_sink::FolderWatcherSink;
use super::listener_sink::PlayerListenerSink;
use super::notice::PlayerNotice;
use crate::notify::NoticeTx;

pub(super) fn start_player(
    sender: NoticeTx<PlayerNotice>,
    bands_sender: NoticeTx<Vec<f64>>,
) {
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
                Ok(player) => {
                    let _ = thread_sender.send(PlayerNotice::Ready(player));
                }
                Err(error) => {
                    let _ = thread_sender.send(PlayerNotice::Failed(error));
                }
            }
        });

    if let Err(error) = spawned {
        let _ = sender.send(PlayerNotice::Failed(PlayerError::Gone {
            reason: format!("поток плеера не запустился: {error}"),
        }));
    }
}

pub(super) fn start_watcher(
    folder_path: String,
    sender: NoticeTx<PlayerNotice>,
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
                let _ = thread_sender.send(PlayerNotice::PlaylistFailed(
                    format!("папка не найдена: {folder_path}"),
                ));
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
        let _ = sender.send(PlayerNotice::PlaylistFailed(
            format!("поток наблюдателя не запустился: {error}"),
        ));
    }
}

pub(super) fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|error| error.into_inner())
}
