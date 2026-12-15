use std::f64::consts::{FRAC_PI_2, TAU};

use crossterm::style::Color;

pub const BG: Color = Color::Reset;
pub const FG: Color = Color::White;
pub const MUTED: Color = Color::Grey;
pub const ACCENT: Color = Color::Cyan;
pub const ERROR: Color = Color::Red;
pub const SELECTED_FG: Color = Color::Black;
pub const SELECTED_BG: Color = Color::DarkCyan;
pub const PANEL_BG: Color = Color::Black;

pub const ANSI_PALETTE: [(Color, u8, u8, u8); 16] = [
    (Color::Black, 0, 0, 0),
    (Color::DarkRed, 128, 0, 0),
    (Color::DarkGreen, 0, 128, 0),
    (Color::DarkYellow, 128, 128, 0),
    (Color::DarkBlue, 0, 0, 128),
    (Color::DarkMagenta, 128, 0, 128),
    (Color::DarkCyan, 0, 128, 128),
    (Color::Grey, 192, 192, 192),
    (Color::DarkGrey, 128, 128, 128),
    (Color::Red, 255, 0, 0),
    (Color::Green, 0, 255, 0),
    (Color::Yellow, 255, 255, 0),
    (Color::Blue, 0, 0, 255),
    (Color::Magenta, 255, 0, 255),
    (Color::Cyan, 0, 255, 255),
    (Color::White, 255, 255, 255),
];

pub const ENV_LC_ALL: &str = "LC_ALL";
pub const ENV_LC_CTYPE: &str = "LC_CTYPE";
pub const ENV_LANG: &str = "LANG";
pub const ENV_COLORTERM: &str = "COLORTERM";
pub const ENV_WAYLAND_DISPLAY: &str = "WAYLAND_DISPLAY";
pub const ENV_XDG_SESSION_TYPE: &str = "XDG_SESSION_TYPE";
pub const SESSION_WAYLAND: &str = "wayland";
pub const UTF8_HYPHEN: &str = "utf-8";
pub const UTF8_COMPACT: &str = "utf8";
pub const TRUECOLOR: &str = "truecolor";
pub const TRUECOLOR_24BIT: &str = "24bit";
pub const ASCII_LUMA_RAMP: &str = " .:-=+*#%@";
pub const HINT_SEPARATOR: &str = "  ";

pub const ASCII_BAR_CHAR: char = '#';
pub const UPPER_HALF_BLOCK: char = '▀';
pub const LOWER_HALF_BLOCK: char = '▄';
pub const FULL_BLOCK: char = '█';
pub const BRAILLE_BASE: u32 = 0x2800;
pub const BRAILLE_DOTS_PER_COLUMN: u16 = 4;
pub const BRAILLE_COLUMNS: usize = 2;

pub const TOP_ROW: u16 = 0;
pub const STATUS_ROW: u16 = 1;
pub const SEPARATOR_ROW: u16 = 2;
pub const LIST_TOP: u16 = 3;
pub const BOTTOM_BORDER: u16 = 1;
pub const MIN_FRAME: u16 = 2;
pub const INNER_X: u16 = 1;
pub const TEXT_X: u16 = 2;
pub const PANEL_MARGIN: u16 = 2;
pub const PANEL_MAX_WIDTH: u16 = 60;
pub const MIN_WIDTH: u16 = 40;
pub const MIN_HEIGHT: u16 = 10;
pub const EQUALIZER_PANEL_HEIGHT: u16 = 16;
pub const DEVICES_PANEL_HEIGHT: u16 = 16;
pub const HALF_BLOCK_PIXELS: u16 = 2;
pub const COVER_WIDTH_PER_ROW: u16 = 2;
pub const COLUMN_SPLIT_DIVISOR: u16 = 2;
pub const MIN_COLUMN_WIDTH: u16 = 24;
pub const COLUMN_GAP: u16 = 1;

pub const INDEX_WIDTH: usize = 3;
pub const RGBA_CHANNELS: usize = 4;
pub const RGBA_RED: usize = 0;
pub const RGBA_GREEN: usize = 1;
pub const RGBA_BLUE: usize = 2;
pub const RGBA_ALPHA: usize = 3;
pub const CENTER_DIVISOR: usize = 2;

pub const MIN_VOLUME: f32 = 0.0;
pub const MAX_VOLUME: f32 = 1.0;
pub const VOLUME_STEP: f32 = 0.05;
pub const EQ_STEP_DB: f32 = 1.0;
pub const EQ_NEUTRAL_DB: f32 = 0.0;
pub const PERCENT: f32 = 100.0;
pub const BAND_DROP_FRACTION: f32 = 0.3;
pub const BAND_CURVE_EXPONENT: f32 = 0.45;
pub const BAND_AMPLITUDE_EXPONENT: f32 = 0.4;
pub const RING_INNER_RADIUS: f64 = 0.24;
pub const RING_OUTER_RADIUS: f64 = 0.5;
pub const RING_BARS_PER_SIDE: f64 = 1.0;
pub const RING_MIN_BAR_COUNT: f64 = 1.0;
pub const RING_BAR_FILL: f64 = 0.5;
pub const RING_MIN_LENGTH: f64 = 1.0;
pub const RING_FREQ_WEIGHT_BASE: f64 = 1.0;
pub const RING_FREQ_WEIGHT_FACTOR: f64 = 0.3;
pub const RING_FREQ_WEIGHT_EXPONENT: f64 = 1.5;
pub const RING_CENTER_DIVISOR: f64 = 2.0;
pub const RING_HALF: f64 = 0.5;
pub const RING_START_ANGLE: f64 = -FRAC_PI_2;
pub const RING_FULL_TURN: f64 = TAU;

pub const CHANNEL_MAX: u32 = 255;
pub const LUMINANCE_RED: u32 = 2126;
pub const LUMINANCE_GREEN: u32 = 7152;
pub const LUMINANCE_BLUE: u32 = 722;
pub const LUMINANCE_SCALE: u32 = 10_000;

pub const SEEK_STEP_MS: u64 = 5_000;
pub const MILLIS_PER_SECOND: u64 = 1_000;
pub const SECONDS_PER_MINUTE: u64 = 60;

pub const SETTINGS_ROW_FOLDER: usize = 0;
pub const SETTINGS_ROW_SOURCE: usize = 1;
pub const SETTINGS_ROW_SERVER: usize = 2;
pub const SETTINGS_ROW_AUTOPLAY: usize = 3;
pub const SETTINGS_ROW_GLOBAL_HOTKEYS: usize = 4;
pub const SETTINGS_ROW_GLOBAL_BINDINGS: usize = 5;
pub const SETTINGS_ROW_VISUALIZER: usize = 6;
pub const SETTINGS_ROW_VISUALIZER_RING: usize = 7;
pub const SETTINGS_ROW_VISUALIZER_RENDER: usize = 8;
pub const SETTINGS_ROW_COVER: usize = 9;
pub const SETTINGS_ROW_COVER_RENDER: usize = 10;
pub const SETTINGS_FIXED_ROWS: usize = 11;
pub const SETTINGS_PANEL_HEIGHT: u16 = 20;
pub const FOLDER_PANEL_HEIGHT: u16 = 18;
pub const CAPTURE_PANEL_HEIGHT: u16 = 8;
pub const SERVER_PANEL_HEIGHT: u16 = 8;
pub const DELETE_PANEL_HEIGHT: u16 = 7;
