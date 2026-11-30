mod color;
pub mod hotkey;
pub mod palette;
mod settings;
mod store;

pub use color::{ColorError, ThemeColor};
pub use hotkey::{code_from_egui, ComboTracker, HotkeyAction, HotkeyBinding, HotkeyParseError, PhysicalKeyId, MAX_COMBO_KEYS};
pub use settings::Settings;
pub use store::{load, save, settings_path, SettingsError};
