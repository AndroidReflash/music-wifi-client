use desktop_core::settings::{format_binding, HotkeyAction};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

use crate::app::App;
use crate::constants::{
    BG, BOTTOM_BORDER, ERROR, HINT_SEPARATOR, INNER_X, LIST_TOP,
    MIN_HEIGHT, MIN_WIDTH, MUTED, TEXT_X,
};
use crate::dialog::Dialog;
use crate::view::View;

pub struct HintItem {
    key: String,
    action: String,
}

impl HintItem {
    fn new(
        key: impl Into<String>,
        action: impl Into<String>,
    ) -> Self {
        Self {
            key: key.into(),
            action: action.into(),
        }
    }


    fn text(&self) -> String {
        format!("[{}] - \"{}\"", self.key, self.action)
    }
}

pub fn hint_rows_for(
    app: &App,
    width: u16,
) -> u16 {
    let inner = inner_width(width);
    if inner == 0 {
        return 1;
    }
    let lines = layout_lines(&items_for(app), inner);
    lines.len().max(1) as u16
}

pub fn draw(
    app: &mut App,
    hint_rows: u16,
) {
    let width = app.frame.width();
    let height = app.frame.height();
    let available = inner_width(width);
    if available == 0 || hint_rows == 0 {
        return;
    }
    let first_row = height
        .saturating_sub(hint_rows)
        .saturating_sub(BOTTOM_BORDER);
    let lines = layout_lines(&items_for(app), available);

    for row in 0..hint_rows {
        let y = first_row.saturating_add(row);
        let index = usize::from(row);
        if index == 0 {
            if let Some(error) = app.error.as_deref() {
                app.frame.write_text(
                    TEXT_X,
                    y,
                    &fit_text(error, available),
                    ERROR,
                    BG,
                    available,
                );
                continue;
            }
        }
        let text = lines.get(index).cloned().unwrap_or_default();
        app.frame.write_text(
            TEXT_X,
            y,
            &fit_text(&text, available),
            MUTED,
            BG,
            available,
        );
    }
}

pub fn draw_too_small(
    app: &mut App,
    min_width: u16,
    min_height: u16,
) {
    let width = app.frame.width();
    let height = app.frame.height();
    let message = format!(
        "terminal too small: {}x{}, need {}x{}",
        width, height, min_width, min_height,
    );
    let hint = "resize terminal";
    let available = width;
    let y = height / 2;
    if height == 0 || width == 0 {
        return;
    }
    let message_y = y.saturating_sub(1);
    let x = centered_x(width, display_width(&message));
    app.frame.write_text(
        x,
        message_y,
        &fit_text(&message, available),
        ERROR,
        BG,
        available,
    );
    let hint_x = centered_x(width, display_width(hint));
    let hint_y = message_y.saturating_add(1);
    if hint_y < height {
        app.frame.write_text(
            hint_x,
            hint_y,
            &fit_text(hint, available),
            MUTED,
            BG,
            available,
        );
    }
}

pub fn min_size(app: &App, width: u16) -> (u16, u16) {
    let hint_rows = hint_rows_for(app, width.max(MIN_WIDTH));
    let min_height = MIN_HEIGHT.max(
        hint_rows
            .saturating_add(LIST_TOP)
            .saturating_add(BOTTOM_BORDER)
            .saturating_add(INNER_X),
    );
    (MIN_WIDTH, min_height)
}

fn centered_x(width: u16, text_width: u16) -> u16 {
    width.saturating_sub(text_width) / 2
}

fn inner_width(width: u16) -> u16 {
    width.saturating_sub(TEXT_X * 2)
}

fn items_for(app: &App) -> Vec<HintItem> {
    if app.playback.search_active {
        return vec![
            HintItem::new("/", "filter"),
            HintItem::new("Enter", "apply"),
            HintItem::new("Esc", "cancel"),
            HintItem::new("Backspace", "delete char"),
        ];
    }
    match app.dialog {
        Some(Dialog::DeleteConfirm(_)) => vec![
            HintItem::new("Y", "confirm"),
            HintItem::new("N", "cancel"),
            HintItem::new("Esc", "cancel"),
        ],
        Some(Dialog::Settings) => vec![
            HintItem::new("Up/Down", "select"),
            HintItem::new("Enter", "change"),
            HintItem::new("Del", "clear binding"),
            HintItem::new("Esc", "close"),
        ],
        Some(Dialog::GlobalHotkeys) => vec![
            HintItem::new("Up/Down", "select"),
            HintItem::new("Enter", "capture"),
            HintItem::new("Del", "clear binding"),
            HintItem::new("Esc", "back"),
        ],
        Some(Dialog::HotkeyCapture(_))
        | Some(Dialog::GlobalHotkeyCapture(_)) => vec![
            HintItem::new("key", "capture"),
            HintItem::new("Esc", "cancel"),
        ],
        Some(Dialog::ServerAddress) => vec![
            HintItem::new("type", "address"),
            HintItem::new("Enter", "apply"),
            HintItem::new("Esc", "back"),
        ],
        Some(Dialog::FolderPicker) => vec![
            HintItem::new("Up/Down", "select"),
            HintItem::new("Enter", "open"),
            HintItem::new("A", "apply"),
            HintItem::new("R", "refresh"),
            HintItem::new("Esc", "back"),
        ],
        None => match app.view {
            View::Tracks => track_items(app),
            View::Equalizer => vec![
                HintItem::new("Up/Down", "band"),
                HintItem::new("Left/Right", "gain"),
                HintItem::new("0", "reset"),
                HintItem::new("Esc", "close"),
                HintItem::new("Q", "quit"),
            ],
            View::Devices => vec![
                HintItem::new("Up/Down", "select"),
                HintItem::new("Enter", "apply"),
                HintItem::new("R", "refresh"),
                HintItem::new("Esc", "close"),
                HintItem::new("Q", "quit"),
            ],
        },
    }
}

fn track_items(app: &App) -> Vec<HintItem> {
    vec![
        HintItem::new("Up/Down", "select"),
        HintItem::new("Enter", "play"),
        HintItem::new(
            binding_label(app, HotkeyAction::PlayPause),
            "pause",
        ),
        HintItem::new(
            binding_label(app, HotkeyAction::Next),
            "next",
        ),
        HintItem::new(
            binding_label(app, HotkeyAction::Previous),
            "prev",
        ),
        HintItem::new("/", "search"),
        HintItem::new("Del", "delete"),
        HintItem::new("F2", "settings"),
        HintItem::new(
            binding_label(app, HotkeyAction::Rewind),
            "rewind",
        ),
        HintItem::new(
            binding_label(app, HotkeyAction::Forward),
            "forward",
        ),
        HintItem::new(
            binding_label(app, HotkeyAction::VolumeDown),
            "volume down",
        ),
        HintItem::new(
            binding_label(app, HotkeyAction::VolumeUp),
            "volume up",
        ),
        HintItem::new(
            binding_label(app, HotkeyAction::Shuffle),
            "shuffle",
        ),
        HintItem::new(
            binding_label(app, HotkeyAction::Repeat),
            "repeat",
        ),
        HintItem::new("E", "eq"),
        HintItem::new("D", "devices"),
        HintItem::new("Q", "quit"),
    ]
}

fn binding_label(app: &App, action: HotkeyAction) -> String {
    if app.settings.hotkeys_global
        && matches!(
            app.global_hotkeys_ui.state,
            desktop_core::global_hotkeys::GlobalHotkeysState::Active { .. }
        )
    {
        return app
            .settings
            .hotkeys
            .get(&action)
            .map(|binding| binding.to_string())
            .unwrap_or_else(|| "<none>".to_owned());
    }
    app.settings
        .terminal_hotkeys
        .get(&action)
        .map(format_binding)
        .unwrap_or_else(|| "none".to_owned())
}

fn layout_lines(items: &[HintItem], width: u16) -> Vec<String> {
    if items.is_empty() {
        return Vec::new();
    }
    let mut lines: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut current_width: u16 = 0;
    let separator_width = display_width(HINT_SEPARATOR);

    for item in items {
        let text = item.text();
        let item_width = display_width(&text);
        if current.is_empty() {
            current = text;
            current_width = item_width;
            continue;
        }
        let needed = current_width
            .saturating_add(separator_width)
            .saturating_add(item_width);
        if needed <= width {
            current.push_str(HINT_SEPARATOR);
            current.push_str(&text);
            current_width = needed;
        } else {
            lines.push(current);
            current = text;
            current_width = item_width;
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines
}

fn display_width(text: &str) -> u16 {
    let width = text.width();
    let converted = u16::try_from(width);
    converted.unwrap_or(u16::MAX)
}

fn fit_text(text: &str, max_width: u16) -> String {
    let mut out = String::new();
    let mut used: u16 = 0;
    for ch in text.chars() {
        let ch_width = ch.width().unwrap_or(0);
        let converted = u16::try_from(ch_width);
        let ch_width = converted.unwrap_or(u16::MAX);
        if used.saturating_add(ch_width) > max_width {
            break;
        }
        out.push(ch);
        used = used.saturating_add(ch_width);
    }
    out
}
