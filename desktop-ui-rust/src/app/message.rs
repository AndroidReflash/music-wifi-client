use std::path::PathBuf;
use std::sync::Arc;

use desktop_core::network::NetworkNotice;
use desktop_core::player::{CoverImage, PlayerNotice};
use desktop_core::settings::{
    HotkeyAction, HotkeyBinding, PhysicalKeyId,
};
use player_core::{Player, PlayerError, PlayerEvent, TrackData};

use crate::platform::hotkeys::GlobalHotkeyNotice;

pub enum Message {
    PlayerReady(Arc<Player>),
    PlayerFailed(PlayerError),
    PlayerEvent(PlayerEvent),
    Bands(Vec<f64>),
    Playlist(Vec<TrackData>),
    PlaylistFailed(String),
    Tick,
    KeyPressed {
        key: PhysicalKeyId,
        repeat: bool,
    },
    KeyReleased(PhysicalKeyId),
    WindowUnfocused,
    SearchToggled,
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
    EqualizerBandReleased,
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
