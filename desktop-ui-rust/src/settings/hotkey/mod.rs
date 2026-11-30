mod action;
mod binding;
mod combo;
mod from_egui;
mod physical;
#[cfg(unix)]
pub mod x11;

pub use action::HotkeyAction;
pub use binding::{HotkeyBinding, HotkeyParseError, MAX_COMBO_KEYS};
pub use combo::ComboTracker;
pub use from_egui::code_from_egui;
pub use physical::PhysicalKeyId;
