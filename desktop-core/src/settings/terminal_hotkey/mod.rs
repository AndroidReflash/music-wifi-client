mod binding;
mod constants;
mod defaults;
mod key;
mod parse;

pub use binding::{
    binding_keys, binding_matches, format_binding, make_binding,
    single_binding, TerminalHotkeyBinding,
};
pub use constants::MAX_TERMINAL_COMBO_KEYS;
pub use defaults::default_terminal_hotkeys;
pub use key::{key_display_name, parse_key, TerminalKey};
pub use parse::parse_terminal_binding;
