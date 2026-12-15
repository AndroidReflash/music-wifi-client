use std::collections::BTreeMap;
use std::path::Path;

use rusqlite::{params, Connection};

use super::error::{from_sql, SettingsDbError};
use super::path::{open, open_default};
use crate::settings::hotkey::{HotkeyAction, HotkeyBinding};
use crate::settings::render_mode::RenderMode;
use crate::settings::terminal_hotkey::{
    format_binding, TerminalHotkeyBinding,
};
use crate::settings::theme_color::ThemeColor;

pub fn set_string(
    path: &Path,
    key: &str,
    value: &str,
) -> Result<(), SettingsDbError> {
    let connection = open(path)?;
    set_string_conn(&connection, key, value)
}

pub fn set_string_default(
    key: &str,
    value: &str,
) -> Result<(), SettingsDbError> {
    let connection = open_default()?;
    set_string_conn(&connection, key, value)
}

pub fn set_bool_default(
    key: &str,
    value: bool,
) -> Result<(), SettingsDbError> {
    let text = if value { "1" } else { "0" };
    set_string_default(key, text)
}

pub fn set_f32_default(
    key: &str,
    value: f32,
) -> Result<(), SettingsDbError> {
    set_string_default(key, &value.to_string())
}

pub fn set_theme_color_default(
    key: &str,
    value: ThemeColor,
) -> Result<(), SettingsDbError> {
    set_string_default(key, &value.to_hex())
}

pub fn set_render_mode_default(
    key: &str,
    value: RenderMode,
) -> Result<(), SettingsDbError> {
    set_string_default(key, value.label())
}

pub fn set_equalizer_default(
    values: &[f32],
) -> Result<(), SettingsDbError> {
    let text = values
        .iter()
        .map(|value| value.to_string())
        .collect::<Vec<String>>()
        .join(",");
    set_string_default("equalizer", &text)
}

pub fn set_hotkeys_default(
    values: &BTreeMap<HotkeyAction, HotkeyBinding>,
) -> Result<(), SettingsDbError> {
    let text = values
        .iter()
        .map(|(action, binding)| {
            format!("{}={}", action_name(*action), binding)
        })
        .collect::<Vec<String>>()
        .join("\n");
    set_string_default("hotkeys", &text)
}

pub fn set_terminal_hotkeys_default(
    values: &BTreeMap<HotkeyAction, TerminalHotkeyBinding>,
) -> Result<(), SettingsDbError> {
    let text = values
        .iter()
        .map(|(action, binding)| {
            format!(
                "{}={}",
                action_name(*action),
                format_binding(binding)
            )
        })
        .collect::<Vec<String>>()
        .join("\n");
    set_string_default("terminal_hotkeys", &text)
}

fn set_string_conn(
    connection: &Connection,
    key: &str,
    value: &str,
) -> Result<(), SettingsDbError> {
    connection
        .execute(
            "INSERT INTO settings(key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![key, value],
        )
        .map_err(from_sql)?;
    Ok(())
}

pub fn action_name(action: HotkeyAction) -> &'static str {
    match action {
        HotkeyAction::Shuffle => "shuffle",
        HotkeyAction::Previous => "previous",
        HotkeyAction::PlayPause => "play_pause",
        HotkeyAction::Next => "next",
        HotkeyAction::Repeat => "repeat",
        HotkeyAction::Rewind => "rewind",
        HotkeyAction::Forward => "forward",
        HotkeyAction::VolumeDown => "volume_down",
        HotkeyAction::VolumeUp => "volume_up",
    }
}

pub fn action_from_name(name: &str) -> Option<HotkeyAction> {
    match name {
        "shuffle" => Some(HotkeyAction::Shuffle),
        "previous" => Some(HotkeyAction::Previous),
        "play_pause" => Some(HotkeyAction::PlayPause),
        "next" => Some(HotkeyAction::Next),
        "repeat" => Some(HotkeyAction::Repeat),
        "rewind" => Some(HotkeyAction::Rewind),
        "forward" => Some(HotkeyAction::Forward),
        "volume_down" => Some(HotkeyAction::VolumeDown),
        "volume_up" => Some(HotkeyAction::VolumeUp),
        _ => None,
    }
}
