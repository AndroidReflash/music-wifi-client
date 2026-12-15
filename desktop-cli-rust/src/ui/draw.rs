use desktop_core::network::NetworkStatus;
use player_core::PlayerState;

use crate::app::App;
use crate::constants::{
    BG, FG, INNER_X, MIN_FRAME, MUTED, PERCENT, SEPARATOR_ROW,
    STATUS_ROW, TEXT_X, TOP_ROW,
};
use crate::terminal::Cell;
use crate::ui::{
    cover, dialogs, format, hints, list, panels, visualizer,
};

pub fn render(app: &mut App) {
    app.frame.clear();
    let width = app.frame.width();
    let height = app.frame.height();
    let (min_width, min_height) = hints::min_size(app, width);
    if width < min_width || height < min_height {
        hints::draw_too_small(app, min_width, min_height);
        return;
    }
    let hint_rows = hints::hint_rows_for(app, width);
    draw_frame(app);
    draw_status(app);
    draw_separator(app);
    list::draw(app, hint_rows);
    cover::draw(app, hint_rows);
    visualizer::draw(app, hint_rows);
    panels::draw(app, hint_rows);
    dialogs::draw(app, hint_rows);
    hints::draw(app, hint_rows);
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

    if app.playback.search_active {
        let line = format!("/{}_", app.playback.search_query);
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
        .playback.snapshot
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

fn title(app: &App) -> String {
    let snapshot_index = app
        .playback
        .snapshot
        .as_ref()
        .and_then(|snapshot| snapshot.track_index)
        .and_then(|index| usize::try_from(index).ok());
    let index = snapshot_index.or(app.playback.selected);

    if let Some(index) = index {
        if let Some(track) = app.playback.tracks.get(index) {
            return track.track_name.clone();
        }
    }

    if app.playback.player.is_none() {
        "player not ready".to_owned()
    } else if !app.settings.is_local {
        network_title(app)
    } else if app.playback.tracks.is_empty() {
        "no tracks".to_owned()
    } else {
        "no track".to_owned()
    }
}

fn network_title(app: &App) -> String {
    match &app.network.status {
        NetworkStatus::Connecting => {
            "connecting to server...".to_owned()
        }
        NetworkStatus::Connected
            if app.playback.tracks.is_empty() =>
        {
            "playlist is empty".to_owned()
        }
        NetworkStatus::Connected => String::new(),
        NetworkStatus::Disconnected => app
            .network
            .error
            .clone()
            .unwrap_or_else(|| "server not connected".to_owned()),
    }
}

fn state_label(app: &App) -> &'static str {
    match app.playback.snapshot.as_ref().map(|snapshot| snapshot.state) {
        Some(PlayerState::Playing) => "playing",
        Some(PlayerState::Paused) => "paused",
        _ => "stopped",
    }
}
