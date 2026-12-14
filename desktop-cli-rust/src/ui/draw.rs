use desktop_core::settings::{format_binding, HotkeyAction};
use player_core::PlayerState;

use crate::app::App;
use crate::constants::{
    BG, BOTTOM_BORDER, ERROR, FG, HINT_ROWS, INNER_X, MIN_FRAME, MUTED,
    PERCENT, SEPARATOR_ROW, STATUS_ROW, TEXT_X, TOP_ROW,
};
use crate::dialog::Dialog;
use crate::terminal::Cell;
use crate::ui::{cover, dialogs, format, list, panels, visualizer};
use crate::view::View;

pub fn render(app: &mut App) {
    app.frame.clear();
    draw_frame(app);
    draw_status(app);
    draw_separator(app);
    list::draw(app);
    cover::draw(app);
    visualizer::draw(app);
    panels::draw(app);
    dialogs::draw(app);
    draw_hints(app);
}

fn draw_frame(app: &mut App) {
    let width = app.frame.width();
    let height = app.frame.height();
    if width < MIN_FRAME || height < MIN_FRAME {
        return;
    }

    let right = width.saturating_sub(INNER_X);
    let bottom = height.saturating_sub(INNER_X);

    for x in INNER_X..right {
        let cell = Cell::new('-', MUTED, BG);
        app.frame.put(x, TOP_ROW, cell);
        app.frame.put(x, bottom, cell);
    }

    for y in INNER_X..bottom {
        let cell = Cell::new('|', MUTED, BG);
        app.frame.put(0, y, cell);
        app.frame.put(right, y, cell);
    }

    let corners = [
        (0, TOP_ROW),
        (right, TOP_ROW),
        (0, bottom),
        (right, bottom),
    ];
    for (x, y) in corners {
        app.frame.put(x, y, Cell::new('+', MUTED, BG));
    }
}

fn draw_status(app: &mut App) {
    let width = app.frame.width();
    if width < TEXT_X * 2 {
        return;
    }

    if app.search_active {
        let line = format!("/{}_", app.search_query);
        app.frame.write_text(
            TEXT_X,
            STATUS_ROW,
            &line,
            FG,
            BG,
            width.saturating_sub(TEXT_X * 2),
        );
        return;
    }

    let state = state_label(app);
    let title = title(app);
    let position = app.position_ms();
    let duration = app
        .snapshot
        .as_ref()
        .and_then(|snapshot| snapshot.duration_ms);
    let volume = (app.settings.volume * PERCENT).round() as i32;
    let mut flags = String::new();
    if app.settings.shuffle {
        flags.push_str(" shuffle");
    }
    if app.settings.repeat {
        flags.push_str(" repeat");
    }
    let line = format!(
        "{state:<7} {}/{}  vol {volume:>3}%{flags}  {title}",
        format::time(position),
        format::duration(duration),
    );

    app.frame.write_text(
        TEXT_X,
        STATUS_ROW,
        &line,
        FG,
        BG,
        width.saturating_sub(TEXT_X * 2),
    );
}

fn draw_separator(app: &mut App) {
    let width = app.frame.width();
    let right = width.saturating_sub(INNER_X);
    for x in INNER_X..right {
        app.frame.put(x, SEPARATOR_ROW, Cell::new('-', MUTED, BG));
    }
}

fn binding_label(app: &App, action: HotkeyAction) -> String {
    app.settings
        .terminal_hotkeys
        .get(&action)
        .map(format_binding)
        .unwrap_or_else(|| "none".to_owned())
}

fn track_hints(app: &App) -> (String, String) {
    let first = format!(
        "[Up/Down] - \"select\"  [Enter] - \"play\"  [{}] - \
         \"pause\"  [{}] - \"next\"  [{}] - \"prev\"  [/] - \
         \"search\"  [Del] - \"delete\"  [F2] - \"settings\"",
        binding_label(app, HotkeyAction::PlayPause),
        binding_label(app, HotkeyAction::Next),
        binding_label(app, HotkeyAction::Previous),
    );
    let second = format!(
        "[{}] - \"rewind\"  [{}] - \"forward\"  [{}] - \
         \"volume down\"  [{}] - \"volume up\"  [{}] - \
         \"shuffle\"  [{}] - \"repeat\"  [E] - \"eq\"  [D] - \
         \"devices\"  [Q] - \"quit\"",
        binding_label(app, HotkeyAction::Rewind),
        binding_label(app, HotkeyAction::Forward),
        binding_label(app, HotkeyAction::VolumeDown),
        binding_label(app, HotkeyAction::VolumeUp),
        binding_label(app, HotkeyAction::Shuffle),
        binding_label(app, HotkeyAction::Repeat),
    );
    (first, second)
}

fn state_hints(app: &App) -> (String, String) {
    if app.search_active {
        return (
            "[/] - \"filter\"  [Enter] - \"apply\"  [Esc] - \
             \"cancel\""
                .to_owned(),
            "[Backspace] - \"delete char\"".to_owned(),
        );
    }
    match app.dialog {
        Some(Dialog::DeleteConfirm(_)) => (
            "[Y] - \"confirm\"  [N] - \"cancel\"".to_owned(),
            "[Esc] - \"cancel\"".to_owned(),
        ),
        Some(Dialog::Settings) => (
            "[Up/Down] - \"select\"  [Enter] - \"change\"  \
             [Del] - \"clear binding\""
                .to_owned(),
            "[Esc] - \"close\"".to_owned(),
        ),
        Some(Dialog::GlobalHotkeys) => (
            "[Up/Down] - \"select\"  [Enter] - \"capture\"  \
             [Del] - \"clear binding\""
                .to_owned(),
            "[Esc] - \"back\"".to_owned(),
        ),
        Some(Dialog::HotkeyCapture(_))
        | Some(Dialog::GlobalHotkeyCapture(_)) => (
            "[key] - \"capture\"  [Esc] - \"cancel\"".to_owned(),
            String::new(),
        ),
        Some(Dialog::FolderPicker) => (
            "[Up/Down] - \"select\"  [Enter] - \"open\"  \
             [A] - \"apply\""
                .to_owned(),
            "[Esc] - \"back\"  [R] - \"refresh\"".to_owned(),
        ),
        None => match app.view {
            View::Tracks => track_hints(app),
            View::Equalizer => (
                "[Up/Down] - \"band\"  [Left/Right] - \"gain\"  \
                 [0] - \"reset\"  [Esc] - \"close\""
                    .to_owned(),
                "[Q] - \"quit\"".to_owned(),
            ),
            View::Devices => (
                "[Up/Down] - \"select\"  [Enter] - \"apply\"  \
                 [R] - \"refresh\"  [Esc] - \"close\""
                    .to_owned(),
                "[Q] - \"quit\"".to_owned(),
            ),
        },
    }
}

fn draw_hints(app: &mut App) {
    let height = app.frame.height();
    let width = app.frame.width();
    if height <= HINT_ROWS + BOTTOM_BORDER || width < TEXT_X * 2 {
        return;
    }

    let (first, second) = state_hints(app);
    let first_row = height.saturating_sub(HINT_ROWS + BOTTOM_BORDER);
    let second_row = first_row.saturating_add(INNER_X);
    let available = width.saturating_sub(TEXT_X * 2);

    match app.error.as_deref() {
        Some(error) => app.frame.write_text(
            TEXT_X,
            first_row,
            error,
            ERROR,
            BG,
            available,
        ),
        None => app.frame.write_text(
            TEXT_X,
            first_row,
            &first,
            MUTED,
            BG,
            available,
        ),
    }

    app.frame
        .write_text(TEXT_X, second_row, &second, MUTED, BG, available);
}

fn title(app: &App) -> String {
    let snapshot_index = app
        .snapshot
        .as_ref()
        .and_then(|snapshot| snapshot.track_index)
        .and_then(|index| usize::try_from(index).ok());
    let index = snapshot_index.or(app.selected);

    if let Some(index) = index {
        if let Some(track) = app.tracks.get(index) {
            return track.track_name.clone();
        }
    }

    if app.player.is_none() {
        "player not ready".to_owned()
    } else if app.tracks.is_empty() {
        "no tracks".to_owned()
    } else {
        "no track".to_owned()
    }
}

fn state_label(app: &App) -> &'static str {
    match app.snapshot.as_ref().map(|snapshot| snapshot.state) {
        Some(PlayerState::Playing) => "playing",
        Some(PlayerState::Paused) => "paused",
        _ => "stopped",
    }
}
