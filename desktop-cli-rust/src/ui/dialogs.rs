use desktop_core::global_hotkeys::GlobalHotkeysState;
use desktop_core::settings::{
    format_binding, HotkeyAction,
};

use crate::app::App;
use crate::constants::{
    BG, CAPTURE_PANEL_HEIGHT, DELETE_PANEL_HEIGHT, FG,
    FOLDER_PANEL_HEIGHT, INNER_X, MIN_FRAME, MUTED, PANEL_BG,
    SELECTED_BG, SELECTED_FG, SERVER_PANEL_HEIGHT,
    SETTINGS_FIXED_ROWS, SETTINGS_PANEL_HEIGHT,
    SETTINGS_ROW_AUTOPLAY, SETTINGS_ROW_COVER,
    SETTINGS_ROW_COVER_RENDER, SETTINGS_ROW_FOLDER,
    SETTINGS_ROW_GLOBAL_BINDINGS, SETTINGS_ROW_GLOBAL_HOTKEYS,
    SETTINGS_ROW_SERVER, SETTINGS_ROW_SOURCE,
    SETTINGS_ROW_VISUALIZER, SETTINGS_ROW_VISUALIZER_RENDER,
    SETTINGS_ROW_VISUALIZER_RING, TEXT_X,
};
use crate::dialog::Dialog;
use crate::terminal::Cell;
use crate::ui::{panels, scroll};

pub(super) fn draw(app: &mut App, hint_rows: u16) {
    match app.dialog {
        None => {}
        Some(Dialog::DeleteConfirm(index)) => {
            draw_delete(app, index, hint_rows);
        }
        Some(Dialog::Settings) => draw_settings(app, hint_rows),
        Some(Dialog::GlobalHotkeys) => {
            draw_global_hotkeys(app, hint_rows);
        }
        Some(Dialog::HotkeyCapture(action)) => {
            draw_capture(app, action, false, hint_rows);
        }
        Some(Dialog::GlobalHotkeyCapture(action)) => {
            draw_capture(app, action, true, hint_rows);
        }
        Some(Dialog::ServerAddress) => {
            draw_server_address(app, hint_rows);
        }
        Some(Dialog::FolderPicker) => draw_folder(app, hint_rows),
    }
}

fn draw_delete(
    app: &mut App,
    index: usize,
    hint_rows: u16,
) {
    let (x, y, width, height) = panels::bounds(
        app.frame.width(),
        app.frame.height(),
        DELETE_PANEL_HEIGHT,
        hint_rows,
    );
    if width < MIN_FRAME || height < MIN_FRAME {
        return;
    }
    panels::draw_box(&mut app.frame, x, y, width, height, "Delete track");

    let name = app
        .playback.tracks
        .get(index)
        .map(|track| track.track_name.clone())
        .unwrap_or_else(|| "track".to_owned());
    let line = format!("Delete \"{name}\"?");
    let options = "[Y] - \"yes\"  [N] - \"no\"";
    let available = width.saturating_sub(TEXT_X * 2);
    app.frame.write_text(
        x.saturating_add(TEXT_X),
        y.saturating_add(TEXT_X),
        &line,
        FG,
        PANEL_BG,
        available,
    );
    app.frame.write_text(
        x.saturating_add(TEXT_X),
        y.saturating_add(TEXT_X).saturating_add(INNER_X),
        options,
        MUTED,
        PANEL_BG,
        available,
    );
}

fn draw_capture(
    app: &mut App,
    action: HotkeyAction,
    global: bool,
    hint_rows: u16,
) {
    let (x, y, width, height) = panels::bounds(
        app.frame.width(),
        app.frame.height(),
        CAPTURE_PANEL_HEIGHT,
        hint_rows,
    );
    if width < MIN_FRAME || height < MIN_FRAME {
        return;
    }
    let title = if global {
        "Capture global X11 hotkey"
    } else {
        "Capture hotkey"
    };
    panels::draw_box(&mut app.frame, x, y, width, height, title);

    let current = if global {
        app.settings
            .hotkeys
            .get(&action)
            .map(|binding| binding.to_string())
    } else {
        app.settings
            .terminal_hotkeys
            .get(&action)
            .map(format_binding)
    }
    .unwrap_or_else(|| "<none>".to_owned());
    let line = format!("Action: {}", action_label(action));
    let current_line = format!("Current: {current}");
    let prompt = if global {
        "Press a key combination (X11 only)"
    } else {
        "Press a single key"
    };
    let available = width.saturating_sub(TEXT_X * 2);
    let row = y.saturating_add(TEXT_X);
    app.frame.write_text(
        x.saturating_add(TEXT_X),
        row,
        &line,
        FG,
        PANEL_BG,
        available,
    );
    app.frame.write_text(
        x.saturating_add(TEXT_X),
        row.saturating_add(INNER_X),
        &current_line,
        MUTED,
        PANEL_BG,
        available,
    );
    app.frame.write_text(
        x.saturating_add(TEXT_X),
        row.saturating_add(INNER_X * 2),
        prompt,
        FG,
        PANEL_BG,
        available,
    );
}

fn setting_line(app: &App, index: usize) -> String {
    if index == SETTINGS_ROW_FOLDER {
        let folder = if app.settings.folder_address.trim().is_empty() {
            "<not set>".to_owned()
        } else {
            app.settings.folder_address.trim().to_owned()
        };
        return format!("Folder: {folder}");
    }
    if index == SETTINGS_ROW_SOURCE {
        let source = if app.settings.is_local {
            "local"
        } else {
            "network"
        };
        return format!("Source: {source}");
    }
    if index == SETTINGS_ROW_SERVER {
        let server = if app.settings.server_address.trim().is_empty() {
            "<not set>".to_owned()
        } else {
            app.settings.server_address.trim().to_owned()
        };
        return format!("Server: {server}");
    }
    if index == SETTINGS_ROW_AUTOPLAY {
        return format!(
            "Autoplay: {}",
            on_off(app.settings.autoplay),
        );
    }
    if index == SETTINGS_ROW_GLOBAL_HOTKEYS {
        return global_hotkeys_setting_line(app);
    }
    if index == SETTINGS_ROW_GLOBAL_BINDINGS {
        return "Global bindings (X11) ->".to_owned();
    }
    if index == SETTINGS_ROW_VISUALIZER {
        return format!(
            "Visualizer: {}",
            on_off(app.settings.show_visualizer),
        );
    }
    if index == SETTINGS_ROW_VISUALIZER_RING {
        return format!(
            "Visualizer ring: {}",
            on_off(app.settings.visualizer_ring),
        );
    }
    if index == SETTINGS_ROW_VISUALIZER_RENDER {
        return format!(
            "Visualizer render: {}",
            app.settings.visualizer_render_mode.label(),
        );
    }
    if index == SETTINGS_ROW_COVER {
        return format!(
            "Cover: {}",
            on_off(app.settings.show_cover_image),
        );
    }
    if index == SETTINGS_ROW_COVER_RENDER {
        return format!(
            "Cover render: {}",
            app.settings.cover_render_mode.label(),
        );
    }
    let action_index = index - SETTINGS_FIXED_ROWS;
    let Some(action) = HotkeyAction::ALL.get(action_index).copied()
    else {
        return String::new();
    };
    let binding = app
        .settings
        .terminal_hotkeys
        .get(&action)
        .map(format_binding)
        .unwrap_or_else(|| "<none>".to_owned());
    format!("{}: {binding}", action_label(action))
}

fn on_off(value: bool) -> &'static str {
    if value {
        "on"
    } else {
        "off"
    }
}

fn global_hotkeys_setting_line(app: &App) -> String {
    if !app.settings.hotkeys_global {
        return "Global hotkeys: off".to_owned();
    }
    let status = match &app.global_hotkeys_ui.state {
        GlobalHotkeysState::Off => "starting".to_owned(),
        GlobalHotkeysState::Unavailable(_) => {
            "unavailable".to_owned()
        }
        GlobalHotkeysState::Active { rejected }
            if rejected.is_empty() =>
        {
            "X11 active".to_owned()
        }
        GlobalHotkeysState::Active { rejected } => {
            format!("X11 active, rejected: {}", rejected.len())
        }
    };
    format!("Global hotkeys: on ({status})")
}

fn draw_global_hotkeys(app: &mut App, hint_rows: u16) {
    let (x, y, width, height) = panels::bounds(
        app.frame.width(),
        app.frame.height(),
        SETTINGS_PANEL_HEIGHT,
        hint_rows,
    );
    if width < MIN_FRAME || height < MIN_FRAME {
        return;
    }
    panels::draw_box(
        &mut app.frame,
        x,
        y,
        width,
        height,
        "Global hotkeys (X11)",
    );

    let rows = height.saturating_sub(4);
    if rows == 0 {
        return;
    }
    let total = HotkeyAction::ALL.len();
    let selected = app
        .global_hotkeys_ui.selected
        .min(total.saturating_sub(1));
    app.global_hotkeys_ui.selected = selected;
    let first = scroll::visible_start(
        app.global_hotkeys_ui.first,
        selected,
        rows,
    );
    app.global_hotkeys_ui.first = first;
    let available = width.saturating_sub(TEXT_X * 2);

    for row in 0..rows {
        let index = first.saturating_add(usize::from(row));
        if index >= total {
            break;
        }
        let action = HotkeyAction::ALL[index];
        let binding = app
            .settings
            .hotkeys
            .get(&action)
            .map(|binding| binding.to_string())
            .unwrap_or_else(|| "<none>".to_owned());
        let line = format!("{}: {binding}", action_label(action));
        let is_selected = index == selected;
        let bg = if is_selected { SELECTED_BG } else { BG };
        let fg = if is_selected { SELECTED_FG } else { FG };
        let line_y = y.saturating_add(TEXT_X).saturating_add(row);
        app.frame.fill(
            x.saturating_add(INNER_X),
            line_y,
            width.saturating_sub(INNER_X * 2),
            1,
            Cell::new(' ', fg, bg),
        );
        app.frame.write_text(
            x.saturating_add(TEXT_X),
            line_y,
            &line,
            fg,
            bg,
            available,
        );
    }
}

fn draw_settings(app: &mut App, hint_rows: u16) {
    let (x, y, width, height) = panels::bounds(
        app.frame.width(),
        app.frame.height(),
        SETTINGS_PANEL_HEIGHT,
        hint_rows,
    );
    if width < MIN_FRAME || height < MIN_FRAME {
        return;
    }
    panels::draw_box(&mut app.frame, x, y, width, height, "Settings");

    let rows = height.saturating_sub(4);
    if rows == 0 {
        return;
    }
    let total = SETTINGS_FIXED_ROWS + HotkeyAction::ALL.len();
    let selected = app.settings_ui.selected.min(total.saturating_sub(1));
    app.settings_ui.selected = selected;
    let first = scroll::visible_start(app.settings_ui.first, selected, rows);
    app.settings_ui.first = first;
    let available = width.saturating_sub(TEXT_X * 2);

    for row in 0..rows {
        let index = first.saturating_add(usize::from(row));
        if index >= total {
            break;
        }
        let line = setting_line(app, index);
        let is_selected = index == selected;
        let bg = if is_selected { SELECTED_BG } else { BG };
        let fg = if is_selected { SELECTED_FG } else { FG };
        let line_y = y.saturating_add(TEXT_X).saturating_add(row);
        app.frame.fill(
            x.saturating_add(INNER_X),
            line_y,
            width.saturating_sub(INNER_X * 2),
            1,
            Cell::new(' ', fg, bg),
        );
        app.frame.write_text(
            x.saturating_add(TEXT_X),
            line_y,
            &line,
            fg,
            bg,
            available,
        );
    }
}

fn draw_server_address(app: &mut App, hint_rows: u16) {
    let (x, y, width, height) = panels::bounds(
        app.frame.width(),
        app.frame.height(),
        SERVER_PANEL_HEIGHT,
        hint_rows,
    );
    if width < MIN_FRAME || height < MIN_FRAME {
        return;
    }
    panels::draw_box(
        &mut app.frame,
        x,
        y,
        width,
        height,
        "Server address",
    );

    let available = width.saturating_sub(TEXT_X * 2);
    let current = if app.settings.server_address.trim().is_empty() {
        "<not set>".to_owned()
    } else {
        app.settings.server_address.trim().to_owned()
    };
    let current_line = format!("Current: {current}");
    let input_line =
        format!("> {}_", app.settings_ui.server_input);
    let row = y.saturating_add(TEXT_X);
    app.frame.write_text(
        x.saturating_add(TEXT_X),
        row,
        &current_line,
        MUTED,
        PANEL_BG,
        available,
    );
    app.frame.write_text(
        x.saturating_add(TEXT_X),
        row.saturating_add(INNER_X),
        &input_line,
        FG,
        PANEL_BG,
        available,
    );
}

fn draw_folder(app: &mut App, hint_rows: u16) {
    let (x, y, width, height) = panels::bounds(
        app.frame.width(),
        app.frame.height(),
        FOLDER_PANEL_HEIGHT,
        hint_rows,
    );
    if width < MIN_FRAME || height < MIN_FRAME {
        return;
    }
    panels::draw_box(&mut app.frame, x, y, width, height, "Select folder");

    let available = width.saturating_sub(TEXT_X * 2);
    let path_line = format!("Path: {}", app.settings_ui.folder_path.display());
    app.frame.write_text(
        x.saturating_add(TEXT_X),
        y.saturating_add(TEXT_X),
        &path_line,
        FG,
        PANEL_BG,
        available,
    );

    let parent_exists = app.settings_ui.folder_path.parent().is_some();
    let total = app.settings_ui.folder_entries.len() + usize::from(parent_exists);
    let rows = height.saturating_sub(
        TEXT_X.saturating_add(INNER_X).saturating_add(INNER_X),
    );
    if rows == 0 {
        return;
    }
    let list_top = y
        .saturating_add(TEXT_X)
        .saturating_add(INNER_X);

    if app.settings_ui.folder_loading && app.settings_ui.folder_entries.is_empty() {
        app.frame.write_text(
            x.saturating_add(TEXT_X),
            list_top,
            "loading...",
            MUTED,
            PANEL_BG,
            available,
        );
        return;
    }
    if total == 0 {
        app.frame.write_text(
            x.saturating_add(TEXT_X),
            list_top,
            "(empty)",
            MUTED,
            PANEL_BG,
            available,
        );
        return;
    }

    let selected = app.settings_ui.folder_selected.min(total - 1);
    app.settings_ui.folder_selected = selected;
    let first = scroll::visible_start(app.settings_ui.folder_first, selected, rows);
    app.settings_ui.folder_first = first;

    for row in 0..rows {
        let index = first.saturating_add(usize::from(row));
        if index >= total {
            break;
        }
        let is_parent = parent_exists && index == 0;
        let label = if is_parent {
            "..".to_owned()
        } else {
            let offset = usize::from(parent_exists);
            let entry_index = index.saturating_sub(offset);
            app.settings_ui.folder_entries
                .get(entry_index)
                .and_then(|path| path.file_name())
                .and_then(|name| name.to_str())
                .unwrap_or("?")
                .to_owned()
        };
        let is_selected = index == selected;
        let bg = if is_selected { SELECTED_BG } else { BG };
        let fg = if is_selected { SELECTED_FG } else { FG };
        let line_y = list_top.saturating_add(row);
        app.frame.fill(
            x.saturating_add(INNER_X),
            line_y,
            width.saturating_sub(INNER_X * 2),
            1,
            Cell::new(' ', fg, bg),
        );
        app.frame.write_text(
            x.saturating_add(TEXT_X),
            line_y,
            &label,
            fg,
            bg,
            available,
        );
    }
}

fn action_label(action: HotkeyAction) -> &'static str {
    match action {
        HotkeyAction::Shuffle => "Shuffle",
        HotkeyAction::Previous => "Previous",
        HotkeyAction::PlayPause => "Play/pause",
        HotkeyAction::Next => "Next",
        HotkeyAction::Repeat => "Repeat",
        HotkeyAction::Rewind => "Rewind",
        HotkeyAction::Forward => "Forward",
        HotkeyAction::VolumeDown => "Volume down",
        HotkeyAction::VolumeUp => "Volume up",
    }
}
