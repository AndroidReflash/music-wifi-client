use desktop_core::settings::RenderMode;

use crate::app::App;
use crate::constants::{
    ACCENT, ASCII_BAR_CHAR, BAND_AMPLITUDE_EXPONENT,
    BAND_CURVE_EXPONENT, BAND_DROP_FRACTION, BG, BRAILLE_BASE,
    BRAILLE_COLUMNS, BRAILLE_DOTS_PER_COLUMN, CENTER_DIVISOR,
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
    let mode = app.settings.visualizer_render_mode;
    if !mode_supported(mode, app.terminal.unicode) {
        return;
    }
    let Some(rect) = layout::visualizer_rect(app, hint_rows) else {
        return;
    };
    if rect.width == 0 || rect.height == 0 {
        return;
    }
    let source_len = source_len(app.playback.bands.len());
    if source_len == 0 {
        return;
    }
    let frame = &mut app.frame;
    let bands = &app.playback.bands;
    if app.settings.visualizer_ring {
        match mode {
            RenderMode::Ascii => {
                draw_ring_ascii(frame, rect, bands, source_len);
            }
            RenderMode::Unicode => {
                draw_ring_half_blocks(frame, rect, bands, source_len);
            }
            RenderMode::Braille => {
                draw_ring_braille(frame, rect, bands, source_len);
            }
        }
    } else {
        match mode {
            RenderMode::Ascii => {
                draw_ascii(frame, rect, bands, source_len);
            }
            RenderMode::Unicode => {
                draw_half_blocks(frame, rect, bands, source_len);
            }
            RenderMode::Braille => {
                draw_braille(frame, rect, bands, source_len);
            }
        }
    }
}

fn mode_supported(mode: RenderMode, unicode: bool) -> bool {
    match mode {
        RenderMode::Ascii => true,
        RenderMode::Unicode | RenderMode::Braille => unicode,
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
    let dot_width = width * BRAILLE_COLUMNS as f64;
    let dot_height = height
        * f64::from(BRAILLE_DOTS_PER_COLUMN);
    let side = dot_width.min(dot_height);
    RingGeometry {
        center_x: dot_width / RING_CENTER_DIVISOR,
        center_y: dot_height / RING_CENTER_DIVISOR,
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
    if width == 0 || height == 0 {
        return;
    }
    let geometry = ring_geometry(rect);
    for column in 0..width {
        let x = (column * BRAILLE_COLUMNS) as f64
            + BRAILLE_COLUMNS as f64 / 2.0;
        for row in 0..height {
            let row_base = row
                * usize::from(BRAILLE_DOTS_PER_COLUMN);
            let top_y = row_base as f64
                + f64::from(HALF_BLOCK_PIXELS) / 2.0;
            let bottom_y = (row_base
                + usize::from(HALF_BLOCK_PIXELS))
                as f64
                + f64::from(HALF_BLOCK_PIXELS) / 2.0;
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
    if width == 0 || height == 0 {
        return;
    }
    let geometry = ring_geometry(rect);
    for column in 0..width {
        let x = (column * BRAILLE_COLUMNS) as f64
            + BRAILLE_COLUMNS as f64 / 2.0;
        for row in 0..height {
            let row_base = row
                * usize::from(BRAILLE_DOTS_PER_COLUMN);
            let top_y = row_base as f64
                + f64::from(HALF_BLOCK_PIXELS) / 2.0;
            let bottom_y = (row_base
                + usize::from(HALF_BLOCK_PIXELS))
                as f64
                + f64::from(HALF_BLOCK_PIXELS) / 2.0;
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

fn draw_braille(
    frame: &mut Buffer,
    rect: Rect,
    bands: &[f64],
    source_len: usize,
) {
    let width = usize::from(rect.width);
    let height = usize::from(rect.height);
    let dot_rows = height
        .saturating_mul(usize::from(BRAILLE_DOTS_PER_COLUMN));
    if width == 0 || height == 0 {
        return;
    }
    let column_values = braille_column_values(
        width,
        bands,
        source_len,
    );
    for row in 0..height {
        for column in 0..width {
            let left = column
                .saturating_mul(BRAILLE_COLUMNS);
            let right = left.saturating_add(1);
            let left_value = column_values[left];
            let right_value = column_values[right];
            let bits = braille_bar_bits(
                left_value,
                right_value,
                row,
                height,
                dot_rows,
            );
            if bits == 0 {
                continue;
            }
            let ch = char::from_u32(BRAILLE_BASE + bits)
                .unwrap_or(' ');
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

fn draw_ring_braille(
    frame: &mut Buffer,
    rect: Rect,
    bands: &[f64],
    source_len: usize,
) {
    let width = usize::from(rect.width);
    let height = usize::from(rect.height);
    if width == 0 || height == 0 {
        return;
    }
    let geometry = ring_geometry(rect);
    for column in 0..width {
        for row in 0..height {
            let mut bits: u32 = 0;
            for sub_x in 0..BRAILLE_COLUMNS {
                let x = (column * BRAILLE_COLUMNS + sub_x) as f64
                    + RING_HALF;
                for sub_y in 0..usize::from(BRAILLE_DOTS_PER_COLUMN) {
                    let y = (row
                        * usize::from(BRAILLE_DOTS_PER_COLUMN)
                        + sub_y) as f64
                        + RING_HALF;
                    if ring_bar_on(
                        x,
                        y,
                        &geometry,
                        bands,
                        source_len,
                    ) {
                        bits |= braille_bit(sub_x, sub_y);
                    }
                }
            }
            if bits == 0 {
                continue;
            }
            let ch = char::from_u32(BRAILLE_BASE + bits)
                .unwrap_or(' ');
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

fn braille_column_values(
    width: usize,
    bands: &[f64],
    source_len: usize,
) -> Vec<f64> {
    let columns = width.saturating_mul(BRAILLE_COLUMNS);
    let mut values = Vec::with_capacity(columns);
    for column in 0..columns {
        let value = loudness(sample_band(
            column,
            columns,
            bands,
            source_len,
        ));
        values.push(value);
    }
    values
}

fn braille_bar_bits(
    left_value: f64,
    right_value: f64,
    row: usize,
    rows: usize,
    dot_rows: usize,
) -> u32 {
    let (left_height, left_top) =
        bar_cells(left_value, dot_rows);
    let (right_height, right_top) =
        bar_cells(right_value, dot_rows);
    let mut bits: u32 = 0;
    for sub_y in 0..usize::from(BRAILLE_DOTS_PER_COLUMN) {
        let dot_row = row
            * usize::from(BRAILLE_DOTS_PER_COLUMN)
            + sub_y;
        let left_on = dot_row >= left_top
            && dot_row < left_top + left_height;
        let right_on = dot_row >= right_top
            && dot_row < right_top + right_height;
        if left_on {
            bits |= braille_bit(0, sub_y);
        }
        if right_on {
            bits |= braille_bit(1, sub_y);
        }
    }
    let _ = rows;
    bits
}

fn braille_bit(sub_x: usize, sub_y: usize) -> u32 {
    match (sub_x, sub_y) {
        (0, 0) => 0x01,
        (0, 1) => 0x02,
        (0, 2) => 0x04,
        (0, 3) => 0x40,
        (1, 0) => 0x08,
        (1, 1) => 0x10,
        (1, 2) => 0x20,
        (1, 3) => 0x80,
        _ => 0,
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
