use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use player_core::{Command, QuicSession, SseCancelToken, TrackData};

use super::notice::NetworkNotice;
use super::sink::Sink;
use super::state::NetworkState;
use super::status::NetworkStatus;
use crate::notify::NoticeTx;

pub(super) fn run_connect(
    generation: u64,
    address: String,
    sender: NoticeTx<NetworkNotice>,
    sessions: HashMap<String, Arc<QuicSession>>,
    state_arc: Arc<Mutex<NetworkState>>,
    generation_arc: Arc<AtomicU64>,
) {
    if is_stale(generation, &generation_arc) {
        return;
    }

    let cached = sessions.get(&address).cloned();
    let session = match cached {
        Some(session) => Some(session),
        None => match QuicSession::connect(address.clone()) {
            Ok(session) => Some(session),
            Err(err) => {
                send_notice(
                    &sender,
                    NetworkNotice::Status {
                        generation,
                        address,
                        status: NetworkStatus::Disconnected,
                        error: Some(err.to_string()),
                    },
                );
                return;
            }
        },
    };

    let Some(session) = session else {
        return;
    };
    if is_stale(generation, &generation_arc) {
        return;
    }

    {
        let mut state = lock(&state_arc);
        if state.enabled
            && state.address == address
            && generation_arc.load(Ordering::SeqCst) == generation
        {
            state.sessions.insert(address.clone(), session.clone());
        } else {
            return;
        }
    }

    fetch_and_publish(
        generation,
        &address,
        &session,
        &sender,
        &state_arc,
        &generation_arc,
    );
    if is_stale(generation, &generation_arc) {
        return;
    }

    let token = SseCancelToken::new();
    {
        let mut state = lock(&state_arc);
        if !state.enabled
            || state.address != address
            || generation_arc.load(Ordering::SeqCst) != generation
        {
            token.cancel();
            return;
        }
        if let Some(old) = state.cancel.replace(token.clone()) {
            old.cancel();
        }
    }

    session.subscribe_sse_with_cancel(
        Box::new(Sink {
            generation,
            address: address.clone(),
            sender: sender.clone(),
            generation_arc: generation_arc.clone(),
        }),
        token,
    );

    if !is_stale(generation, &generation_arc) {
        let mut state = lock(&state_arc);
        if state.address == address
            && generation_arc.load(Ordering::SeqCst) != generation
        {
            // superseded by newer generation; keep cache
        } else if state.address == address {
            state.sessions.remove(&address);
            state.cancel.take();
            send_notice(
                &sender,
                NetworkNotice::Status {
                    generation,
                    address,
                    status: NetworkStatus::Disconnected,
                    error: Some(
                        "подписка на обновления завершилась".to_owned(),
                    ),
                },
            );
        }
    }
}

pub(super) fn fetch_and_publish(
    generation: u64,
    address: &str,
    session: &Arc<QuicSession>,
    sender: &NoticeTx<NetworkNotice>,
    state_arc: &Arc<Mutex<NetworkState>>,
    generation_arc: &Arc<AtomicU64>,
) {
    if is_stale(generation, generation_arc) {
        return;
    }
    match session.send_command_result(Command::GetPlaylist, Vec::new()) {
        Ok(bytes) => {
            if is_stale(generation, generation_arc) {
                return;
            }
            let text = String::from_utf8_lossy(&bytes);
            let tracks = parse_playlist(&text);
            send_notice(
                sender,
                NetworkNotice::Status {
                    generation,
                    address: address.to_owned(),
                    status: NetworkStatus::Connected,
                    error: None,
                },
            );
            send_notice(
                sender,
                NetworkNotice::Playlist {
                    generation,
                    address: address.to_owned(),
                    tracks,
                },
            );
        }
        Err(err) => {
            if is_stale(generation, generation_arc) {
                return;
            }
            let mut state = lock(state_arc);
            if state.address == address {
                state.sessions.remove(address);
            }
            send_notice(
                sender,
                NetworkNotice::Status {
                    generation,
                    address: address.to_owned(),
                    status: NetworkStatus::Disconnected,
                    error: Some(err.to_string()),
                },
            );
        }
    }
}

fn parse_playlist(text: &str) -> Vec<TrackData> {
    let mut tracks = Vec::new();
    for line in text.lines() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let song_path = line.trim_start_matches('/');
        let file_name = song_path.rsplit('/').next().unwrap_or(song_path);
        let track_name = file_name
            .rsplit_once('.')
            .map(|(name, _)| name)
            .unwrap_or(file_name)
            .to_owned();
        let track_index = tracks.len() as i32;
        tracks.push(TrackData {
            track_url: song_path.to_owned(),
            track_name,
            track_index,
            is_local: false,
        });
    }
    tracks
}

pub(super) fn is_stale(
    generation: u64,
    current: &Arc<AtomicU64>,
) -> bool {
    current.load(Ordering::SeqCst) != generation
}

fn send_notice(
    sender: &NoticeTx<NetworkNotice>,
    notice: NetworkNotice,
) {
    let _ = sender.send(notice);
}

pub(super) fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|error| error.into_inner())
}
