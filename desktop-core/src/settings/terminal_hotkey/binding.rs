use std::collections::BTreeSet;

use super::constants::MAX_TERMINAL_COMBO_KEYS;
use super::key::{key_display_name, TerminalKey};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TerminalHotkeyBinding {
    keys: BTreeSet<TerminalKey>,
}

pub fn make_binding(
    keys: impl IntoIterator<Item = TerminalKey>,
) -> Option<TerminalHotkeyBinding> {
    let keys: BTreeSet<TerminalKey> = keys.into_iter().collect();
    if keys.is_empty() || keys.len() > MAX_TERMINAL_COMBO_KEYS {
        return None;
    }
    Some(TerminalHotkeyBinding { keys })
}

pub fn single_binding(
    key: TerminalKey,
) -> TerminalHotkeyBinding {
    TerminalHotkeyBinding {
        keys: BTreeSet::from([key]),
    }
}

pub fn binding_keys(
    binding: &TerminalHotkeyBinding,
) -> &BTreeSet<TerminalKey> {
    &binding.keys
}

pub fn binding_matches(
    binding: &TerminalHotkeyBinding,
    keys: &BTreeSet<TerminalKey>,
) -> bool {
    &binding.keys == keys
}

pub fn format_binding(
    binding: &TerminalHotkeyBinding,
) -> String {
    binding
        .keys
        .iter()
        .map(key_display_name)
        .collect::<Vec<_>>()
        .join("+")
}
