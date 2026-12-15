use crate::app::App;
use crate::constants::{
    ACCENT, ASCII_BAR_CHAR, BAND_AMPLITUDE_EXPONENT,
    BAND_CURVE_EXPONENT, BAND_DROP_FRACTION, BG, CENTER_DIVISOR,
    FULL_BLOCK, HALF_BLOCK_PIXELS, LOWER_HALF_BLOCK,
    RING_BARS_PER_SIDE, RING_BAR_FILL, RING_CENTER_DIVISOR,
    RING_FREQ_WEIGHT_BASE, RING_FREQ_WEIGHT_EXPONENT,
    RING_FREQ_WEIGHT_FACTOR, RING_FULL_TURN, RING_HALF,
    RING_INNER_RADIUS, RING_MIN_BAR_COUNT, RING_MIN_LENGTH,
    RING_OUTER_RADIUS, RING_START_ANGLE, UPPER_HALF_BLOCK,
};
use crate::terminal::{Buffer, Cell};

use super::layout::{self, Rect};

pub(super) fn draw(app: &mut App, hint_rows: u16) {
    let Some(rect) = layout::visualizer_rect(app, hint_rows) else {
        return;
    };
    if rect.width == 0 || rect.height == 0 {
        return;
    }
    let source_len = source_len(app.bands.len());
    if source_len == 0 {
        return;
    }
    let unicode = app.terminal.unicode;
    let frame = &mut app.frame;
    let bands = &app.bands;
    if app.settings.visualizer_ring {
        if unicode {
            draw_ring_half_blocks(
                frame,
                rect,
                bands,
                source_len,
            );
        } else {
            draw_ring_ascii(frame, rect, bands, source_len);
        }
    } else if unicode {
        draw_half_blocks(frame, rect, bands, source_len);
    } else {
        draw_ascii(frame, rect, bands, source_len);
    }
}

fn source_len(total: usize) -> usize {
    let dropped = (total as f32 * BAND_DROP_FRACTION) as usize;
    total.saturating_sub(dropped)
}

fn draw_half_blocks(
    frame: &mut Buffer,
    rect: Rect,
    bands: &[f64],
    source_len: usize,
) {
    let width = usize::from(rect.width);
    let height = usize::from(rect.height);
    let half = usize::from(HALF_BLOCK_PIXELS);
    let max_height = height.saturating_mul(half);
    for column in 0..width {
        let loud = loudness(
            sample_band(column, width, bands, source_len),
        );
        let (bar_height, top) = bar_cells(loud, max_height);
        let bottom_limit = top.saturating_add(bar_height);
        for row in 0..height {
            let top_row = row.saturating_mul(half);
            let bottom_row = top_row.saturating_add(1);
            let top_on =
                top_row >= top && top_row < bottom_limit;
            let bottom_on =
                bottom_row >= top && bottom_row < bottom_limit;
            let ch = match (top_on, bottom_on) {
                (true, true) => FULL_BLOCK,
                (true, false) => UPPER_HALF_BLOCK,
                (false, true) => LOWER_HALF_BLOCK,
                (false, false) => continue,
            };
            put_cell(
                frame,
                rect,
                column,
                row,
                Cell::new(ch, ACCENT, BG),
            );
        }
    }
}

struct RingGeometry {
    center_x: f64,
    center_y: f64,
    inner_radius: f64,
    outer_radius: f64,
    bar_count: f64,
}

fn ring_geometry(rect: Rect) -> RingGeometry {
    let width = f64::from(rect.width);
    let height = f64::from(rect.height);
    let pixel_height = height
        * f64::from(HALF_BLOCK_PIXELS);
    let side = width.min(pixel_height);
    RingGeometry {
        center_x: width / RING_CENTER_DIVISOR,
        center_y: pixel_height / RING_CENTER_DIVISOR,
        inner_radius: side * RING_INNER_RADIUS,
        outer_radius: side * RING_OUTER_RADIUS,
        bar_count: (side * RING_BARS_PER_SIDE)
            .floor()
            .max(RING_MIN_BAR_COUNT),
    }
}

fn draw_ring_half_blocks(
    frame: &mut Buffer,
    rect: Rect,
    bands: &[f64],
    source_len: usize,
) {
    let width = usize::from(rect.width);
    let height = usize::from(rect.height);
    let half = usize::from(HALF_BLOCK_PIXELS);
    if width == 0 || height == 0 {
        return;
    }
    let geometry = ring_geometry(rect);
    for column in 0..width {
        let x = column as f64 + RING_HALF;
        for row in 0..height {
            let top_y =
                (row * half) as f64 + RING_HALF;
            let bottom_y =
                (row * half + 1) as f64 + RING_HALF;
            let top_on = ring_bar_on(
                x,
                top_y,
                &geometry,
                bands,
                source_len,
            );
            let bottom_on = ring_bar_on(
                x,
                bottom_y,
                &geometry,
                bands,
                source_len,
            );
            let ch = match (top_on, bottom_on) {
                (true, true) => FULL_BLOCK,
                (true, false) => UPPER_HALF_BLOCK,
                (false, true) => LOWER_HALF_BLOCK,
                (false, false) => continue,
            };
            put_cell(
                frame,
                rect,
                column,
                row,
                Cell::new(ch, ACCENT, BG),
            );
        }
    }
}

fn draw_ring_ascii(
    frame: &mut Buffer,
    rect: Rect,
    bands: &[f64],
    source_len: usize,
) {
    let width = usize::from(rect.width);
    let height = usize::from(rect.height);
    let half = usize::from(HALF_BLOCK_PIXELS);
    if width == 0 || height == 0 {
        return;
    }
    let geometry = ring_geometry(rect);
    for column in 0..width {
        let x = column as f64 + RING_HALF;
        for row in 0..height {
            let top_y =
                (row * half) as f64 + RING_HALF;
            let bottom_y =
                (row * half + 1) as f64 + RING_HALF;
            let top_on = ring_bar_on(
                x,
                top_y,
                &geometry,
                bands,
                source_len,
            );
            let bottom_on = ring_bar_on(
                x,
                bottom_y,
                &geometry,
                bands,
                source_len,
            );
            if !top_on && !bottom_on {
                continue;
            }
            put_cell(
                frame,
                rect,
                column,
                row,
                Cell::new(ASCII_BAR_CHAR, ACCENT, BG),
            );
        }
    }
}

fn ring_bar_on(
    x: f64,
    y: f64,
    geometry: &RingGeometry,
    bands: &[f64],
    source_len: usize,
) -> bool {
    let dx = x - geometry.center_x;
    let dy = y - geometry.center_y;
    let radius = (dx * dx + dy * dy).sqrt();
    if radius < geometry.inner_radius
        || radius > geometry.outer_radius
    {
        return false;
    }
    let maximum = geometry.outer_radius
        - geometry.inner_radius;
    if maximum <= 0.0 {
        return false;
    }
    let angle = dy.atan2(dx);
    let turn = (angle - RING_START_ANGLE)
        .rem_euclid(RING_FULL_TURN);
    let fraction = turn / RING_FULL_TURN;
    let position = fraction * geometry.bar_count;
    let bar_index = position.floor();
    if position - bar_index >= RING_BAR_FILL {
        return false;
    }
    let bar_fraction = (bar_index + RING_HALF)
        / geometry.bar_count;
    let amplitude = sample_ring_band(
        bands,
        source_len,
        bar_fraction,
    );
    let weight = RING_FREQ_WEIGHT_BASE
        + RING_FREQ_WEIGHT_FACTOR
            * bar_fraction.powf(RING_FREQ_WEIGHT_EXPONENT);
    let minimum = RING_MIN_LENGTH.min(maximum);
    let length = (loudness(amplitude) * weight * maximum)
        .clamp(minimum, maximum);
    radius <= geometry.inner_radius + length
}

fn sample_ring_band(
    bands: &[f64],
    source_len: usize,
    fraction: f64,
) -> f64 {
    let curved = fraction.powf(f64::from(BAND_CURVE_EXPONENT));
    let last = source_len.saturating_sub(1);
    let exact = curved * last as f64;
    let low = (exact.floor() as usize).min(last);
    let high = low.saturating_add(1).min(last);
    let blend = exact - low as f64;
    let start = bands[low];
    let end = bands[high];
    (start + (end - start) * blend).max(0.0)
}

fn draw_ascii(
    frame: &mut Buffer,
    rect: Rect,
    bands: &[f64],
    source_len: usize,
) {
    let width = usize::from(rect.width);
    let height = usize::from(rect.height);
    for column in 0..width {
        let loud = loudness(
            sample_band(column, width, bands, source_len),
        );
        let (bar_height, top) = bar_cells(loud, height);
        let bottom_limit = top.saturating_add(bar_height);
        for row in top..bottom_limit {
            put_cell(
                frame,
                rect,
                column,
                row,
                Cell::new(ASCII_BAR_CHAR, ACCENT, BG),
            );
        }
    }
}

fn put_cell(
    frame: &mut Buffer,
    rect: Rect,
    column: usize,
    row: usize,
    cell: Cell,
) {
    let x = u16::try_from(column).unwrap_or(u16::MAX);
    let y = u16::try_from(row).unwrap_or(u16::MAX);
    frame.put(
        rect.x.saturating_add(x),
        rect.y.saturating_add(y),
        cell,
    );
}

fn sample_band(
    column: usize,
    width: usize,
    bands: &[f64],
    source_len: usize,
) -> f64 {
    let position = column_t(column, width);
    let curved = position.powf(BAND_CURVE_EXPONENT);
    let last = source_len.saturating_sub(1);
    let exact = curved * last as f32;
    let low = (exact.floor() as usize).min(last);
    let high = low.saturating_add(1).min(last);
    let fraction = exact - low as f32;
    let start = bands[low];
    let end = bands[high];
    (start + (end - start) * f64::from(fraction)).max(0.0)
}

fn column_t(column: usize, width: usize) -> f32 {
    if width <= 1 {
        return 0.0;
    }
    let (distance, maximum) = if width % 2 == 0 {
        let half = width / 2;
        let distance = if column < half {
            half.saturating_sub(1).saturating_sub(column)
        } else {
            column.saturating_sub(half)
        };
        (distance, half.saturating_sub(1))
    } else {
        let center = width / 2;
        (column.abs_diff(center), center)
    };
    if maximum == 0 {
        return 0.0;
    }
    distance as f32 / maximum as f32
}

fn loudness(amplitude: f64) -> f64 {
    amplitude
        .max(0.0)
        .powf(f64::from(BAND_AMPLITUDE_EXPONENT))
}

fn bar_cells(loud: f64, max_height: usize) -> (usize, usize) {
    let raw = (loud * max_height as f64).round();
    let maximum = max_height as f64;
    let height = if raw < 1.0 {
        1
    } else if raw > maximum {
        max_height
    } else {
        raw as usize
    };
    let top = max_height.saturating_sub(height) / CENTER_DIVISOR;
    (height, top)
}
