use std::collections::BTreeSet;

use super::binding::{make_binding, TerminalHotkeyBinding};
use super::constants::MAX_TERMINAL_COMBO_KEYS;
use super::key::{parse_key, TerminalKey};

pub fn parse_terminal_binding(
    value: &str,
) -> Option<TerminalHotkeyBinding> {
    let mut keys = BTreeSet::new();
    for part in value.split('+') {
        let part = part.trim();
        if part.is_empty() {
            return None;
        }
        let key: TerminalKey = parse_key(part)?;
        keys.insert(key);
        if keys.len() > MAX_TERMINAL_COMBO_KEYS {
            return None;
        }
    }
    make_binding(keys)
}
