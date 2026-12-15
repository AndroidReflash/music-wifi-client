use crate::app::App;
use crate::constants::{
    ACCENT, BG, BOTTOM_BORDER, DEVICES_PANEL_HEIGHT,
    EQUALIZER_PANEL_HEIGHT, FG, INNER_X, MIN_FRAME, MUTED,
    PANEL_BG, PANEL_MARGIN, PANEL_MAX_WIDTH, SELECTED_BG, SELECTED_FG,
    TEXT_X,
};
use crate::terminal::{Buffer, Cell};
use crate::ui::scroll;
use crate::view::View;

pub fn draw(app: &mut App, hint_rows: u16) {
    match app.view {
        View::Tracks => {}
        View::Equalizer => draw_equalizer(app, hint_rows),
        View::Devices => draw_devices(app, hint_rows),
    }
}

fn draw_equalizer(app: &mut App, hint_rows: u16) {
    let (x, y, width, height) = bounds(
        app.frame.width(),
        app.frame.height(),
        EQUALIZER_PANEL_HEIGHT,
        hint_rows,
    );
    if width < MIN_FRAME || height < MIN_FRAME {
        return;
    }
    draw_box(&mut app.frame, x, y, width, height, "Equalizer");

    let rows = height.saturating_sub(4);
    if rows == 0 || app.equalizer.gains.is_empty() {
        return;
    }

    let selected = app.equalizer.selected.min(app.equalizer.gains.len() - 1);
    app.equalizer.selected = selected;
    let first = scroll::visible_start(app.equalizer.first, selected, rows);
    app.equalizer.first = first;

    for row in 0..rows {
        let index = first.saturating_add(usize::from(row));
        if index >= app.equalizer.gains.len() {
            break;
        }
        let Some(hz) = app.equalizer.bands_hz.get(index).copied() else {
            continue;
        };
        let gain = app.equalizer.gains[index];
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

        let line = format!("{:>5} Hz  {:+5.1} dB", hz.round() as i32, gain);
        app.frame.write_text(
            x.saturating_add(TEXT_X),
            line_y,
            &line,
            fg,
            bg,
            width.saturating_sub(TEXT_X * 2),
        );
    }

    let hint = "[Up/Down] - \"band\"  [Left/Right] - \"gain\"  \
                [0] - \"reset\"  [Esc] - \"close\"";
    app.frame.write_text(
        x.saturating_add(TEXT_X),
        y.saturating_add(height).saturating_sub(TEXT_X),
        hint,
        MUTED,
        PANEL_BG,
        width.saturating_sub(TEXT_X * 2),
    );
}

fn draw_devices(app: &mut App, hint_rows: u16) {
    let (x, y, width, height) = bounds(
        app.frame.width(),
        app.frame.height(),
        DEVICES_PANEL_HEIGHT,
        hint_rows,
    );
    if width < MIN_FRAME || height < MIN_FRAME {
        return;
    }
    draw_box(&mut app.frame, x, y, width, height, "Output device");

    let total = app.devices.items.len().saturating_add(1);
    let selected = app.devices.selected.min(total - 1);
    app.devices.selected = selected;
    let rows = height.saturating_sub(4);

    if rows == 0 {
        return;
    }

    if app.devices.loading && app.devices.items.is_empty() {
        app.frame.write_text(
            x.saturating_add(TEXT_X),
            y.saturating_add(TEXT_X),
            "loading...",
            MUTED,
            PANEL_BG,
            width.saturating_sub(TEXT_X * 2),
        );
    } else {
        let first = scroll::visible_start(app.devices.first, selected, rows);
        app.devices.first = first;

        for row in 0..rows {
            let index = first.saturating_add(usize::from(row));
            if index >= total {
                break;
            }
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

            let current = if index == 0 {
                app.settings.output_device.trim().is_empty()
            } else {
                app.settings.output_device
                    == app.devices.items[index - 1]
            };
            let marker = if current { "*" } else { " " };
            let name = if index == 0 {
                "System default"
            } else {
                app.devices.items[index - 1].as_str()
            };
            let line = format!("{marker} {name}");
            app.frame.write_text(
                x.saturating_add(TEXT_X),
                line_y,
                &line,
                fg,
                bg,
                width.saturating_sub(TEXT_X * 2),
            );
        }
    }

    let hint = "[Up/Down] - \"select\"  [Enter] - \"apply\"  \
                [R] - \"refresh\"  [Esc] - \"close\"";
    app.frame.write_text(
        x.saturating_add(TEXT_X),
        y.saturating_add(height).saturating_sub(TEXT_X),
        hint,
        MUTED,
        PANEL_BG,
        width.saturating_sub(TEXT_X * 2),
    );
}

pub(super) fn bounds(
    frame_width: u16,
    frame_height: u16,
    max_height: u16,
    hint_rows: u16,
) -> (u16, u16, u16, u16) {
    let width = PANEL_MAX_WIDTH
        .min(frame_width.saturating_sub(PANEL_MARGIN * 2));
    let available_height = frame_height.saturating_sub(
        hint_rows
            .saturating_add(BOTTOM_BORDER)
            .saturating_add(INNER_X),
    );
    let height = max_height.min(available_height);
    let x = frame_width.saturating_sub(width) / 2;
    let y = INNER_X
        .saturating_add(available_height.saturating_sub(height) / 2);
    (x, y, width, height)
}

pub(super) fn draw_box(
    frame: &mut Buffer,
    x: u16,
    y: u16,
    width: u16,
    height: u16,
    title: &str,
) {
    if width < MIN_FRAME || height < MIN_FRAME {
        return;
    }

    frame.fill(
        x,
        y,
        width,
        height,
        Cell::new(' ', FG, PANEL_BG),
    );

    let right = x.saturating_add(width).saturating_sub(1);
    let bottom = y.saturating_add(height).saturating_sub(1);

    for column in 0..width {
        let cell = if column == 0 || column == width - 1 {
            Cell::new('+', ACCENT, PANEL_BG)
        } else {
            Cell::new('-', ACCENT, PANEL_BG)
        };
        frame.put(x.saturating_add(column), y, cell);
        frame.put(x.saturating_add(column), bottom, cell);
    }

    for row in 1..height.saturating_sub(1) {
        let cell = Cell::new('|', ACCENT, PANEL_BG);
        frame.put(x, y.saturating_add(row), cell);
        frame.put(right, y.saturating_add(row), cell);
    }

    frame.write_text(
        x.saturating_add(TEXT_X),
        y.saturating_add(INNER_X),
        title,
        ACCENT,
        PANEL_BG,
        width.saturating_sub(TEXT_X * 2),
    );
}
