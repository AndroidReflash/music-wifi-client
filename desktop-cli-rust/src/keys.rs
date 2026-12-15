use std::collections::BTreeMap;
use std::collections::BTreeSet;

use crossterm::event::{
    KeyCode, KeyEvent, KeyModifiers, MediaKeyCode, ModifierKeyCode,
};
use desktop_core::settings::{
    make_binding, single_binding, HotkeyAction, HotkeyBinding,
    TerminalHotkeyBinding, TerminalKey,
};

pub fn single_binding_from_event(
    key: &KeyEvent,
) -> Option<TerminalHotkeyBinding> {
    if key.modifiers.contains(KeyModifiers::CONTROL)
        || key.modifiers.contains(KeyModifiers::ALT)
        || key.modifiers.contains(KeyModifiers::SUPER)
        || key.modifiers.contains(KeyModifiers::HYPER)
        || key.modifiers.contains(KeyModifiers::META)
    {
        return None;
    }
    let token = terminal_key_from_code(key.code)?;
    if is_modifier_key(&token) {
        return None;
    }
    Some(single_binding(token))
}

pub fn binding_from_event(
    key: &KeyEvent,
) -> Option<TerminalHotkeyBinding> {
    let mut keys = BTreeSet::new();
    for (modifier, terminal_key) in [
        (KeyModifiers::CONTROL, TerminalKey::Ctrl),
        (KeyModifiers::ALT, TerminalKey::Alt),
        (KeyModifiers::SHIFT, TerminalKey::Shift),
        (KeyModifiers::SUPER, TerminalKey::Super),
        (KeyModifiers::HYPER, TerminalKey::Hyper),
        (KeyModifiers::META, TerminalKey::Meta),
    ] {
        if key.modifiers.contains(modifier) {
            keys.insert(terminal_key);
        }
    }
    let token = terminal_key_from_code(key.code)?;
    keys.insert(token);
    make_binding(keys)
}

fn terminal_key_from_code(code: KeyCode) -> Option<TerminalKey> {
    let token = match code {
        KeyCode::Backspace => TerminalKey::Backspace,
        KeyCode::Enter => TerminalKey::Enter,
        KeyCode::Left => TerminalKey::Left,
        KeyCode::Right => TerminalKey::Right,
        KeyCode::Up => TerminalKey::Up,
        KeyCode::Down => TerminalKey::Down,
        KeyCode::Home => TerminalKey::Home,
        KeyCode::End => TerminalKey::End,
        KeyCode::PageUp => TerminalKey::PageUp,
        KeyCode::PageDown => TerminalKey::PageDown,
        KeyCode::Tab => TerminalKey::Tab,
        KeyCode::BackTab => TerminalKey::BackTab,
        KeyCode::Delete => TerminalKey::Delete,
        KeyCode::Insert => TerminalKey::Insert,
        KeyCode::F(number) => TerminalKey::F(number),
        KeyCode::Char(' ') => TerminalKey::Space,
        KeyCode::Char(character) => TerminalKey::Char(character),
        KeyCode::Null => TerminalKey::Null,
        KeyCode::Esc => TerminalKey::Esc,
        KeyCode::CapsLock => TerminalKey::CapsLock,
        KeyCode::ScrollLock => TerminalKey::ScrollLock,
        KeyCode::NumLock => TerminalKey::NumLock,
        KeyCode::PrintScreen => TerminalKey::PrintScreen,
        KeyCode::Pause => TerminalKey::Pause,
        KeyCode::Menu => TerminalKey::Menu,
        KeyCode::KeypadBegin => TerminalKey::KeypadBegin,
        KeyCode::Media(media) => media_key(media),
        KeyCode::Modifier(modifier) => modifier_key(modifier),
    };
    Some(token)
}

fn is_modifier_key(key: &TerminalKey) -> bool {
    matches!(
        key,
        TerminalKey::Ctrl
            | TerminalKey::Alt
            | TerminalKey::Shift
            | TerminalKey::Super
            | TerminalKey::Hyper
            | TerminalKey::Meta
            | TerminalKey::IsoLevel3Shift
            | TerminalKey::IsoLevel5Shift
    )
}

pub fn global_binding_from_event(
    key: &KeyEvent,
) -> Option<HotkeyBinding> {
    if key.modifiers.contains(KeyModifiers::HYPER)
        || key.modifiers.contains(KeyModifiers::META)
    {
        return None;
    }
    let mut tokens = BTreeSet::new();
    for (modifier, token) in [
        (KeyModifiers::CONTROL, "ControlLeft"),
        (KeyModifiers::ALT, "AltLeft"),
        (KeyModifiers::SHIFT, "ShiftLeft"),
        (KeyModifiers::SUPER, "SuperLeft"),
    ] {
        if key.modifiers.contains(modifier) {
            tokens.insert(format!("code:{token}"));
        }
    }
    let shift_required = key.code == KeyCode::BackTab
        || matches!(
            key.code,
            KeyCode::Char(character)
                if global_char_needs_shift(character)
        );
    if shift_required {
        tokens.insert("code:ShiftLeft".to_owned());
    }
    let token = global_key_token(key.code)?;
    tokens.insert(format!("code:{token}"));
    let combination = tokens.into_iter().collect::<Vec<_>>().join("+");
    combination.parse::<HotkeyBinding>().ok()
}

fn global_key_token(code: KeyCode) -> Option<String> {
    let token = match code {
        KeyCode::Backspace => "Backspace".to_owned(),
        KeyCode::Enter => "Enter".to_owned(),
        KeyCode::Left => "ArrowLeft".to_owned(),
        KeyCode::Right => "ArrowRight".to_owned(),
        KeyCode::Up => "ArrowUp".to_owned(),
        KeyCode::Down => "ArrowDown".to_owned(),
        KeyCode::Home => "Home".to_owned(),
        KeyCode::End => "End".to_owned(),
        KeyCode::PageUp => "PageUp".to_owned(),
        KeyCode::PageDown => "PageDown".to_owned(),
        KeyCode::Tab | KeyCode::BackTab => "Tab".to_owned(),
        KeyCode::Delete => "Delete".to_owned(),
        KeyCode::Insert => "Insert".to_owned(),
        KeyCode::F(number) if (1..=24).contains(&number) => {
            format!("F{number}")
        }
        KeyCode::F(_) => return None,
        KeyCode::Char(character) => {
            global_char_token(character)?
        }
        KeyCode::Null | KeyCode::Esc => return None,
        KeyCode::CapsLock => "CapsLock".to_owned(),
        KeyCode::ScrollLock => "ScrollLock".to_owned(),
        KeyCode::NumLock => "NumLock".to_owned(),
        KeyCode::PrintScreen => "PrintScreen".to_owned(),
        KeyCode::Pause => "Pause".to_owned(),
        KeyCode::Menu => "ContextMenu".to_owned(),
        KeyCode::KeypadBegin => return None,
        KeyCode::Media(media) => global_media_token(media)?,
        KeyCode::Modifier(modifier) => {
            global_modifier_token(modifier)?
        }
    };
    Some(token)
}

fn global_char_needs_shift(character: char) -> bool {
    character.is_ascii_uppercase()
        || matches!(
            character,
            '~' | '!'
                | '@'
                | '#'
                | '$'
                | '%'
                | '^'
                | '&'
                | '*'
                | '('
                | ')'
                | '_'
                | '+'
                | '{'
                | '}'
                | '|'
                | ':'
                | '"'
                | '<'
                | '>'
                | '?'
        )
}

fn global_char_token(character: char) -> Option<String> {
    if character.is_ascii_alphabetic() {
        return Some(format!(
            "Key{}",
            character.to_ascii_uppercase(),
        ));
    }
    if character.is_ascii_digit() {
        return Some(format!("Digit{character}"));
    }
    let token = match character {
        ' ' => "Space",
        '`' | '~' => "Backquote",
        '\\' | '|' => "Backslash",
        '[' | '{' => "BracketLeft",
        ']' | '}' => "BracketRight",
        ',' | '<' => "Comma",
        '=' | '+' => "Equal",
        '-' | '_' => "Minus",
        '.' | '>' => "Period",
        '\'' | '"' => "Quote",
        ';' | ':' => "Semicolon",
        '/' | '?' => "Slash",
        ')' => "Digit0",
        '!' => "Digit1",
        '@' => "Digit2",
        '#' => "Digit3",
        '$' => "Digit4",
        '%' => "Digit5",
        '^' => "Digit6",
        '&' => "Digit7",
        '*' => "Digit8",
        '(' => "Digit9",
        _ => return None,
    };
    Some(token.to_owned())
}

fn global_media_token(media: MediaKeyCode) -> Option<String> {
    let token = match media {
        MediaKeyCode::PlayPause => "MediaPlayPause",
        MediaKeyCode::Stop => "MediaStop",
        MediaKeyCode::TrackNext => "MediaTrackNext",
        MediaKeyCode::TrackPrevious => "MediaTrackPrevious",
        MediaKeyCode::RaiseVolume => "AudioVolumeUp",
        MediaKeyCode::LowerVolume => "AudioVolumeDown",
        MediaKeyCode::MuteVolume => "AudioVolumeMute",
        _ => return None,
    };
    Some(token.to_owned())
}

fn global_modifier_token(
    modifier: ModifierKeyCode,
) -> Option<String> {
    let token = match modifier {
        ModifierKeyCode::LeftShift => "ShiftLeft",
        ModifierKeyCode::RightShift => "ShiftRight",
        ModifierKeyCode::LeftControl => "ControlLeft",
        ModifierKeyCode::RightControl => "ControlRight",
        ModifierKeyCode::LeftAlt => "AltLeft",
        ModifierKeyCode::RightAlt => "AltRight",
        ModifierKeyCode::LeftSuper => "SuperLeft",
        ModifierKeyCode::RightSuper => "SuperRight",
        _ => return None,
    };
    Some(token.to_owned())
}

pub fn action_for(
    bindings: &BTreeMap<HotkeyAction, TerminalHotkeyBinding>,
    key: &KeyEvent,
) -> Option<HotkeyAction> {
    let binding = binding_from_event(key)?;
    bindings.iter().find_map(|(action, value)| {
        if value == &binding {
            Some(*action)
        } else {
            None
        }
    })
}

fn media_key(media: MediaKeyCode) -> TerminalKey {
    match media {
        MediaKeyCode::Play => TerminalKey::MediaPlay,
        MediaKeyCode::Pause => TerminalKey::MediaPause,
        MediaKeyCode::PlayPause => TerminalKey::MediaPlayPause,
        MediaKeyCode::Reverse => TerminalKey::MediaReverse,
        MediaKeyCode::Stop => TerminalKey::MediaStop,
        MediaKeyCode::FastForward => TerminalKey::MediaFastForward,
        MediaKeyCode::Rewind => TerminalKey::MediaRewind,
        MediaKeyCode::TrackNext => TerminalKey::MediaTrackNext,
        MediaKeyCode::TrackPrevious => {
            TerminalKey::MediaTrackPrevious
        }
        MediaKeyCode::Record => TerminalKey::MediaRecord,
        MediaKeyCode::LowerVolume => TerminalKey::MediaLowerVolume,
        MediaKeyCode::RaiseVolume => TerminalKey::MediaRaiseVolume,
        MediaKeyCode::MuteVolume => TerminalKey::MediaMuteVolume,
    }
}

fn modifier_key(modifier: ModifierKeyCode) -> TerminalKey {
    match modifier {
        ModifierKeyCode::LeftShift | ModifierKeyCode::RightShift => {
            TerminalKey::Shift
        }
        ModifierKeyCode::LeftControl
        | ModifierKeyCode::RightControl => TerminalKey::Ctrl,
        ModifierKeyCode::LeftAlt | ModifierKeyCode::RightAlt => {
            TerminalKey::Alt
        }
        ModifierKeyCode::LeftSuper
        | ModifierKeyCode::RightSuper => TerminalKey::Super,
        ModifierKeyCode::LeftHyper
        | ModifierKeyCode::RightHyper => TerminalKey::Hyper,
        ModifierKeyCode::LeftMeta | ModifierKeyCode::RightMeta => {
            TerminalKey::Meta
        }
        ModifierKeyCode::IsoLevel3Shift => {
            TerminalKey::IsoLevel3Shift
        }
        ModifierKeyCode::IsoLevel5Shift => {
            TerminalKey::IsoLevel5Shift
        }
    }
}
