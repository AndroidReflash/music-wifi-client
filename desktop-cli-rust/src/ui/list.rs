use crate::app::App;
use crate::constants::{
    ACCENT, BG, FG, INDEX_WIDTH, INNER_X, LIST_TOP, MUTED,
    SELECTED_BG, SELECTED_FG, TEXT_X,
};
use crate::terminal::Cell;

use super::{layout, scroll};

pub fn draw(app: &mut App, hint_rows: u16) {
    let rows = layout::track_rows(app, hint_rows);
    let list_width = layout::list_width(app);
    if rows == 0 || list_width < INNER_X * 2 {
        return;
    }

    let available = list_width.saturating_sub(INNER_X * 2);
    if app.playback.tracks.is_empty() {
        let message = app.error.as_deref().unwrap_or("no tracks");
        app.frame
            .write_text(TEXT_X, LIST_TOP, message, MUTED, BG, available);
        return;
    }

    if app.playback.filtered.is_empty() {
        let message = if app.playback.search_query.trim().is_empty() {
            "no tracks"
        } else {
            "no matches"
        };
        app.frame
            .write_text(TEXT_X, LIST_TOP, message, MUTED, BG, available);
        return;
    }

    let selected_position = app
        .playback
        .selected
        .and_then(|index| {
            app.playback.filtered.iter().position(|item| *item == index)
        })
        .unwrap_or(0);
    if app.playback.selected != app.playback.filtered.get(selected_position).copied() {
        app.playback.selected = app.playback.filtered.get(selected_position).copied();
    }

    let first = scroll::visible_start(
        app.playback.first_visible,
        selected_position,
        rows,
    );
    app.playback.first_visible = first;
    let playing = app
        .playback
        .snapshot
        .as_ref()
        .and_then(|snapshot| snapshot.track_index);

    for row in 0..rows {
        let row_index = first.saturating_add(usize::from(row));
        let Some(&track_index) = app.playback.filtered.get(row_index) else {
            break;
        };
        let Some(track) = app.playback.tracks.get(track_index) else {
            continue;
        };

        let y = LIST_TOP.saturating_add(row);
        let is_selected = app.playback.selected == Some(track_index);
        let is_playing =
            playing == u32::try_from(track_index).ok();
        let bg = if is_selected { SELECTED_BG } else { BG };
        let fg = if is_selected {
            SELECTED_FG
        } else if is_playing {
            ACCENT
        } else {
            FG
        };

        app.frame.fill(
            INNER_X,
            y,
            list_width,
            1,
            Cell::new(' ', fg, bg),
        );

        let marker = if is_playing { ">" } else { " " };
        let name = &track.track_name;
        let line = format!(
            "{marker} {:>width$} {name}",
            track_index + 1,
            width = INDEX_WIDTH,
        );
        app.frame
            .write_text(TEXT_X, y, &line, fg, bg, available);
    }
}
