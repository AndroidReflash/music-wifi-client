use std::collections::BTreeMap;
use std::path::Path;

use rusqlite::{params, Connection, OptionalExtension};

use super::error::{from_sql, SettingsDbError};
use super::path::{open, open_default};
use super::write::action_from_name;
use crate::settings::hotkey::{HotkeyAction, HotkeyBinding};
use crate::settings::render_mode::RenderMode;
use crate::settings::settings::Settings;
use crate::settings::terminal_hotkey::{
    default_terminal_hotkeys, parse_terminal_binding,
    TerminalHotkeyBinding,
};
use crate::settings::theme_color::ThemeColor;

pub fn load() -> Result<Settings, SettingsDbError> {
    let connection = open_default()?;
    load_from_conn(&connection)
}

pub fn load_from(path: &Path) -> Result<Settings, SettingsDbError> {
    let connection = open(path)?;
    load_from_conn(&connection)
}

fn load_from_conn(
    connection: &Connection,
) -> Result<Settings, SettingsDbError> {
    let defaults = Settings::default();
    let server_address = get_string(
        connection,
        "server_address",
    )?
    .unwrap_or(defaults.server_address);
    let is_local = get_bool(connection, "is_local")?
        .unwrap_or(defaults.is_local);
    let folder_address = get_string(
        connection,
        "folder_address",
    )?
    .unwrap_or(defaults.folder_address);
    let theme_color = get_string(connection, "theme_color")?
        .and_then(|value| ThemeColor::parse(&value).ok())
        .unwrap_or(defaults.theme_color);
    let show_visualizer =
        get_bool(connection, "show_visualizer")?
            .unwrap_or(defaults.show_visualizer);
    let show_cover = get_bool(connection, "show_cover")?
        .unwrap_or(defaults.show_cover);
    let output_device = get_string(
        connection,
        "output_device",
    )?
    .unwrap_or(defaults.output_device);
    let volume = get_f32(connection, "volume")?
        .unwrap_or(defaults.volume);
    let equalizer = get_equalizer(connection)?
        .unwrap_or(defaults.equalizer);
    let visualizer_ring =
        get_bool(connection, "visualizer_ring")?
            .unwrap_or(defaults.visualizer_ring);
    let cover_small = get_bool(connection, "cover_small")?
        .unwrap_or(defaults.cover_small);
    let show_cover_image =
        get_bool(connection, "show_cover_image")?
            .unwrap_or(defaults.show_cover_image);
    let cover_render_mode = get_string(
        connection,
        "cover_render_mode",
    )?
    .and_then(|value| value.parse::<RenderMode>().ok())
    .unwrap_or(defaults.cover_render_mode);
    let visualizer_render_mode = get_string(
        connection,
        "visualizer_render_mode",
    )?
    .and_then(|value| value.parse::<RenderMode>().ok())
    .unwrap_or(defaults.visualizer_render_mode);
    let panel_divider =
        get_bool(connection, "panel_divider")?
            .unwrap_or(defaults.panel_divider);
    let panel_transparent =
        get_bool(connection, "panel_transparent")?
            .unwrap_or(defaults.panel_transparent);
    let hotkeys_global =
        get_bool(connection, "hotkeys_global")?
            .unwrap_or(defaults.hotkeys_global);
    let shuffle = get_bool(connection, "shuffle")?
        .unwrap_or(defaults.shuffle);
    let repeat = get_bool(connection, "repeat")?
        .unwrap_or(defaults.repeat);
    let autoplay = get_bool(connection, "autoplay")?
        .unwrap_or(defaults.autoplay);
    let hotkeys = get_hotkeys(connection)?;
    let terminal_hotkeys = get_terminal_hotkeys(connection)?;

    Ok(Settings {
        server_address,
        is_local,
        folder_address,
        theme_color,
        show_visualizer,
        show_cover,
        output_device,
        volume,
        equalizer,
        visualizer_ring,
        cover_small,
        show_cover_image,
        cover_render_mode,
        visualizer_render_mode,
        panel_divider,
        panel_transparent,
        hotkeys_global,
        shuffle,
        repeat,
        autoplay,
        hotkeys,
        terminal_hotkeys,
    })
}

fn get_string(
    connection: &Connection,
    key: &str,
) -> Result<Option<String>, SettingsDbError> {
    let value = connection
        .query_row(
            "SELECT value FROM settings WHERE key = ?1",
            params![key],
            |row| row.get::<_, String>(0),
        )
        .optional()
        .map_err(from_sql)?;
    Ok(value)
}

fn get_bool(
    connection: &Connection,
    key: &str,
) -> Result<Option<bool>, SettingsDbError> {
    let value = get_string(connection, key)?;
    Ok(value.map(|text| text == "1" || text == "true"))
}

fn get_f32(
    connection: &Connection,
    key: &str,
) -> Result<Option<f32>, SettingsDbError> {
    let value = get_string(connection, key)?;
    Ok(value.and_then(|text| text.parse::<f32>().ok()))
}

fn get_equalizer(
    connection: &Connection,
) -> Result<Option<Vec<f32>>, SettingsDbError> {
    let value = get_string(connection, "equalizer")?;
    let Some(text) = value else {
        return Ok(None);
    };
    if text.is_empty() {
        return Ok(Some(Vec::new()));
    }
    let mut values = Vec::new();
    for part in text.split(',') {
        let item = part.trim();
        if item.is_empty() {
            continue;
        }
        values.push(item.parse::<f32>().unwrap_or(0.0));
    }
    Ok(Some(values))
}

fn get_hotkeys(
    connection: &Connection,
) -> Result<BTreeMap<HotkeyAction, HotkeyBinding>, SettingsDbError>
{
    let Some(text) = get_string(connection, "hotkeys")? else {
        return Ok(BTreeMap::new());
    };
    let mut map = BTreeMap::new();
    for line in text.lines() {
        let Some((name, value)) = line.split_once('=') else {
            continue;
        };
        let Some(action) = action_from_name(name.trim()) else {
            continue;
        };
        if let Ok(binding) = value.trim().parse::<HotkeyBinding>() {
            map.insert(action, binding);
        }
    }
    Ok(map)
}

fn get_terminal_hotkeys(
    connection: &Connection,
) -> Result<
    BTreeMap<HotkeyAction, TerminalHotkeyBinding>,
    SettingsDbError,
> {
    let Some(text) = get_string(connection, "terminal_hotkeys")?
    else {
        return Ok(default_terminal_hotkeys());
    };
    let mut map = BTreeMap::new();
    for line in text.lines() {
        let Some((name, value)) = line.split_once('=') else {
            continue;
        };
        let Some(action) = action_from_name(name.trim()) else {
            continue;
        };
        if let Some(binding) =
            parse_terminal_binding(value.trim())
        {
            map.insert(action, binding);
        }
    }
    Ok(map)
}
