#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum HotkeyAction {
    Shuffle,
    Previous,
    PlayPause,
    Next,
    Repeat,
    Rewind,
    Forward,
    VolumeDown,
    VolumeUp,
}

impl HotkeyAction {
    pub const ALL: [Self; 9] = [
        Self::Shuffle,
        Self::Previous,
        Self::PlayPause,
        Self::Next,
        Self::Repeat,
        Self::Rewind,
        Self::Forward,
        Self::VolumeDown,
        Self::VolumeUp,
    ];

    pub fn repeats(self) -> bool {
        matches!(
            self,
            Self::Rewind
                | Self::Forward
                | Self::VolumeDown
                | Self::VolumeUp
        )
    }
}
