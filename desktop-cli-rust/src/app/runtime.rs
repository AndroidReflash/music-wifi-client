use std::io::{self, Write};
use std::sync::mpsc::{Receiver, Sender};

use desktop_core::global_hotkeys::{
    GlobalHotkeysHandle, GlobalHotkeyNotice,
};
use desktop_core::network::{NetworkHandle, NetworkNotice};
use desktop_core::player::PlayerHandle;
use desktop_core::settings::{HotkeyAction, PhysicalKeyId, Settings};
use player_core::{equalizer_bands, equalizer_max_db};

use crate::constants::EQ_NEUTRAL_DB;
use crate::dialog::Dialog;
use crate::event::LoopEvent;
use crate::terminal::{Buffer, Renderer, TerminalCapabilities};
use crate::ui;
use crate::view::View;

use super::cover_flow::CoverFlow;
use super::cover_state::CoverState;
use super::devices_flow::DevicesFlow;
use super::devices_state::DevicesState;
use super::equalizer_flow::EqualizerFlow;
use super::equalizer_state::EqualizerState;
use super::events_flow::EventsFlow;
use super::folder_flow::FolderFlow;
use super::global_hotkeys_ui_state::GlobalHotkeysUiState;
use super::hotkeys_flow::HotkeysFlow;
use super::network_flow::NetworkFlow;
use super::network_state::NetworkState;
use super::playback_flow::PlaybackFlow;
use super::playback_state::PlaybackState;
use super::settings_flow::SettingsFlow;
use super::settings_ui_state::SettingsUiState;

pub struct App {
    pub(crate) frame: Buffer,
    pub(crate) renderer: Renderer,
    pub(crate) settings: Settings,
    pub(crate) playback: PlaybackState,
    pub(crate) network: NetworkState,
    pub(crate) cover: CoverState,
    pub(crate) equalizer: EqualizerState,
    pub(crate) devices: DevicesState,
    pub(crate) settings_ui: SettingsUiState,
    pub(crate) global_hotkeys_ui: GlobalHotkeysUiState,
    pub(crate) view: View,
    pub(crate) dialog: Option<Dialog>,
    pub(crate) error: Option<String>,
    pub(crate) terminal: TerminalCapabilities,
    pub(crate) running: bool,
    pub(crate) sender: Sender<LoopEvent>,
}

impl App {
    pub fn new(
        width: u16,
        height: u16,
        settings: Settings,
        playback: PlayerHandle,
        network: NetworkHandle,
        network_notices: Receiver<NetworkNotice>,
        global_hotkeys: GlobalHotkeysHandle,
        global_hotkeys_notices: Receiver<GlobalHotkeyNotice>,
        sender: Sender<LoopEvent>,
    ) -> Self {
        let eq_bands_hz = equalizer_bands();
        let eq_max_db = equalizer_max_db();
        let mut eq_gains = settings.equalizer.clone();
        eq_gains.resize(eq_bands_hz.len(), EQ_NEUTRAL_DB);
        eq_gains.truncate(eq_bands_hz.len());
        let autoplay_pending = settings.autoplay;

        let mut app = Self {
            frame: Buffer::new(width, height),
            renderer: Renderer::new(width, height),
            settings,
            playback: PlaybackState::new(playback),
            network: NetworkState::new(network, network_notices),
            cover: CoverState::new(),
            equalizer: EqualizerState::new(
                eq_bands_hz,
                eq_max_db,
                eq_gains,
            ),
            devices: DevicesState::new(),
            settings_ui: SettingsUiState::new(),
            global_hotkeys_ui: GlobalHotkeysUiState::new(
                global_hotkeys,
                global_hotkeys_notices,
            ),
            view: View::Tracks,
            dialog: None,
            error: None,
            terminal: TerminalCapabilities::detect(),
            running: true,
            sender,
        };
        app.playback.autoplay_pending = autoplay_pending;
        app.sync_global_hotkeys();
        if !app.settings.is_local {
            app.sync_source();
        }
        app
    }

    pub fn is_running(&self) -> bool {
        self.running
    }

    pub fn draw(&mut self) {
        self.maybe_load_cover();
        ui::render(self);
    }

    pub fn present(
        &mut self,
        out: &mut impl Write,
    ) -> io::Result<()> {
        self.renderer.present(&self.frame, out)
    }

    pub fn position_ms(&self) -> u64 {
        self.playback.position_ms()
    }

    pub fn handle_loop(&mut self, event: LoopEvent) {
        EventsFlow::handle_loop(self, event);
    }

    pub fn current_track_index(&self) -> Option<usize> {
        self.playback.current_track_index()
    }

    fn maybe_load_cover(&mut self) {
        CoverFlow::maybe_load(self);
    }

    pub(crate) fn sync_global_hotkeys(&mut self) {
        HotkeysFlow::sync(self);
    }

    pub(crate) fn sync_source(&mut self) {
        NetworkFlow::sync_source(self);
    }

    pub(crate) fn maybe_autoplay(&mut self) {
        PlaybackFlow::maybe_autoplay(self);
    }

    pub(crate) fn open_server_address(&mut self) {
        SettingsFlow::open_server_address(self);
    }

    pub(crate) fn apply_server_address(&mut self) {
        SettingsFlow::apply_server_address(self);
    }

    pub(crate) fn run_action(&mut self, action: HotkeyAction) {
        PlaybackFlow::run_action(self, action);
    }

    pub(crate) fn move_selection(&mut self, delta: isize) {
        PlaybackFlow::move_selection(self, delta);
    }

    pub(crate) fn select_first(&mut self) {
        PlaybackFlow::select_first(self);
    }

    pub(crate) fn select_last(&mut self) {
        PlaybackFlow::select_last(self);
    }

    pub(crate) fn play_selected(&mut self) {
        PlaybackFlow::play_selected(self);
    }

    pub(crate) fn open_delete_confirm(&mut self) {
        FolderFlow::open_delete_confirm(self);
    }

    pub(crate) fn confirm_delete(&mut self, index: usize) {
        FolderFlow::confirm_delete(self, index);
    }

    pub(crate) fn open_settings(&mut self) {
        SettingsFlow::open(self);
    }

    pub(crate) fn activate_setting_row(&mut self) {
        SettingsFlow::activate_row(self);
    }

    pub(crate) fn clear_setting_binding(&mut self) {
        SettingsFlow::clear_binding(self);
    }

    pub(crate) fn open_global_hotkeys(&mut self) {
        HotkeysFlow::open(self);
    }

    pub(crate) fn begin_global_capture(
        &mut self,
        action: HotkeyAction,
    ) {
        HotkeysFlow::begin_capture(self, action);
    }

    pub(crate) fn handle_global_capture_key(
        &mut self,
        key: PhysicalKeyId,
        pressed: bool,
    ) {
        HotkeysFlow::handle_capture_key(self, key, pressed);
    }

    pub(crate) fn cancel_global_capture(&mut self) {
        HotkeysFlow::cancel_capture(self);
    }

    pub(crate) fn open_folder_picker(&mut self) {
        FolderFlow::open_folder_picker(self);
    }

    pub(crate) fn request_folder_list(&mut self) {
        FolderFlow::request_folder_list(self);
    }


    pub(crate) fn folder_total_rows(&self) -> usize {
        self.settings_ui.folder_total_rows()
    }

    pub(crate) fn enter_folder_row(&mut self) {
        FolderFlow::enter_folder_row(self);
    }

    pub(crate) fn apply_folder(&mut self) {
        FolderFlow::apply_folder(self);
    }

    pub(crate) fn open_equalizer(&mut self) {
        EqualizerFlow::open(self);
    }

    pub(crate) fn move_eq(&mut self, delta: isize) {
        EqualizerFlow::move_selection(self, delta);
    }

    pub(crate) fn adjust_eq(&mut self, delta: f32) {
        EqualizerFlow::adjust(self, delta);
    }

    pub(crate) fn reset_equalizer(&mut self) {
        EqualizerFlow::reset(self);
    }

    pub(crate) fn open_devices(&mut self) {
        DevicesFlow::open(self);
    }

    pub(crate) fn move_device(&mut self, delta: isize) {
        DevicesFlow::move_selection(self, delta);
    }

    pub(crate) fn refresh_devices(&mut self) {
        DevicesFlow::refresh(self);
    }


    pub(crate) fn apply_device_selection(&mut self) {
        DevicesFlow::apply_selection(self);
    }


}
