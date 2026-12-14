use desktop_core::settings;
use player_core::RepeatMode;

use super::App;

pub fn settings_repeat(on: bool) -> RepeatMode {
    if on {
        RepeatMode::One
    } else {
        RepeatMode::Off
    }
}

pub fn save(app: &App) {
    if let Err(error) = settings::save(&app.settings) {
        eprintln!("musicwifi: {error}");
    }
}
