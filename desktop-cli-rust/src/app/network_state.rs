use std::sync::mpsc::Receiver;

use desktop_core::network::{
    NetworkHandle, NetworkNotice, NetworkStatus,
};

pub struct NetworkState {
    pub(crate) handle: NetworkHandle,
    pub(crate) notices: Receiver<NetworkNotice>,
    pub(crate) status: NetworkStatus,
    pub(crate) error: Option<String>,
    pub(crate) generation: u64,
}

impl NetworkState {
    pub(crate) fn new(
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
