#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TerminalKey {
    Ctrl,
    Alt,
    Shift,
    Super,
    Hyper,
    Meta,
    Backspace,
    Enter,
    Tab,
    BackTab,
    Insert,
    Delete,
    Home,
    End,
    PageUp,
    PageDown,
    Up,
    Down,
    Left,
    Right,
    Esc,
    Space,
    CapsLock,
    ScrollLock,
    NumLock,
    PrintScreen,
    Pause,
    Menu,
    KeypadBegin,
    IsoLevel3Shift,
    IsoLevel5Shift,
    F(u8),
    Char(char),
    Null,
    MediaPlay,
    MediaPause,
    MediaPlayPause,
    MediaReverse,
    MediaStop,
    MediaFastForward,
    MediaRewind,
    MediaTrackNext,
    MediaTrackPrevious,
    MediaRecord,
    MediaLowerVolume,
    MediaRaiseVolume,
    MediaMuteVolume,
}

pub fn parse_key(value: &str) -> Option<TerminalKey> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return None;
    }
    let lower = trimmed.to_ascii_lowercase();
    let named = match lower.as_str() {
        "ctrl" | "control" => Some(TerminalKey::Ctrl),
        "alt" => Some(TerminalKey::Alt),
        "shift" => Some(TerminalKey::Shift),
        "super" | "command" | "windows" => Some(TerminalKey::Super),
        "hyper" => Some(TerminalKey::Hyper),
        "meta" => Some(TerminalKey::Meta),
        "backspace" => Some(TerminalKey::Backspace),
        "enter" => Some(TerminalKey::Enter),
        "tab" => Some(TerminalKey::Tab),
        "backtab" => Some(TerminalKey::BackTab),
        "insert" => Some(TerminalKey::Insert),
        "delete" => Some(TerminalKey::Delete),
        "home" => Some(TerminalKey::Home),
        "end" => Some(TerminalKey::End),
        "pageup" => Some(TerminalKey::PageUp),
        "pagedown" => Some(TerminalKey::PageDown),
        "up" => Some(TerminalKey::Up),
        "down" => Some(TerminalKey::Down),
        "left" => Some(TerminalKey::Left),
        "right" => Some(TerminalKey::Right),
        "esc" => Some(TerminalKey::Esc),
        "space" => Some(TerminalKey::Space),
        "capslock" => Some(TerminalKey::CapsLock),
        "scrolllock" => Some(TerminalKey::ScrollLock),
        "numlock" => Some(TerminalKey::NumLock),
        "printscreen" => Some(TerminalKey::PrintScreen),
        "pause" => Some(TerminalKey::Pause),
        "menu" => Some(TerminalKey::Menu),
        "keypadbegin" => Some(TerminalKey::KeypadBegin),
        "isolevel3shift" => Some(TerminalKey::IsoLevel3Shift),
        "isolevel5shift" => Some(TerminalKey::IsoLevel5Shift),
        "null" => Some(TerminalKey::Null),
        "mediaplay" => Some(TerminalKey::MediaPlay),
        "mediapause" => Some(TerminalKey::MediaPause),
        "mediaplaypause" => Some(TerminalKey::MediaPlayPause),
        "mediareverse" => Some(TerminalKey::MediaReverse),
        "mediastop" => Some(TerminalKey::MediaStop),
        "mediafastforward" => Some(TerminalKey::MediaFastForward),
        "mediarewind" => Some(TerminalKey::MediaRewind),
        "mediatracknext" => Some(TerminalKey::MediaTrackNext),
        "mediatrackprevious" => {
            Some(TerminalKey::MediaTrackPrevious)
        }
        "mediarecord" => Some(TerminalKey::MediaRecord),
        "medialowervolume" => Some(TerminalKey::MediaLowerVolume),
        "mediaraisevolume" => Some(TerminalKey::MediaRaiseVolume),
        "mediamutevolume" => Some(TerminalKey::MediaMuteVolume),
        "plus" => Some(TerminalKey::Char('+')),
        "minus" => Some(TerminalKey::Char('-')),
        _ => None,
    };
    if let Some(key) = named {
        return Some(key);
    }
    if let Some(rest) = lower.strip_prefix('f') {
        if let Ok(number) = rest.parse::<u8>() {
            return Some(TerminalKey::F(number));
        }
    }
    let mut chars = trimmed.chars();
    let character = chars.next()?;
    if chars.next().is_some() {
        return None;
    }
    Some(TerminalKey::Char(character))
}

pub fn key_display_name(key: &TerminalKey) -> String {
    match key {
        TerminalKey::Ctrl => "Ctrl".to_owned(),
        TerminalKey::Alt => "Alt".to_owned(),
        TerminalKey::Shift => "Shift".to_owned(),
        TerminalKey::Super => "Super".to_owned(),
        TerminalKey::Hyper => "Hyper".to_owned(),
        TerminalKey::Meta => "Meta".to_owned(),
        TerminalKey::Backspace => "Backspace".to_owned(),
        TerminalKey::Enter => "Enter".to_owned(),
        TerminalKey::Tab => "Tab".to_owned(),
        TerminalKey::BackTab => "BackTab".to_owned(),
        TerminalKey::Insert => "Insert".to_owned(),
        TerminalKey::Delete => "Delete".to_owned(),
        TerminalKey::Home => "Home".to_owned(),
        TerminalKey::End => "End".to_owned(),
        TerminalKey::PageUp => "PageUp".to_owned(),
        TerminalKey::PageDown => "PageDown".to_owned(),
        TerminalKey::Up => "Up".to_owned(),
        TerminalKey::Down => "Down".to_owned(),
        TerminalKey::Left => "Left".to_owned(),
        TerminalKey::Right => "Right".to_owned(),
        TerminalKey::Esc => "Esc".to_owned(),
        TerminalKey::Space => "Space".to_owned(),
        TerminalKey::CapsLock => "CapsLock".to_owned(),
        TerminalKey::ScrollLock => "ScrollLock".to_owned(),
        TerminalKey::NumLock => "NumLock".to_owned(),
        TerminalKey::PrintScreen => "PrintScreen".to_owned(),
        TerminalKey::Pause => "Pause".to_owned(),
        TerminalKey::Menu => "Menu".to_owned(),
        TerminalKey::KeypadBegin => "KeypadBegin".to_owned(),
        TerminalKey::IsoLevel3Shift => "IsoLevel3Shift".to_owned(),
        TerminalKey::IsoLevel5Shift => "IsoLevel5Shift".to_owned(),
        TerminalKey::F(number) => format!("F{number}"),
        TerminalKey::Char(' ') => "Space".to_owned(),
        TerminalKey::Char('+') => "Plus".to_owned(),
        TerminalKey::Char('-') => "Minus".to_owned(),
        TerminalKey::Char(character) => character.to_string(),
        TerminalKey::Null => "Null".to_owned(),
        TerminalKey::MediaPlay => "MediaPlay".to_owned(),
        TerminalKey::MediaPause => "MediaPause".to_owned(),
        TerminalKey::MediaPlayPause => "MediaPlayPause".to_owned(),
        TerminalKey::MediaReverse => "MediaReverse".to_owned(),
        TerminalKey::MediaStop => "MediaStop".to_owned(),
        TerminalKey::MediaFastForward => {
            "MediaFastForward".to_owned()
        }
        TerminalKey::MediaRewind => "MediaRewind".to_owned(),
        TerminalKey::MediaTrackNext => "MediaTrackNext".to_owned(),
        TerminalKey::MediaTrackPrevious => {
            "MediaTrackPrevious".to_owned()
        }
        TerminalKey::MediaRecord => "MediaRecord".to_owned(),
        TerminalKey::MediaLowerVolume => {
            "MediaLowerVolume".to_owned()
        }
        TerminalKey::MediaRaiseVolume => {
            "MediaRaiseVolume".to_owned()
        }
        TerminalKey::MediaMuteVolume => {
            "MediaMuteVolume".to_owned()
        }
    }
}
