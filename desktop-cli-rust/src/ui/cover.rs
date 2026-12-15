use crossterm::style::Color;
use desktop_core::player::CoverImage;
use desktop_core::settings::RenderMode;

use crate::app::App;
use crate::constants::{
    ANSI_PALETTE, ASCII_LUMA_RAMP, BG, BRAILLE_BASE,
    BRAILLE_COLUMNS, BRAILLE_DOTS_PER_COLUMN, CENTER_DIVISOR,
    CHANNEL_MAX, FG, HALF_BLOCK_PIXELS, LUMINANCE_BLUE,
    LUMINANCE_GREEN, LUMINANCE_RED, LUMINANCE_SCALE, RGBA_ALPHA,
    RGBA_BLUE, RGBA_CHANNELS, RGBA_GREEN, RGBA_RED, UPPER_HALF_BLOCK,
};
use crate::terminal::{Cell, TerminalCapabilities};

use super::layout;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct CoverKey {
    index: usize,
    width: u16,
    height: u16,
    mode: RenderMode,
}

pub struct RenderedCover {
    key: CoverKey,
    width: u16,
    height: u16,
    cells: Vec<Cell>,
}

pub(super) fn draw(app: &mut App, hint_rows: u16) {
    let mode = app.settings.cover_render_mode;
    if !mode_supported(mode, app.terminal.unicode) {
        return;
    }
    let Some(rect) = layout::cover_rect(app, hint_rows) else {
        return;
    };
    let Some(index) = layout::visible_cover_index(app) else {
        return;
    };
    let key = CoverKey {
        index,
        width: rect.width,
        height: rect.height,
        mode,
    };
    let stale = app
        .cover.render
        .as_ref()
        .map(|rendered| rendered.key != key)
        .unwrap_or(true);
    if stale {
        let rendered = {
            let Some(image) = app.cover.image.as_ref() else {
                return;
            };
            render(image, key, app.terminal)
        };
        app.cover.render = rendered;
    }
    let Some(rendered) = app.cover.render.as_ref() else {
        return;
    };
    let width = usize::from(rendered.width);
    let height = usize::from(rendered.height);
    for row in 0..height {
        for column in 0..width {
            let cell = rendered.cells[row * width + column];
            app.frame.put(
                rect.x.saturating_add(
                    u16::try_from(column).unwrap_or(u16::MAX),
                ),
                rect.y.saturating_add(
                    u16::try_from(row).unwrap_or(u16::MAX),
                ),
                cell,
            );
        }
    }
}

fn mode_supported(mode: RenderMode, unicode: bool) -> bool {
    match mode {
        RenderMode::Ascii => true,
        RenderMode::Unicode | RenderMode::Braille => unicode,
    }
}

fn render(
    image: &CoverImage,
    key: CoverKey,
    terminal: TerminalCapabilities,
) -> Option<RenderedCover> {
    if !mode_supported(key.mode, terminal.unicode) {
        return None;
    }
    let cells = match key.mode {
        RenderMode::Ascii => render_ascii(image, key),
        RenderMode::Unicode => {
            render_half_blocks(image, key, terminal.truecolor)
        }
        RenderMode::Braille => {
            render_braille(image, key, terminal.truecolor)
        }
    };
    Some(RenderedCover {
        key,
        width: key.width,
        height: key.height,
        cells,
    })
}

fn render_braille(
    image: &CoverImage,
    key: CoverKey,
    truecolor: bool,
) -> Vec<Cell> {
    let width = usize::from(key.width);
    let height = usize::from(key.height);
    let pixel_width = width.saturating_mul(BRAILLE_COLUMNS);
    let pixel_height = height
        .saturating_mul(usize::from(BRAILLE_DOTS_PER_COLUMN));
    let mut cells = Vec::with_capacity(width * height);
    for row in 0..height {
        for column in 0..width {
            let cell = braille_cell(
                image,
                column,
                row,
                pixel_width,
                pixel_height,
                truecolor,
            );
            cells.push(cell);
        }
    }
    cells
}

fn braille_cell(
    image: &CoverImage,
    column: usize,
    row: usize,
    pixel_width: usize,
    pixel_height: usize,
    truecolor: bool,
) -> Cell {
    let mut bits: u32 = 0;
    let mut red_sum: u32 = 0;
    let mut green_sum: u32 = 0;
    let mut blue_sum: u32 = 0;
    let mut count: u32 = 0;
    let x_base = column * BRAILLE_COLUMNS;
    let y_base = row * usize::from(BRAILLE_DOTS_PER_COLUMN);
    for sub_y in 0..usize::from(BRAILLE_DOTS_PER_COLUMN) {
        for sub_x in 0..BRAILLE_COLUMNS {
            let x = x_base + sub_x;
            let y = y_base + sub_y;
            let rgb = sample_pixel(
                image,
                x,
                y,
                pixel_width,
                pixel_height,
            );
            red_sum = red_sum.saturating_add(u32::from(rgb.0));
            green_sum =
                green_sum.saturating_add(u32::from(rgb.1));
            blue_sum =
                blue_sum.saturating_add(u32::from(rgb.2));
            count = count.saturating_add(1);
            if usize::from(luminance(rgb)) > 127 {
                bits |= braille_bit(sub_x, sub_y);
            }
        }
    }
    if bits == 0 || count == 0 {
        return Cell::new(' ', FG, BG);
    }
    let red = (red_sum / count).min(CHANNEL_MAX) as u8;
    let green = (green_sum / count).min(CHANNEL_MAX) as u8;
    let blue = (blue_sum / count).min(CHANNEL_MAX) as u8;
    let fg = terminal_color((red, green, blue), truecolor);
    let ch = char::from_u32(BRAILLE_BASE + bits).unwrap_or(' ');
    Cell::new(ch, fg, BG)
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

fn render_half_blocks(
    image: &CoverImage,
    key: CoverKey,
    truecolor: bool,
) -> Vec<Cell> {
    let width = usize::from(key.width);
    let height = usize::from(key.height);
    let pixel_height = height * usize::from(HALF_BLOCK_PIXELS);
    let mut cells = Vec::with_capacity(width * height);
    for row in 0..height {
        let top_row = row * usize::from(HALF_BLOCK_PIXELS);
        let bottom_row = top_row + 1;
        for column in 0..width {
            let top =
                sample_pixel(image, column, top_row, width, pixel_height);
            let bottom = sample_pixel(
                image,
                column,
                bottom_row,
                width,
                pixel_height,
            );
            let fg = terminal_color(top, truecolor);
            let bg = terminal_color(bottom, truecolor);
            cells.push(Cell::new(UPPER_HALF_BLOCK, fg, bg));
        }
    }
    cells
}

fn render_ascii(image: &CoverImage, key: CoverKey) -> Vec<Cell> {
    let width = usize::from(key.width);
    let height = usize::from(key.height);
    let ramp = ASCII_LUMA_RAMP.as_bytes();
    let last = ramp.len().saturating_sub(1).max(1);
    let mut cells = Vec::with_capacity(width * height);
    for row in 0..height {
        for column in 0..width {
            let rgb = sample_pixel(image, column, row, width, height);
            let luma = usize::from(luminance(rgb));
            let index = (luma * last / CHANNEL_MAX as usize).min(last);
            let ch = char::from(ramp[index]);
            cells.push(Cell::new(ch, FG, BG));
        }
    }
    cells
}

fn sample_pixel(
    image: &CoverImage,
    x: usize,
    y: usize,
    dest_width: usize,
    dest_height: usize,
) -> (u8, u8, u8) {
    if image.width == 0
        || image.height == 0
        || dest_width == 0
        || dest_height == 0
    {
        return (0, 0, 0);
    }
    let side = image.width.min(image.height);
    let origin_x = (image.width - side) / CENTER_DIVISOR;
    let origin_y = (image.height - side) / CENTER_DIVISOR;
    let x0 = origin_x + x * side / dest_width;
    let mut x1 = origin_x + (x + 1) * side / dest_width;
    if x1 <= x0 {
        x1 = x0 + 1;
    }
    let y0 = origin_y + y * side / dest_height;
    let mut y1 = origin_y + (y + 1) * side / dest_height;
    if y1 <= y0 {
        y1 = y0 + 1;
    }
    let x1 = x1.min(image.width);
    let y1 = y1.min(image.height);
    let mut sum_red = 0_u64;
    let mut sum_green = 0_u64;
    let mut sum_blue = 0_u64;
    for source_y in y0..y1 {
        for source_x in x0..x1 {
            let index = (source_y * image.width + source_x)
                * RGBA_CHANNELS;
            let red = u64::from(
                image.pixels[index + RGBA_RED],
            );
            let green = u64::from(
                image.pixels[index + RGBA_GREEN],
            );
            let blue = u64::from(
                image.pixels[index + RGBA_BLUE],
            );
            let alpha = u64::from(
                image.pixels[index + RGBA_ALPHA],
            );
            sum_red += red * alpha;
            sum_green += green * alpha;
            sum_blue += blue * alpha;
        }
    }
    let count = (x1.saturating_sub(x0))
        .saturating_mul(y1.saturating_sub(y0));
    let count = u64::try_from(count).unwrap_or(u64::MAX).max(1);
    let maximum = u64::from(CHANNEL_MAX);
    let denominator = count.saturating_mul(maximum).max(1);
    let red = (sum_red / denominator) as u8;
    let green = (sum_green / denominator) as u8;
    let blue = (sum_blue / denominator) as u8;
    (red, green, blue)
}

fn luminance((red, green, blue): (u8, u8, u8)) -> u8 {
    let red = u32::from(red);
    let green = u32::from(green);
    let blue = u32::from(blue);
    let value = (
        red * LUMINANCE_RED
            + green * LUMINANCE_GREEN
            + blue * LUMINANCE_BLUE
    ) / LUMINANCE_SCALE;
    value.min(CHANNEL_MAX) as u8
}

fn terminal_color((red, green, blue): (u8, u8, u8), truecolor: bool) -> Color {
    if truecolor {
        Color::Rgb { r: red, g: green, b: blue }
    } else {
        nearest_ansi(red, green, blue)
    }
}

fn nearest_ansi(red: u8, green: u8, blue: u8) -> Color {
    let mut best = ANSI_PALETTE[0].0;
    let mut best_distance = u32::MAX;
    for &(color, palette_red, palette_green, palette_blue) in
        &ANSI_PALETTE
    {
        let dr = i32::from(red) - i32::from(palette_red);
        let dg = i32::from(green) - i32::from(palette_green);
        let db = i32::from(blue) - i32::from(palette_blue);
        let distance = (dr * dr + dg * dg + db * db) as u32;
        if distance < best_distance {
            best_distance = distance;
            best = color;
        }
    }
    best
}
