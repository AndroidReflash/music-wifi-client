use std::sync::mpsc::Receiver;

use desktop_core::settings::ComboTracker;

use crate::platform::hotkeys::{
    GlobalHotkeyNotice, GlobalHotkeysHandle, GlobalHotkeysState,
};

pub struct HotkeysUiState {
    pub combo: ComboTracker,
    pub global: GlobalHotkeysHandle,
    pub notices: Receiver<GlobalHotkeyNotice>,
    pub state: GlobalHotkeysState,
}

impl HotkeysUiState {
    pub fn new(
        global: GlobalHotkeysHandle,
        notices: Receiver<GlobalHotkeyNotice>,
        state: GlobalHotkeysState,
    ) -> Self {
        Self {
            combo: ComboTracker::new(),
            global,
            notices,
            state,
        }
    }
}
