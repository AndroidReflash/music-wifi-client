use desktop_core::settings::sql;
use desktop_core::settings::SettingsDbError;
use player_core::RepeatMode;

use super::App;

pub fn settings_repeat(on: bool) -> RepeatMode {
    if on {
        RepeatMode::One
    } else {
        RepeatMode::Off
    }
}

fn log_error(result: Result<(), SettingsDbError>) {
    if let Err(error) = result {
        eprintln!("musicwifi: {error}");
    }
}

pub fn save_shuffle(app: &App) {
    log_error(sql::write::set_bool_default(
        "shuffle",
        app.settings.shuffle,
    ));
}

pub fn save_repeat(app: &App) {
    log_error(sql::write::set_bool_default(
        "repeat",
        app.settings.repeat,
    ));
}

pub fn save_volume(app: &App) {
    log_error(sql::write::set_f32_default(
        "volume",
        app.settings.volume,
    ));
}

pub fn save_folder_address(app: &App) {
    log_error(sql::write::set_string_default(
        "folder_address",
        &app.settings.folder_address,
    ));
}

pub fn save_server_address(app: &App) {
    log_error(sql::write::set_string_default(
        "server_address",
        &app.settings.server_address,
    ));
}

pub fn save_is_local(app: &App) {
    log_error(sql::write::set_bool_default(
        "is_local",
        app.settings.is_local,
    ));
}

pub fn save_show_visualizer(app: &App) {
    log_error(sql::write::set_bool_default(
        "show_visualizer",
        app.settings.show_visualizer,
    ));
}

pub fn save_show_cover(app: &App) {
    log_error(sql::write::set_bool_default(
        "show_cover",
        app.settings.show_cover,
    ));
}

pub fn save_show_cover_image(app: &App) {
    log_error(sql::write::set_bool_default(
        "show_cover_image",
        app.settings.show_cover_image,
    ));
}

pub fn save_visualizer_ring(app: &App) {
    log_error(sql::write::set_bool_default(
        "visualizer_ring",
        app.settings.visualizer_ring,
    ));
}

pub fn save_cover_small(app: &App) {
    log_error(sql::write::set_bool_default(
        "cover_small",
        app.settings.cover_small,
    ));
}

pub fn save_autoplay(app: &App) {
    log_error(sql::write::set_bool_default(
        "autoplay",
        app.settings.autoplay,
    ));
}

pub fn save_theme_color(app: &App) {
    log_error(sql::write::set_theme_color_default(
        "theme_color",
        app.settings.theme_color,
    ));
}

pub fn save_hotkeys_global(app: &App) {
    log_error(sql::write::set_bool_default(
        "hotkeys_global",
        app.settings.hotkeys_global,
    ));
}

pub fn save_hotkeys(app: &App) {
    log_error(sql::write::set_hotkeys_default(
        &app.settings.hotkeys,
    ));
}

pub fn save_output_device(app: &App) {
    log_error(sql::write::set_string_default(
        "output_device",
        &app.settings.output_device,
    ));
}

pub fn save_equalizer(app: &App) {
    log_error(sql::write::set_equalizer_default(
        &app.settings.equalizer,
    ));
}
