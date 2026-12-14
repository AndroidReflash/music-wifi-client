use std::collections::HashMap;
use std::sync::Arc;
use std::thread;

use player_core::{QuicSession, SseCancelToken};

pub(super) struct NetworkState {
    pub(super) address: String,
    pub(super) enabled: bool,
    pub(super) cancel: Option<Arc<SseCancelToken>>,
    pub(super) worker: Option<thread::JoinHandle<()>>,
    pub(super) sessions: HashMap<String, Arc<QuicSession>>,
}
