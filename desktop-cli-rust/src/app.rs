use std::collections::BTreeSet;
use std::env::var_os;
use std::fs::{read_dir, remove_file};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::Arc;
use std::thread;
use std::time::Instant;

use crossterm::event::{
    Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers,
};
use desktop_core::global_hotkeys::{
    GlobalHotkeyNotice, GlobalHotkeysHandle, GlobalHotkeysState,
};
use desktop_core::player::{
    decode_cover, CoverImage, PlayerHandle, PlayerNotice,
};
use desktop_core::settings::{
    self, HotkeyAction, HotkeyBinding, MAX_COMBO_KEYS,
    MAX_TERMINAL_COMBO_KEYS, PhysicalKeyId, Settings,
};
use player_core::{
    equalizer_bands, equalizer_max_db, output_devices, Player, PlayerEvent,
    PlayerSnapshot, PlayerState, RepeatMode, TrackData,
};

use crate::constants::{
    BOTTOM_BORDER, EQ_NEUTRAL_DB, EQ_STEP_DB, LIST_TOP, MAX_VOLUME,
    MIN_VOLUME, SEEK_STEP_MS, SETTINGS_FIXED_ROWS, SETTINGS_ROW_COVER,
    SETTINGS_ROW_FOLDER, SETTINGS_ROW_GLOBAL_BINDINGS,
    SETTINGS_ROW_GLOBAL_HOTKEYS, SETTINGS_ROW_VISUALIZER,
    SETTINGS_ROW_VISUALIZER_RING, VOLUME_STEP,
};
use crate::dialog::Dialog;
use crate::event::LoopEvent;
use crate::global_hotkeys;
use crate::keys;
use crate::terminal::{
    Buffer, Renderer, TerminalCapabilities,
};
use crate::ui;
use crate::view::View;

pub struct App {
    pub(crate) frame: Buffer,
    renderer: Renderer,
    pub(crate) settings: Settings,
    playback: PlayerHandle,
    pub(crate) player: Option<Arc<Player>>,
    pub(crate) tracks: Vec<TrackData>,
    pub(crate) snapshot: Option<PlayerSnapshot>,
    pub(crate) selected: Option<usize>,
    pub(crate) first_visible: usize,
    pub(crate) view: View,
    pub(crate) bands: Vec<f64>,
    pub(crate) cover: Option<CoverImage>,
    pub(crate) cover_for_index: Option<usize>,
    pub(crate) cover_loading: Option<usize>,
    pub(crate) cover_render: Option<ui::RenderedCover>,
    cover_generation: u64,
    pub(crate) terminal: TerminalCapabilities,
    pub(crate) eq_bands_hz: Vec<f32>,
    pub(crate) eq_max_db: f32,
    pub(crate) eq_gains: Vec<f32>,
    pub(crate) eq_selected: usize,
    pub(crate) eq_first: usize,
    pub(crate) devices: Vec<String>,
    pub(crate) devices_loading: bool,
    pub(crate) devices_selected: usize,
    pub(crate) devices_first: usize,
    pub(crate) dialog: Option<Dialog>,
    pub(crate) search_active: bool,
    pub(crate) search_query: String,
    pub(crate) filtered: Vec<usize>,
    pub(crate) settings_selected: usize,
    pub(crate) settings_first: usize,
    pub(crate) folder_path: PathBuf,
    pub(crate) folder_entries: Vec<PathBuf>,
    pub(crate) folder_loading: bool,
    pub(crate) folder_selected: usize,
    pub(crate) folder_first: usize,
    pub(crate) error: Option<String>,
    pub(crate) global_hotkeys_state: GlobalHotkeysState,
    pub(crate) global_hotkeys_selected: usize,
    pub(crate) global_hotkeys_first: usize,
    global_capture_pressed: BTreeSet<PhysicalKeyId>,
    global_capture_max: BTreeSet<PhysicalKeyId>,
    global_capture_committed: bool,
    global_hotkeys: GlobalHotkeysHandle,
    global_hotkeys_notices: Receiver<GlobalHotkeyNotice>,
    running: bool,
    sender: Sender<LoopEvent>,
    position_base_ms: u64,
    position_at: Instant,
    position_live: bool,
}

impl App {
    pub fn new(
        width: u16,
        height: u16,
        settings: Settings,
        playback: PlayerHandle,
        global_hotkeys: GlobalHotkeysHandle,
        global_hotkeys_notices: Receiver<GlobalHotkeyNotice>,
        sender: Sender<LoopEvent>,
    ) -> Self {
        let eq_bands_hz = equalizer_bands();
        let eq_max_db = equalizer_max_db();
        let mut eq_gains = settings.equalizer.clone();
        eq_gains.resize(eq_bands_hz.len(), EQ_NEUTRAL_DB);
        eq_gains.truncate(eq_bands_hz.len());

        let mut app = Self {
            frame: Buffer::new(width, height),
            renderer: Renderer::new(width, height),
            settings,
            playback,
            player: None,
            tracks: Vec::new(),
            snapshot: None,
            selected: None,
            first_visible: 0,
            view: View::Tracks,
            bands: Vec::new(),
            cover: None,
            cover_for_index: None,
            cover_loading: None,
            cover_render: None,
            cover_generation: 0,
            terminal: TerminalCapabilities::detect(),
            eq_bands_hz,
            eq_max_db,
            eq_gains,
            eq_selected: 0,
            eq_first: 0,
            devices: Vec::new(),
            devices_loading: false,
            devices_selected: 0,
            devices_first: 0,
            dialog: None,
            search_active: false,
            search_query: String::new(),
            filtered: Vec::new(),
            settings_selected: 0,
            settings_first: 0,
            folder_path: PathBuf::new(),
            folder_entries: Vec::new(),
            folder_loading: false,
            folder_selected: 0,
            folder_first: 0,
            error: None,
            global_hotkeys_state: GlobalHotkeysState::Off,
            global_hotkeys_selected: 0,
            global_hotkeys_first: 0,
            global_capture_pressed: BTreeSet::new(),
            global_capture_max: BTreeSet::new(),
            global_capture_committed: false,
            global_hotkeys,
            global_hotkeys_notices,
            running: true,
            sender,
            position_base_ms: 0,
            position_at: Instant::now(),
            position_live: false,
        };
        app.sync_global_hotkeys();
        app
    }

    pub fn is_running(&self) -> bool {
        self.running
    }

    pub fn draw(&mut self) {
        self.maybe_load_cover();
        ui::render(self);
    }

    pub fn present(&mut self, out: &mut impl Write) -> io::Result<()> {
        self.renderer.present(&self.frame, out)
    }

    pub fn position_ms(&self) -> u64 {
        let Some(snapshot) = &self.snapshot else {
            return 0;
        };

        let position = if self.position_live {
            let elapsed = self
                .position_at
                .elapsed()
                .as_millis()
                .min(u128::from(u64::MAX)) as u64;
            self.position_base_ms.saturating_add(elapsed)
        } else {
            snapshot.position_ms
        };

        match snapshot.duration_ms {
            Some(duration) => position.min(duration),
            None => position,
        }
    }

    pub fn handle_loop(&mut self, event: LoopEvent) {
        match event {
            LoopEvent::Input(event) => self.handle_input(event),
            LoopEvent::Wake => self.drain_notices(),
            LoopEvent::Devices(result) => self.devices_loaded(result),
            LoopEvent::FolderListed { path, result } => {
                self.folder_listed(path, result);
            }
            LoopEvent::CoverLoaded {
                index,
                image,
                generation,
            } => {
                self.cover_loaded(index, image, generation);
            }
            LoopEvent::InputFailed(error) => {
                self.error = Some(error);
                self.running = false;
            }
        }
    }

    fn drain_notices(&mut self) {
        while let Some(notice) = self.playback.try_recv_notice() {
            self.on_notice(notice);
        }
        if let Some(bands) = self.playback.drain_bands() {
            self.bands = bands;
        }
        while let Ok(notice) = self.global_hotkeys_notices.try_recv() {
            self.handle_global_hotkey_notice(notice);
        }
        self.refresh_snapshot();
    }

    fn handle_global_hotkey_notice(
        &mut self,
        notice: GlobalHotkeyNotice,
    ) {
        match notice {
            GlobalHotkeyNotice::Status(state) => {
                let unavailable = match &state {
                    GlobalHotkeysState::Unavailable(reason) => {
                        Some(reason.clone())
                    }
                    _ => None,
                };
                self.global_hotkeys_state = state;
                if let Some(reason) = unavailable {
                    if matches!(
                        self.dialog,
                        Some(Dialog::GlobalHotkeyCapture(_))
                    ) {
                        self.finish_global_capture();
                        self.error = Some(format!(
                            "глобальный захват недоступен: {reason}"
                        ));
                        self.dialog = Some(Dialog::GlobalHotkeys);
                    }
                }
            }
            GlobalHotkeyNotice::Action(action) => {
                self.run_action(action);
            }
            GlobalHotkeyNotice::Capture { key, pressed } => {
                self.handle_global_capture_key(key, pressed);
            }
        }
    }

    fn sync_global_hotkeys(&mut self) {
        if self.settings.hotkeys_global
            && global_hotkeys::wayland_session()
        {
            self.global_hotkeys_state =
                GlobalHotkeysState::Unavailable(
                    global_hotkeys::wayland_unavailable_reason(),
                );
            return;
        }
        self.global_hotkeys.apply(
            self.settings.hotkeys_global,
            &self.settings.hotkeys,
        );
        if !self.settings.hotkeys_global {
            self.global_hotkeys_state = GlobalHotkeysState::Off;
        }
    }

    fn on_notice(&mut self, notice: PlayerNotice) {
        match notice {
            PlayerNotice::Ready(player) => {
                self.error = None;
                player.set_volume(self.settings.volume);
                let gains = self.eq_gains.clone();
                if let Err(error) = player.set_equalizer(gains) {
                    self.error = Some(error.to_string());
                }
                let device = if self.settings.output_device.trim().is_empty() {
                    None
                } else {
                    Some(self.settings.output_device.clone())
                };
                if let Err(error) = player.set_output_device(device) {
                    self.error = Some(error.to_string());
                }
                if let Err(error) = player.set_shuffle(self.settings.shuffle) {
                    self.error = Some(error.to_string());
                }
                let repeat = repeat_mode(self.settings.repeat);
                if let Err(error) = player.set_repeat(repeat) {
                    self.error = Some(error.to_string());
                }
                self.player = Some(player);
                self.apply_queue();
                self.refresh_snapshot();
            }
            PlayerNotice::Failed(error) => {
                self.player = None;
                self.snapshot = None;
                self.error = Some(error.to_string());
            }
            PlayerNotice::Event(event) => {
                if let PlayerEvent::Failed { error } = &event {
                    self.error = Some(error.to_string());
                }
                self.refresh_snapshot();
            }
            PlayerNotice::Playlist(tracks) => {
                self.tracks = tracks;
                self.rebuild_filtered();
                self.reset_cover();
                self.apply_queue();
                self.refresh_snapshot();
            }
            PlayerNotice::PlaylistFailed(reason) => {
                self.error = Some(reason);
            }
        }
    }

    fn apply_queue(&mut self) {
        let Some(player) = &self.player else {
            return;
        };
        if let Err(error) = player.set_queue(self.tracks.clone(), None) {
            self.error = Some(error.to_string());
        }
    }

    fn refresh_snapshot(&mut self) {
        self.snapshot = self.player.as_ref().map(|player| player.snapshot());
        self.position_base_ms = self
            .snapshot
            .as_ref()
            .map(|snapshot| snapshot.position_ms)
            .unwrap_or(0);
        self.position_at = Instant::now();
        self.position_live = self
            .snapshot
            .as_ref()
            .map(|snapshot| snapshot.state == PlayerState::Playing)
            .unwrap_or(false);
    }

    pub fn current_track_index(&self) -> Option<usize> {
        self.snapshot
            .as_ref()
            .and_then(|snapshot| snapshot.track_index)
            .and_then(|index| usize::try_from(index).ok())
            .or(self.selected)
    }

    fn reset_cover(&mut self) {
        self.cover_generation = self.cover_generation.wrapping_add(1);
        self.cover = None;
        self.cover_for_index = None;
        self.cover_loading = None;
        self.cover_render = None;
    }

    fn cover_loaded(
        &mut self,
        index: usize,
        image: Option<CoverImage>,
        generation: u64,
    ) {
        if self.cover_generation != generation
            || self.cover_loading != Some(index)
        {
            return;
        }
        self.cover_loading = None;
        self.cover_for_index = Some(index);
        self.cover = image;
        self.cover_render = None;
    }

    fn maybe_load_cover(&mut self) {
        if !self.settings.show_cover_image {
            return;
        }
        let Some(index) = self.current_track_index() else {
            return;
        };
        if self.cover_for_index == Some(index)
            || self.cover_loading == Some(index)
        {
            return;
        }
        let Some(track) = self.tracks.get(index) else {
            return;
        };
        if !track.is_local {
            return;
        }
        let uri = track.track_url.clone();
        self.cover_generation = self.cover_generation.wrapping_add(1);
        let generation = self.cover_generation;
        self.cover_loading = Some(index);
        let sender = self.sender.clone();
        let spawned = thread::Builder::new()
            .name("musicwifi-cli-cover".to_owned())
            .spawn(move || {
                let image = decode_cover(uri);
                drop(sender.send(
                    LoopEvent::CoverLoaded {
                        index,
                        image,
                        generation,
                    },
                ));
            });
        if let Err(error) = spawned {
            self.cover_loading = None;
            self.cover_for_index = Some(index);
            self.error =
                Some(format!("cover thread failed: {error}"));
        }
    }

    fn handle_input(&mut self, event: Event) {
        match event {
            Event::Key(key) => self.handle_key(key),
            Event::Resize(width, height) => {
                self.frame.resize(width, height);
                self.renderer.invalidate();
            }
            _ => {}
        }
    }

    fn handle_key(&mut self, key: KeyEvent) {
        if key.kind != KeyEventKind::Press {
            return;
        }
        if key.modifiers.contains(KeyModifiers::CONTROL)
            && matches!(key.code, KeyCode::Char('c'))
        {
            self.running = false;
            return;
        }
        if let Some(dialog) = self.dialog {
            self.key_dialog(dialog, key);
            return;
        }
        if self.search_active {
            self.key_search(key);
            return;
        }
        match self.view {
            View::Tracks => self.key_tracks(key),
            View::Equalizer => self.key_equalizer(key),
            View::Devices => self.key_devices(key),
        }
    }

    fn key_tracks(&mut self, key: KeyEvent) {
        if self.global_owns_key(&key) {
            return;
        }
        if let Some(action) =
            keys::action_for(&self.settings.terminal_hotkeys, &key)
        {
            self.run_action(action);
            return;
        }
        if !key.modifiers.is_empty() {
            return;
        }
        match key.code {
            KeyCode::Up => self.move_selection(-1),
            KeyCode::Down => self.move_selection(1),
            KeyCode::PageUp => {
                let step = self.track_page_step();
                self.move_selection(-step);
            }
            KeyCode::PageDown => {
                let step = self.track_page_step();
                self.move_selection(step);
            }
            KeyCode::Home => self.select_first(),
            KeyCode::End => self.select_last(),
            KeyCode::Enter => self.play_selected(),
            KeyCode::Esc => self.running = false,
            KeyCode::Delete => self.open_delete_confirm(),
            KeyCode::F(2) => self.open_settings(),
            KeyCode::Char('/') => {
                self.search_active = true;
            }
            KeyCode::Char(character) => {
                match character.to_ascii_lowercase() {
                    'e' => self.open_equalizer(),
                    'd' => self.open_devices(),
                    'q' => self.running = false,
                    _ => {}
                }
            }
            _ => {}
        }
    }

    fn global_owns_key(&self, key: &KeyEvent) -> bool {
        if !self.settings.hotkeys_global
            || !matches!(
                self.global_hotkeys_state,
                GlobalHotkeysState::Active { .. }
            )
        {
            return false;
        }
        let Some(binding) = keys::global_binding_from_event(key) else {
            return false;
        };
        self.settings
            .hotkeys
            .values()
            .any(|bound| bound == &binding)
    }

    fn run_action(&mut self, action: HotkeyAction) {
        match action {
            HotkeyAction::Shuffle => self.toggle_shuffle(),
            HotkeyAction::Previous => self.previous_track(),
            HotkeyAction::PlayPause => self.play_pause(),
            HotkeyAction::Next => self.next_track(),
            HotkeyAction::Repeat => self.toggle_repeat(),
            HotkeyAction::Rewind => self.seek_by(false),
            HotkeyAction::Forward => self.seek_by(true),
            HotkeyAction::VolumeDown => self.adjust_volume(false),
            HotkeyAction::VolumeUp => self.adjust_volume(true),
        }
    }

    fn key_search(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Esc => {
                self.search_active = false;
                self.search_query.clear();
                self.rebuild_filtered();
            }
            KeyCode::Enter => {
                self.search_active = false;
            }
            KeyCode::Backspace => {
                self.search_query.pop();
                self.rebuild_filtered();
            }
            KeyCode::Char(character) => {
                if key.modifiers.contains(KeyModifiers::CONTROL)
                    || key.modifiers.contains(KeyModifiers::ALT)
                {
                    return;
                }
                self.search_query.push(character);
                self.rebuild_filtered();
            }
            _ => {}
        }
    }

    fn rebuild_filtered(&mut self) {
        if self.search_query.trim().is_empty() {
            self.filtered = (0..self.tracks.len()).collect();
        } else {
            let query = self.search_query.to_lowercase();
            self.filtered = self
                .tracks
                .iter()
                .enumerate()
                .filter(|(_, track)| {
                    track.track_name.to_lowercase().contains(&query)
                })
                .map(|(index, _)| index)
                .collect();
        }
        self.selected = self.filtered.first().copied();
        self.first_visible = 0;
    }

    fn open_delete_confirm(&mut self) {
        let Some(index) = self.selected else {
            self.error = Some("no track selected".to_owned());
            return;
        };
        self.dialog = Some(Dialog::DeleteConfirm(index));
    }

    fn confirm_delete(&mut self, index: usize) {
        self.dialog = None;
        let Some(track) = self.tracks.get(index) else {
            return;
        };
        let path = track.track_url.clone();
        match remove_file(&path) {
            Ok(()) => {
                self.error = None;
            }
            Err(error) => {
                self.error =
                    Some(format!("failed to delete track: {error}"));
            }
        }
    }

    fn key_dialog(&mut self, dialog: Dialog, key: KeyEvent) {
        match dialog {
            Dialog::Settings => self.key_settings(key),
            Dialog::GlobalHotkeys => {
                self.key_global_hotkeys(key);
            }
            Dialog::DeleteConfirm(index) => {
                self.key_delete_confirm(index, key);
            }
            Dialog::HotkeyCapture(action) => {
                self.key_hotkey_capture(action, key);
            }
            Dialog::GlobalHotkeyCapture(action) => {
                self.key_global_hotkey_capture(action, key);
            }
            Dialog::FolderPicker => self.key_folder_picker(key),
        }
    }

    fn key_delete_confirm(&mut self, index: usize, key: KeyEvent) {
        match key.code {
            KeyCode::Char('y') | KeyCode::Char('Y')
            | KeyCode::Enter => self.confirm_delete(index),
            KeyCode::Char('n') | KeyCode::Char('N')
            | KeyCode::Esc => {
                self.dialog = None;
            }
            _ => {}
        }
    }

    fn open_settings(&mut self) {
        self.dialog = Some(Dialog::Settings);
        self.settings_selected = 0;
        self.settings_first = 0;
    }

    fn key_settings(&mut self, key: KeyEvent) {
        let total = SETTINGS_FIXED_ROWS + HotkeyAction::ALL.len();
        match key.code {
            KeyCode::Up => {
                let current = self.settings_selected as isize;
                self.settings_selected =
                    (current - 1).clamp(0, (total - 1) as isize) as usize;
            }
            KeyCode::Down => {
                let current = self.settings_selected as isize;
                self.settings_selected =
                    (current + 1).clamp(0, (total - 1) as isize) as usize;
            }
            KeyCode::PageUp => {
                let step = self.panel_page_step();
                let current = self.settings_selected as isize;
                self.settings_selected =
                    (current - step).clamp(0, (total - 1) as isize) as usize;
            }
            KeyCode::PageDown => {
                let step = self.panel_page_step();
                let current = self.settings_selected as isize;
                self.settings_selected =
                    (current + step).clamp(0, (total - 1) as isize) as usize;
            }
            KeyCode::Home => self.settings_selected = 0,
            KeyCode::End => self.settings_selected = total - 1,
            KeyCode::Esc | KeyCode::F(2) => self.dialog = None,
            KeyCode::Enter => self.activate_setting_row(),
            KeyCode::Delete => self.clear_setting_binding(),
            _ => {}
        }
    }

    fn activate_setting_row(&mut self) {
        if self.settings_selected == SETTINGS_ROW_FOLDER {
            self.open_folder_picker();
            return;
        }
        if self.settings_selected == SETTINGS_ROW_GLOBAL_HOTKEYS {
            self.settings.hotkeys_global =
                !self.settings.hotkeys_global;
            self.save_settings();
            self.sync_global_hotkeys();
            return;
        }
        if self.settings_selected == SETTINGS_ROW_GLOBAL_BINDINGS {
            self.open_global_hotkeys();
            return;
        }
        if self.settings_selected == SETTINGS_ROW_VISUALIZER {
            self.settings.show_visualizer =
                !self.settings.show_visualizer;
            self.save_settings();
            return;
        }
        if self.settings_selected == SETTINGS_ROW_VISUALIZER_RING {
            self.settings.visualizer_ring =
                !self.settings.visualizer_ring;
            self.save_settings();
            return;
        }
        if self.settings_selected == SETTINGS_ROW_COVER {
            self.settings.show_cover_image = !self.settings.show_cover_image;
            self.save_settings();
            return;
        }
        let action_index = self.settings_selected - SETTINGS_FIXED_ROWS;
        if let Some(action) =
            HotkeyAction::ALL.get(action_index).copied()
        {
            self.dialog = Some(Dialog::HotkeyCapture(action));
        }
    }

    fn clear_setting_binding(&mut self) {
        if self.settings_selected < SETTINGS_FIXED_ROWS {
            return;
        }
        let action_index = self.settings_selected - SETTINGS_FIXED_ROWS;
        if let Some(action) =
            HotkeyAction::ALL.get(action_index).copied()
        {
            self.settings.terminal_hotkeys.remove(&action);
            self.save_settings();
        }
    }

    fn track_page_step(&self) -> isize {
        let hint_rows = ui::hint_rows_for(self, self.frame.width());
        ui::track_rows(self, hint_rows) as isize
    }

    fn panel_page_step(&self) -> isize {
        let hint_rows = ui::hint_rows_for(self, self.frame.width());
        let rows = self
            .frame
            .height()
            .saturating_sub(hint_rows)
            .saturating_sub(LIST_TOP + BOTTOM_BORDER);
        rows.max(1) as isize
    }

    fn key_hotkey_capture(
        &mut self,
        action: HotkeyAction,
        key: KeyEvent,
    ) {
        if key.code == KeyCode::Esc && key.modifiers.is_empty() {
            self.dialog = Some(Dialog::Settings);
            return;
        }
        let Some(binding) = keys::binding_from_event(&key) else {
            self.error = Some(format!(
                "hotkey allows at most \
                 {MAX_TERMINAL_COMBO_KEYS} keys"
            ));
            return;
        };
        let bindings = &mut self.settings.terminal_hotkeys;
        bindings.retain(|other, value| {
            *other == action || value != &binding
        });
        bindings.insert(action, binding);
        self.error = None;
        self.save_settings();
        self.dialog = Some(Dialog::Settings);
    }

    fn open_global_hotkeys(&mut self) {
        self.dialog = Some(Dialog::GlobalHotkeys);
        self.global_hotkeys_selected = 0;
        self.global_hotkeys_first = 0;
        self.error = None;
    }

    fn key_global_hotkeys(&mut self, key: KeyEvent) {
        let total = HotkeyAction::ALL.len();
        match key.code {
            KeyCode::Up => {
                let current = self.global_hotkeys_selected as isize;
                self.global_hotkeys_selected = (current - 1)
                    .clamp(0, (total - 1) as isize)
                    as usize;
            }
            KeyCode::Down => {
                let current = self.global_hotkeys_selected as isize;
                self.global_hotkeys_selected = (current + 1)
                    .clamp(0, (total - 1) as isize)
                    as usize;
            }
            KeyCode::PageUp => {
                let step = self.panel_page_step();
                let current = self.global_hotkeys_selected as isize;
                self.global_hotkeys_selected = (current - step)
                    .clamp(0, (total - 1) as isize)
                    as usize;
            }
            KeyCode::PageDown => {
                let step = self.panel_page_step();
                let current = self.global_hotkeys_selected as isize;
                self.global_hotkeys_selected = (current + step)
                    .clamp(0, (total - 1) as isize)
                    as usize;
            }
            KeyCode::Home => {
                self.global_hotkeys_selected = 0;
            }
            KeyCode::End => {
                self.global_hotkeys_selected = total - 1;
            }
            KeyCode::Enter => {
                if let Some(action) = HotkeyAction::ALL
                    .get(self.global_hotkeys_selected)
                    .copied()
                {
                    self.begin_global_capture(action);
                }
            }
            KeyCode::Delete => {
                if let Some(action) = HotkeyAction::ALL
                    .get(self.global_hotkeys_selected)
                    .copied()
                {
                    self.settings.hotkeys.remove(&action);
                    self.save_settings();
                    self.sync_global_hotkeys();
                }
            }
            KeyCode::Esc => {
                self.error = None;
                self.dialog = Some(Dialog::Settings);
            }
            _ => {}
        }
    }

    fn begin_global_capture(&mut self, action: HotkeyAction) {
        if let GlobalHotkeysState::Unavailable(reason) =
            &self.global_hotkeys_state
        {
            self.error = Some(format!(
                "глобальный захват недоступен: {reason}"
            ));
            return;
        }
        self.global_capture_pressed.clear();
        self.global_capture_max.clear();
        self.global_capture_committed = false;
        self.error = None;
        self.dialog = Some(Dialog::GlobalHotkeyCapture(action));
        self.global_hotkeys.start_capture();
    }

    fn key_global_hotkey_capture(
        &mut self,
        _action: HotkeyAction,
        key: KeyEvent,
    ) {
        if key.code == KeyCode::Esc && key.modifiers.is_empty() {
            self.cancel_global_capture();
        }
    }

    fn handle_global_capture_key(
        &mut self,
        key: PhysicalKeyId,
        pressed: bool,
    ) {
        if !matches!(
            self.dialog,
            Some(Dialog::GlobalHotkeyCapture(_))
        ) {
            return;
        }
        if pressed && key.is_escape() {
            self.cancel_global_capture();
            return;
        }
        if self.global_capture_committed {
            return;
        }
        if pressed {
            if !self.global_capture_pressed.insert(key) {
                return;
            }
            if self.global_capture_pressed.len()
                > self.global_capture_max.len()
            {
                self.global_capture_max =
                    self.global_capture_pressed.clone();
            }
            if self.global_capture_max.len() >= MAX_COMBO_KEYS {
                self.commit_global_capture();
            }
        } else {
            self.global_capture_pressed.remove(&key);
            if !self.global_capture_max.is_empty() {
                self.commit_global_capture();
            }
        }
    }

    fn commit_global_capture(&mut self) {
        if self.global_capture_committed {
            return;
        }
        let Some(Dialog::GlobalHotkeyCapture(action)) = self.dialog
        else {
            return;
        };
        self.global_capture_committed = true;
        let keys = self.global_capture_max.clone();
        let Some(binding) = HotkeyBinding::new(keys.into_iter())
        else {
            self.finish_global_capture();
            return;
        };
        let bindings = &mut self.settings.hotkeys;
        bindings.retain(|other, value| {
            *other == action || value != &binding
        });
        bindings.insert(action, binding);
        self.error = None;
        self.save_settings();
        self.finish_global_capture();
        self.sync_global_hotkeys();
        self.dialog = Some(Dialog::GlobalHotkeys);
    }

    fn cancel_global_capture(&mut self) {
        self.finish_global_capture();
        self.error = None;
        self.dialog = Some(Dialog::GlobalHotkeys);
    }

    fn finish_global_capture(&mut self) {
        self.global_hotkeys.stop_capture();
        self.global_capture_pressed.clear();
        self.global_capture_max.clear();
        self.global_capture_committed = false;
    }

    fn open_folder_picker(&mut self) {
        let current = if self.settings.folder_address.trim().is_empty()
        {
            var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("/"))
        } else {
            PathBuf::from(self.settings.folder_address.trim())
        };
        self.dialog = Some(Dialog::FolderPicker);
        self.folder_path = current;
        self.folder_entries.clear();
        self.folder_selected = 0;
        self.folder_first = 0;
        self.error = None;
        self.request_folder_list();
    }

    fn request_folder_list(&mut self) {
        self.folder_loading = true;
        let path = self.folder_path.clone();
        let sender = self.sender.clone();
        let spawned = thread::Builder::new()
            .name("musicwifi-cli-folder".to_owned())
            .spawn(move || {
                let result = list_folders(&path);
                drop(sender.send(LoopEvent::FolderListed {
                    path,
                    result,
                }));
            });
        if let Err(error) = spawned {
            self.folder_loading = false;
            self.error =
                Some(format!("folder thread failed: {error}"));
        }
    }

    fn folder_listed(
        &mut self,
        path: PathBuf,
        result: Result<Vec<PathBuf>, String>,
    ) {
        if path != self.folder_path
            || self.dialog != Some(Dialog::FolderPicker)
        {
            return;
        }
        self.folder_loading = false;
        match result {
            Ok(entries) => {
                self.folder_entries = entries;
                self.folder_selected = 0;
                self.folder_first = 0;
            }
            Err(error) => {
                self.folder_entries.clear();
                self.error = Some(error);
            }
        }
    }

    fn folder_total_rows(&self) -> usize {
        let parent =
            usize::from(self.folder_path.parent().is_some());
        self.folder_entries.len() + parent
    }

    fn key_folder_picker(&mut self, key: KeyEvent) {
        let total = self.folder_total_rows();
        match key.code {
            KeyCode::Up => {
                let current = self.folder_selected as isize;
                self.folder_selected =
                    (current - 1).clamp(0, (total.max(1) - 1) as isize)
                        as usize;
            }
            KeyCode::Down => {
                let current = self.folder_selected as isize;
                self.folder_selected =
                    (current + 1).clamp(0, (total.max(1) - 1) as isize)
                        as usize;
            }
            KeyCode::PageUp => {
                let step = self.panel_page_step();
                let current = self.folder_selected as isize;
                self.folder_selected = (current - step)
                    .clamp(0, (total.max(1) - 1) as isize)
                    as usize;
            }
            KeyCode::PageDown => {
                let step = self.panel_page_step();
                let current = self.folder_selected as isize;
                self.folder_selected = (current + step)
                    .clamp(0, (total.max(1) - 1) as isize)
                    as usize;
            }
            KeyCode::Home => self.folder_selected = 0,
            KeyCode::End => {
                self.folder_selected = total.saturating_sub(1);
            }
            KeyCode::Enter => self.enter_folder_row(),
            KeyCode::Esc => {
                self.error = None;
                self.dialog = Some(Dialog::Settings);
            }
            KeyCode::Char('a') | KeyCode::Char('A') => {
                self.apply_folder();
            }
            KeyCode::Char('r') | KeyCode::Char('R') => {
                self.request_folder_list();
            }
            _ => {}
        }
    }

    fn enter_folder_row(&mut self) {
        let parent_exists = self.folder_path.parent().is_some();
        if parent_exists && self.folder_selected == 0 {
            if let Some(parent) = self.folder_path.parent() {
                let parent = parent.to_path_buf();
                self.navigate_folder(parent);
            }
            return;
        }
        let offset = usize::from(parent_exists);
        let index = self.folder_selected.saturating_sub(offset);
        if let Some(path) = self.folder_entries.get(index).cloned() {
            self.navigate_folder(path);
        }
    }

    fn navigate_folder(&mut self, path: PathBuf) {
        self.folder_path = path;
        self.folder_entries.clear();
        self.folder_selected = 0;
        self.folder_first = 0;
        self.error = None;
        self.request_folder_list();
    }

    fn apply_folder(&mut self) {
        let folder = self.folder_path.to_string_lossy().to_string();
        self.settings.folder_address = folder.clone();
        self.save_settings();
        self.playback.set_folder(folder);
        self.tracks.clear();
        self.filtered.clear();
        self.selected = None;
        self.first_visible = 0;
        self.reset_cover();
        self.bands.clear();
        if let Some(player) = &self.player {
            if let Err(error) = player.set_queue(Vec::new(), None) {
                self.error = Some(error.to_string());
            }
        }
        self.dialog = Some(Dialog::Settings);
    }

    fn key_equalizer(&mut self, key: KeyEvent) {
        if key.modifiers.contains(KeyModifiers::CONTROL)
            || key.modifiers.contains(KeyModifiers::ALT)
        {
            return;
        }
        match key.code {
            KeyCode::Up => self.move_eq(-1),
            KeyCode::Down => self.move_eq(1),
            KeyCode::Left => self.adjust_eq(-EQ_STEP_DB),
            KeyCode::Right => self.adjust_eq(EQ_STEP_DB),
            KeyCode::Esc => self.view = View::Tracks,
            KeyCode::Char('0') => self.reset_equalizer(),
            KeyCode::Char(character) => {
                match character.to_ascii_lowercase() {
                    'e' => self.view = View::Tracks,
                    'q' => self.running = false,
                    _ => {}
                }
            }
            _ => {}
        }
    }

    fn key_devices(&mut self, key: KeyEvent) {
        if key.modifiers.contains(KeyModifiers::CONTROL)
            || key.modifiers.contains(KeyModifiers::ALT)
        {
            return;
        }
        match key.code {
            KeyCode::Up => self.move_device(-1),
            KeyCode::Down => self.move_device(1),
            KeyCode::Enter => self.apply_device_selection(),
            KeyCode::Esc => self.view = View::Tracks,
            KeyCode::Char(character) => {
                match character.to_ascii_lowercase() {
                    'd' => self.view = View::Tracks,
                    'r' => self.refresh_devices(),
                    'q' => self.running = false,
                    _ => {}
                }
            }
            _ => {}
        }
    }

    fn move_selection(&mut self, delta: isize) {
        if self.filtered.is_empty() {
            self.selected = None;
            return;
        }
        let position = self
            .selected
            .and_then(|index| {
                self.filtered.iter().position(|item| *item == index)
            })
            .unwrap_or(0) as isize;
        let last = (self.filtered.len() - 1) as isize;
        let next = (position + delta).clamp(0, last) as usize;
        self.selected = self.filtered.get(next).copied();
    }

    fn select_first(&mut self) {
        self.selected = self.filtered.first().copied();
    }

    fn select_last(&mut self) {
        self.selected = self.filtered.last().copied();
    }

    fn play_selected(&mut self) {
        let Some(index) = self.selected else {
            return;
        };
        let index = match u32::try_from(index) {
            Ok(index) => index,
            Err(_) => {
                self.error = Some("track index is too large".to_owned());
                return;
            }
        };
        let Some(player) = &self.player else {
            self.error = Some("player is not ready".to_owned());
            return;
        };
        if let Err(error) = player.play_track(index) {
            self.error = Some(error.to_string());
        }
        self.refresh_snapshot();
    }

    fn play_pause(&mut self) {
        let Some(player) = &self.player else {
            self.error = Some("player is not ready".to_owned());
            return;
        };
        let playing = self
            .snapshot
            .as_ref()
            .map(|snapshot| snapshot.state == PlayerState::Playing)
            .unwrap_or(false);
        let result = if playing {
            player.pause()
        } else {
            player.play()
        };
        if let Err(error) = result {
            self.error = Some(error.to_string());
        }
        self.refresh_snapshot();
    }

    fn next_track(&mut self) {
        let Some(player) = &self.player else {
            return;
        };
        if let Err(error) = player.next() {
            self.error = Some(error.to_string());
        }
        self.refresh_snapshot();
    }

    fn previous_track(&mut self) {
        let Some(player) = &self.player else {
            return;
        };
        if let Err(error) = player.previous() {
            self.error = Some(error.to_string());
        }
        self.refresh_snapshot();
    }

    fn seek_by(&mut self, forward: bool) {
        let Some(player) = &self.player else {
            return;
        };
        let current = self.position_ms();
        let target = if forward {
            current.saturating_add(SEEK_STEP_MS)
        } else {
            current.saturating_sub(SEEK_STEP_MS)
        };
        let target = match self.snapshot.as_ref().and_then(|s| s.duration_ms) {
            Some(duration) => target.min(duration),
            None => target,
        };
        if let Err(error) = player.seek(target) {
            self.error = Some(error.to_string());
        }
        self.refresh_snapshot();
    }

    fn adjust_volume(&mut self, up: bool) {
        let delta = if up { VOLUME_STEP } else { -VOLUME_STEP };
        let value = (self.settings.volume + delta)
            .clamp(MIN_VOLUME, MAX_VOLUME);
        self.settings.volume = value;
        if let Some(player) = &self.player {
            player.set_volume(value);
        }
        self.save_settings();
    }

    fn toggle_shuffle(&mut self) {
        self.settings.shuffle = !self.settings.shuffle;
        if let Some(player) = &self.player {
            if let Err(error) = player.set_shuffle(self.settings.shuffle) {
                self.error = Some(error.to_string());
            }
        }
        self.save_settings();
    }

    fn toggle_repeat(&mut self) {
        self.settings.repeat = !self.settings.repeat;
        if let Some(player) = &self.player {
            let repeat = repeat_mode(self.settings.repeat);
            if let Err(error) = player.set_repeat(repeat) {
                self.error = Some(error.to_string());
            }
        }
        self.save_settings();
    }

    fn open_equalizer(&mut self) {
        self.view = View::Equalizer;
        self.eq_selected = 0;
        self.eq_first = 0;
    }

    fn move_eq(&mut self, delta: isize) {
        if self.eq_gains.is_empty() {
            return;
        }
        let last = (self.eq_gains.len() - 1) as isize;
        let current = self.eq_selected as isize;
        self.eq_selected = (current + delta).clamp(0, last) as usize;
    }

    fn adjust_eq(&mut self, delta: f32) {
        let max_db = self.eq_max_db;
        let Some(gain) = self.eq_gains.get_mut(self.eq_selected) else {
            return;
        };
        *gain = (*gain + delta).clamp(-max_db, max_db);
        self.apply_equalizer();
    }

    fn reset_equalizer(&mut self) {
        self.eq_gains.fill(EQ_NEUTRAL_DB);
        self.apply_equalizer();
    }

    fn apply_equalizer(&mut self) {
        self.settings.equalizer = self.eq_gains.clone();
        self.save_settings();
        if let Some(player) = &self.player {
            if let Err(error) = player.set_equalizer(self.eq_gains.clone()) {
                self.error = Some(error.to_string());
            }
        }
    }

    fn open_devices(&mut self) {
        self.view = View::Devices;
        self.devices_selected = 0;
        self.devices_first = 0;
        self.refresh_devices();
    }

    fn move_device(&mut self, delta: isize) {
        let total = self.devices.len().saturating_add(1);
        let last = (total - 1) as isize;
        let current = self.devices_selected as isize;
        self.devices_selected = (current + delta).clamp(0, last) as usize;
    }

    fn refresh_devices(&mut self) {
        self.devices_loading = true;
        let sender = self.sender.clone();
        let spawned = thread::Builder::new()
            .name("musicwifi-cli-devices".to_owned())
            .spawn(move || {
                let result = output_devices()
                    .map_err(|error| error.to_string());
                drop(sender.send(LoopEvent::Devices(result)));
            });
        if let Err(error) = spawned {
            self.devices_loading = false;
            self.error = Some(format!("device thread failed: {error}"));
        }
    }

    fn devices_loaded(&mut self, result: Result<Vec<String>, String>) {
        self.devices_loading = false;
        match result {
            Ok(devices) => {
                self.devices = devices;
                self.select_current_device();
            }
            Err(error) => {
                self.error = Some(error);
            }
        }
    }

    fn select_current_device(&mut self) {
        let selected = if self.settings.output_device.trim().is_empty() {
            0
        } else {
            self.devices
                .iter()
                .position(|device| device == &self.settings.output_device)
                .map(|index| index + 1)
                .unwrap_or(0)
        };
        self.devices_selected = selected.min(self.devices.len());
        self.devices_first = 0;
    }

    fn apply_device_selection(&mut self) {
        let index = self.devices_selected;
        let name = if index == 0 {
            String::new()
        } else {
            match self.devices.get(index - 1) {
                Some(name) => name.clone(),
                None => return,
            }
        };
        self.apply_device(name);
    }

    fn apply_device(&mut self, name: String) {
        self.settings.output_device = name.clone();
        let device = if name.trim().is_empty() {
            None
        } else {
            Some(name)
        };
        if let Some(player) = &self.player {
            if let Err(error) = player.set_output_device(device) {
                self.error = Some(error.to_string());
            }
        } else {
            self.error = Some("player is not ready".to_owned());
        }
        self.save_settings();
    }

    fn save_settings(&mut self) {
        if let Err(error) = settings::save(&self.settings) {
            self.error = Some(error.to_string());
        }
    }
}

fn list_folders(path: &Path) -> Result<Vec<PathBuf>, String> {
    let mut dirs = Vec::new();
    let entries = read_dir(path).map_err(|error| error.to_string())?;
    for entry in entries {
        let entry = entry.map_err(|error| error.to_string())?;
        let entry_path = entry.path();
        if !entry_path.is_dir() {
            continue;
        }
        let name = entry_path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("");
        if !name.starts_with('.') {
            dirs.push(entry_path);
        }
    }
    dirs.sort();
    Ok(dirs)
}

fn repeat_mode(on: bool) -> RepeatMode {
    if on {
        RepeatMode::One
    } else {
        RepeatMode::Off
    }
}
