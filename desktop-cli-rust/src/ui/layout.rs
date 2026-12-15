use crate::app::App;
use crate::constants::{
    COLUMN_GAP, COLUMN_SPLIT_DIVISOR, COVER_WIDTH_PER_ROW, INNER_X,
    LIST_TOP, MIN_COLUMN_WIDTH,
};
use crate::view::View;

use super::scroll;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Rect {
    pub x: u16,
    pub y: u16,
    pub width: u16,
    pub height: u16,
}

pub fn track_rows(app: &App, hint_rows: u16) -> u16 {
    scroll::list_rows(app.frame.height(), hint_rows)
}

pub(super) fn list_width(app: &App) -> u16 {
    let inner = inner_width(app);
    let column = column_width(app);
    if column == 0 {
        return inner;
    }
    column
}

pub(super) fn visualizer_rect(
    app: &App,
    hint_rows: u16,
) -> Option<Rect> {
    if !visualizer_visible(app) {
        return None;
    }
    let width = column_width(app);
    let rows = track_rows(app, hint_rows);
    if width == 0 || rows == 0 {
        return None;
    }
    Some(Rect {
        x: column_x(app, width),
        y: LIST_TOP,
        width,
        height: rows,
    })
}

pub(super) fn cover_rect(
    app: &App,
    hint_rows: u16,
) -> Option<Rect> {
    visible_cover_index(app)?;
    let width = column_width(app);
    if width < MIN_COLUMN_WIDTH {
        return None;
    }
    let rows = track_rows(app, hint_rows);
    let height = cover_height(width, rows);
    if height == 0 {
        return None;
    }
    let cover_width = height.saturating_mul(COVER_WIDTH_PER_ROW);
    Some(Rect {
        x: column_x(app, width).saturating_add(
            width.saturating_sub(cover_width) / COLUMN_SPLIT_DIVISOR,
        ),
        y: LIST_TOP.saturating_add(
            rows.saturating_sub(height) / COLUMN_SPLIT_DIVISOR,
        ),
        width: cover_width,
        height,
    })
}

pub(super) fn visible_cover_index(app: &App) -> Option<usize> {
    if app.view != View::Tracks || !app.settings.show_cover_image {
        return None;
    }
    let index = app.current_track_index()?;
    if app.cover.for_index != Some(index) || app.cover.image.is_none() {
        return None;
    }
    let track = app.playback.tracks.get(index)?;
    if !track.is_local {
        return None;
    }
    Some(index)
}

fn visualizer_visible(app: &App) -> bool {
    app.view == View::Tracks && app.settings.show_visualizer
}

fn column_active(app: &App) -> bool {
    visualizer_visible(app) || visible_cover_index(app).is_some()
}

fn column_width(app: &App) -> u16 {
    if !column_active(app) {
        return 0;
    }
    let inner = inner_width(app);
    let width = inner
        .saturating_sub(COLUMN_GAP)
        / COLUMN_SPLIT_DIVISOR;
    if width < MIN_COLUMN_WIDTH {
        0
    } else {
        width
    }
}

fn cover_height(width: u16, rows: u16) -> u16 {
    (width / COVER_WIDTH_PER_ROW).min(rows)
}

fn column_x(app: &App, width: u16) -> u16 {
    INNER_X
        .saturating_add(inner_width(app))
        .saturating_sub(width)
}

fn inner_width(app: &App) -> u16 {
    app.frame.width().saturating_sub(INNER_X * 2)
}
