use crate::settings::{HotkeyAction, PhysicalKeyId};

use super::state::GlobalHotkeysState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GlobalHotkeyNotice {
    Status(GlobalHotkeysState),
    Action(HotkeyAction),
    Capture {
        key: PhysicalKeyId,
        pressed: bool,
    },
}
