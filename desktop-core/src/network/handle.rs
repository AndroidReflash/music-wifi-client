use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::thread;

use player_core::QuicSession;

use super::notice::NetworkNotice;
use super::run::{fetch_and_publish, lock, run_connect};
use super::state::NetworkState;
use super::status::NetworkStatus;
use crate::notify::{NoticeTx, Wakeup};

pub struct NetworkHandle {
    sender: NoticeTx<NetworkNotice>,
    generation: Arc<AtomicU64>,
    state: Arc<Mutex<NetworkState>>,
}

impl NetworkHandle {
    pub fn start(wakeup: Wakeup) -> (Self, Receiver<NetworkNotice>) {
        let (sender_tx, notices) = mpsc::channel();
        (
            Self {
                sender: NoticeTx::new(sender_tx, wakeup),
                generation: Arc::new(AtomicU64::new(0)),
                state: Arc::new(Mutex::new(NetworkState {
                    address: String::new(),
                    enabled: false,
                    cancel: None,
                    worker: None,
                    sessions: HashMap::new(),
                })),
            },
            notices,
        )
    }

    pub fn generation(&self) -> u64 {
        self.generation.load(Ordering::SeqCst)
    }

    pub fn apply(&self, enabled: bool, address: String) {
        let generation = self.generation.fetch_add(1, Ordering::SeqCst) + 1;
        let address = address.trim().to_owned();

        let mut state = lock(&self.state);
        state.enabled = enabled;
        state.address = address.clone();
        if let Some(token) = state.cancel.take() {
            token.cancel();
        }
        state.worker.take();

        if !enabled || address.is_empty() {
            send_status(
                &self.sender,
                generation,
                address,
                NetworkStatus::Disconnected,
                if enabled {
                    Some("адрес сервера не задан".to_owned())
                } else {
                    None
                },
            );
            return;
        }

        send_status(
            &self.sender,
            generation,
            address.clone(),
            NetworkStatus::Connecting,
            None,
        );

        let sender = self.sender.clone();
        let sessions = state.sessions.clone();
        let state_arc = self.state.clone();
        let generation_arc = self.generation.clone();
        let spawned = thread::Builder::new()
            .name("network-connect".to_owned())
            .spawn(move || {
                run_connect(
                    generation,
                    address,
                    sender,
                    sessions,
                    state_arc,
                    generation_arc,
                )
            });
        match spawned {
            Ok(handle) => state.worker = Some(handle),
            Err(err) => send_status(
                &self.sender,
                generation,
                state.address.clone(),
                NetworkStatus::Disconnected,
                Some(format!("поток сети не запустился: {err}")),
            ),
        }
    }

    pub fn refresh_playlist(&self) {
        let generation = self.generation.load(Ordering::SeqCst);
        let (address, enabled, session) = {
            let state = lock(&self.state);
            (
                state.address.clone(),
                state.enabled,
                state.sessions.get(&state.address).cloned(),
            )
        };
        if !enabled || address.is_empty() {
            return;
        }
        let Some(session) = session else {
            self.apply(true, address);
            return;
        };

        let sender = self.sender.clone();
        let state_arc = self.state.clone();
        let generation_arc = self.generation.clone();
        let _ = thread::Builder::new()
            .name("network-refresh".to_owned())
            .spawn(move || {
                fetch_and_publish(
                    generation,
                    &address,
                    &session,
                    &sender,
                    &state_arc,
                    &generation_arc,
                );
            });
    }

    pub fn session_for(&self, address: &str) -> Option<Arc<QuicSession>> {
        let address = address.trim();
        if address.is_empty() {
            return None;
        }
        lock(&self.state).sessions.get(address).cloned()
    }

    pub fn stop(&self) {
        let _ = self.generation.fetch_add(1, Ordering::SeqCst);
        let mut state = lock(&self.state);
        state.enabled = false;
        if let Some(token) = state.cancel.take() {
            token.cancel();
        }
        state.worker.take();
    }
}

impl Drop for NetworkHandle {
    fn drop(&mut self) {
        self.stop();
    }
}

fn send_status(
    sender: &NoticeTx<NetworkNotice>,
    generation: u64,
    address: String,
    status: NetworkStatus,
    error: Option<String>,
) {
    let notice = NetworkNotice::Status {
        generation,
        address,
        status,
        error,
    };
    let _ = sender.send(notice);
}
