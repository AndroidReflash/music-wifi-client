use std::env::{var, var_os};

use crate::constants::{
    ENV_WAYLAND_DISPLAY, ENV_XDG_SESSION_TYPE, SESSION_WAYLAND,
};

pub fn wayland_session() -> bool {
    var_os(ENV_WAYLAND_DISPLAY).is_some()
        || matches!(
            var(ENV_XDG_SESSION_TYPE),
            Ok(value) if value.eq_ignore_ascii_case(SESSION_WAYLAND)
        )
}

pub fn wayland_unavailable_reason() -> String {
    "глобальные клавиши в Wayland недоступны".to_owned()
}
