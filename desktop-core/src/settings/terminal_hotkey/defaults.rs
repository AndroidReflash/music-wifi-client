use std::collections::BTreeMap;

use super::binding::{single_binding, TerminalHotkeyBinding};
use super::key::TerminalKey;
use crate::settings::HotkeyAction;

pub fn default_terminal_hotkeys(
) -> BTreeMap<HotkeyAction, TerminalHotkeyBinding> {
    let mut map = BTreeMap::new();
    insert(
        &mut map,
        HotkeyAction::Shuffle,
        TerminalKey::Char('s'),
    );
    insert(
        &mut map,
        HotkeyAction::Previous,
        TerminalKey::Char('p'),
    );
    insert(
        &mut map,
        HotkeyAction::PlayPause,
        TerminalKey::Space,
    );
    insert(
        &mut map,
        HotkeyAction::Next,
        TerminalKey::Char('n'),
    );
    insert(
        &mut map,
        HotkeyAction::Repeat,
        TerminalKey::Char('o'),
    );
    insert(
        &mut map,
        HotkeyAction::Rewind,
        TerminalKey::Left,
    );
    insert(
        &mut map,
        HotkeyAction::Forward,
        TerminalKey::Right,
    );
    insert(
        &mut map,
        HotkeyAction::VolumeDown,
        TerminalKey::Char('-'),
    );
    insert(
        &mut map,
        HotkeyAction::VolumeUp,
        TerminalKey::Char('+'),
    );
    map
}

fn insert(
    map: &mut BTreeMap<HotkeyAction, TerminalHotkeyBinding>,
    action: HotkeyAction,
    key: TerminalKey,
) {
    map.insert(action, single_binding(key));
}
