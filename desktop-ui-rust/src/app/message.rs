use std::path::PathBuf;
use std::sync::Arc;

use player_core::{Player, PlayerError, PlayerEvent, TrackData};

use crate::platform::hotkeys::GlobalHotkeyNotice;
use crate::repository::NetworkNotice;
use crate::settings::{HotkeyAction, HotkeyBinding};

use super::player::PlayerNotice;
use super::CoverImage;

pub enum Message {
    PlayerReady(Arc<Player>),
    PlayerFailed(PlayerError),
    PlayerEvent(PlayerEvent),
    Bands(Vec<f64>),
    Playlist(Vec<TrackData>),
    PlaylistFailed(String),
    Tick,
    KeyPressed {
        key: crate::settings::PhysicalKeyId,
        repeat: bool,
    },
    KeyReleased(crate::settings::PhysicalKeyId),
    WindowUnfocused,
    SearchToggled,
    SearchQueryChanged(String),
    TrackPressed(usize),
    DeleteTrackOpen(usize),
    DeleteTrackConfirm,
    DeleteTrackCancel,
    TitlePressed,
    PlayPausePressed,
    PreviousPressed,
    NextPressed,
    ShufflePressed,
    RepeatPressed,
    SeekChanged(f32),
    SeekReleased,
    MenuPressed,
    EqualizerPressed,
    DialogDismiss,
    ColorPickerOpen,
    ColorPickerCancel,
    ColorPickerApply,
    ColorPickerSvChanged(f32, f32),
    ColorPickerHueChanged(f32),
    ColorPickerDragEnd,

    IpInputChanged(String),
    SwitchLocalToggled,
    ApplyServerPressed,
    ShowVisualizerToggled(bool),
    ShowCoverToggled(bool),
    ShowCoverImageToggled(bool),
    VisualizerRingToggled(bool),
    CoverSmallToggled(bool),
    AutoplayToggled(bool),

    CoverLoaded {
        index: usize,
        image: Option<CoverImage>,
    },

    SoundRefreshRequested,
    OutputDevicesLoaded(Result<Vec<String>, String>),
    OutputDevicePicked(String),
    OutputDeviceApplied(Result<(), String>),
    VolumeChanged(f32),
    VolumeReleased,

    EqualizerBandChanged(usize, f32),
    EqualizerBandReleased(usize),
    EqualizerResetPressed,

    FolderPickerOpen,
    FolderPickerUp,
    FolderPickerEnter(PathBuf),
    FolderPickerLoaded {
        path: PathBuf,
        entries: Result<Vec<PathBuf>, String>,
    },
    FolderPickerApply,

    HotkeyCaptureOpen(HotkeyAction),
    HotkeyCaptured(Option<HotkeyBinding>),
    HotkeyGlobalToggled(bool),

    GlobalHotkey(GlobalHotkeyNotice),
    Network(NetworkNotice),
}

impl From<PlayerNotice> for Message {
    fn from(notice: PlayerNotice) -> Self {
        match notice {
            PlayerNotice::Ready(player) => Self::PlayerReady(player),
            PlayerNotice::Failed(error) => Self::PlayerFailed(error),
            PlayerNotice::Event(event) => Self::PlayerEvent(event),
            PlayerNotice::Playlist(tracks) => Self::Playlist(tracks),
            PlayerNotice::PlaylistFailed(reason) => Self::PlaylistFailed(reason),
        }
    }
}
