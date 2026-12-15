use std::sync::mpsc::Receiver;

use desktop_core::network::{NetworkHandle, NetworkNotice, NetworkStatus};

pub struct NetworkUiState {
    pub handle: NetworkHandle,
    pub notices: Receiver<NetworkNotice>,
    pub status: NetworkStatus,
    pub error: Option<String>,
    pub generation: u64,
}

impl NetworkUiState {
    pub fn new(
        handle: NetworkHandle,
        notices: Receiver<NetworkNotice>,
    ) -> Self {
        Self {
            handle,
            notices,
            status: NetworkStatus::Disconnected,
            error: None,
            generation: 0,
        }
    }
}
