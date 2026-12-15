use std::collections::BTreeSet;
use std::sync::mpsc::Receiver;

use desktop_core::global_hotkeys::{
    GlobalHotkeyNotice, GlobalHotkeysHandle, GlobalHotkeysState,
};
use desktop_core::settings::PhysicalKeyId;

pub struct GlobalHotkeysUiState {
    pub(crate) handle: GlobalHotkeysHandle,
    pub(crate) notices: Receiver<GlobalHotkeyNotice>,
    pub(crate) state: GlobalHotkeysState,
    pub(crate) selected: usize,
    pub(crate) first: usize,
    pub(crate) capture_pressed: BTreeSet<PhysicalKeyId>,
    pub(crate) capture_max: BTreeSet<PhysicalKeyId>,
    pub(crate) capture_committed: bool,
}

impl GlobalHotkeysUiState {
    pub(crate) fn new(
        handle: GlobalHotkeysHandle,
        notices: Receiver<GlobalHotkeyNotice>,
    ) -> Self {
        Self {
            handle,
            notices,
            state: GlobalHotkeysState::Off,
            selected: 0,
            first: 0,
            capture_pressed: BTreeSet::new(),
            capture_max: BTreeSet::new(),
            capture_committed: false,
        }
    }
}
