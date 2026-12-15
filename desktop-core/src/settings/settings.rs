use std::collections::BTreeMap;

use super::hotkey::{HotkeyAction, HotkeyBinding};
use super::render_mode::RenderMode;
use super::terminal_hotkey::{
    default_terminal_hotkeys, TerminalHotkeyBinding,
};
use super::theme_color::ThemeColor;

#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    pub server_address: String,
    pub is_local: bool,
    pub folder_address: String,
    pub theme_color: ThemeColor,
    pub show_visualizer: bool,
    pub show_cover: bool,
    pub output_device: String,
    pub volume: f32,
    pub equalizer: Vec<f32>,
    pub visualizer_ring: bool,
    pub cover_small: bool,
    pub show_cover_image: bool,
    pub cover_render_mode: RenderMode,
    pub visualizer_render_mode: RenderMode,
    pub panel_divider: bool,
    pub panel_transparent: bool,
    pub hotkeys_global: bool,
    pub shuffle: bool,
    pub repeat: bool,
    pub autoplay: bool,
    pub hotkeys: BTreeMap<HotkeyAction, HotkeyBinding>,
    pub terminal_hotkeys:
        BTreeMap<HotkeyAction, TerminalHotkeyBinding>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            server_address: String::new(),
            is_local: true,
            folder_address: String::new(),
            theme_color: ThemeColor::CYAN,
            show_visualizer: true,
            show_cover: true,
            output_device: String::new(),
            volume: 1.0,
            equalizer: Vec::new(),
            visualizer_ring: false,
            cover_small: false,
            show_cover_image: true,
            cover_render_mode: RenderMode::Unicode,
            visualizer_render_mode: RenderMode::Unicode,
            panel_divider: false,
            panel_transparent: false,
            hotkeys_global: false,
            shuffle: false,
            repeat: false,
            autoplay: false,
            hotkeys: BTreeMap::new(),
            terminal_hotkeys: default_terminal_hotkeys(),
        }
    }
}
