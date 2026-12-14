use std::env::var_os;

use crate::constants::{
    ENV_COLORTERM, ENV_LC_ALL, ENV_LC_CTYPE, ENV_LANG, TRUECOLOR,
    TRUECOLOR_24BIT, UTF8_COMPACT, UTF8_HYPHEN,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct TerminalCapabilities {
    pub unicode: bool,
    pub truecolor: bool,
}

impl TerminalCapabilities {
    pub fn detect() -> Self {
        Self {
            unicode: locale_unicode(),
            truecolor: colorterm_truecolor(),
        }
    }
}

fn locale_unicode() -> bool {
    for name in [ENV_LC_ALL, ENV_LC_CTYPE, ENV_LANG] {
        let Some(value) = var_os(name) else {
            continue;
        };
        if value.is_empty() {
            continue;
        }
        let lower = value.to_string_lossy().to_ascii_lowercase();
        return lower.contains(UTF8_HYPHEN)
            || lower.contains(UTF8_COMPACT);
    }
    false
}

fn colorterm_truecolor() -> bool {
    let Some(value) = var_os(ENV_COLORTERM) else {
        return false;
    };
    let lower = value.to_string_lossy().to_ascii_lowercase();
    lower.contains(TRUECOLOR) || lower.contains(TRUECOLOR_24BIT)
}
