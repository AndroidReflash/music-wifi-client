pub mod wayland;
#[cfg(unix)]
pub mod x11;
#[cfg(windows)]
pub mod windows;

mod wayland_session;

pub use desktop_core::global_hotkeys::{
    GlobalHotkeyNotice, GlobalHotkeysState,
};
pub use wayland_session::wayland_session;

#[cfg(unix)]
pub use x11::{GlobalHotkeysHandle, spawn};
#[cfg(windows)]
pub use windows::{GlobalHotkeysHandle, spawn};
