mod color_error;
pub mod hotkey;
pub mod palette;
mod render_mode;
mod settings;
pub mod sql;
pub mod terminal_hotkey;
mod theme_color;

pub use color_error::ColorError;
pub use hotkey::{
    ComboTracker, HotkeyAction, HotkeyBinding, HotkeyParseError,
    PhysicalKeyId, MAX_COMBO_KEYS,
};
pub use render_mode::RenderMode;
pub use settings::Settings;
pub use sql::error::SettingsDbError;
pub use sql::path::settings_db_path;
pub use sql::read::load;
pub use terminal_hotkey::{
    binding_keys, binding_matches, default_terminal_hotkeys,
    format_binding, make_binding, parse_key, parse_terminal_binding,
    single_binding, TerminalHotkeyBinding,
    TerminalKey, MAX_TERMINAL_COMBO_KEYS,
};
pub use theme_color::ThemeColor;
