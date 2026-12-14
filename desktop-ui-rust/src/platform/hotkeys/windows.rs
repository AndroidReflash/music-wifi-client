use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::thread;
use std::time::{Duration, Instant};

use iced_core::keyboard::key::Code;
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};


use desktop_core::notify::{NoticeTx, Wakeup};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, KBDLLHOOKSTRUCT, MSG, PM_REMOVE, PeekMessageW, SetWindowsHookExW,
    UnhookWindowsHookEx, WH_KEYBOARD_LL, WM_KEYDOWN, WM_KEYUP, WM_SYSKEYDOWN, WM_SYSKEYUP,
};

use crate::platform::hotkeys::{GlobalHotkeyNotice, GlobalHotkeysState};
use desktop_core::settings::{ComboTracker, HotkeyAction, HotkeyBinding, PhysicalKeyId};

const POLL_SLEEP: Duration = Duration::from_millis(10);

enum Command {
    Apply {
        enabled: bool,
        bindings: Vec<(HotkeyAction, HotkeyBinding)>,
    },
    Stop,
}

/// Сырое нажатие/отпускание клавиши (виртуальный код клавиши Windows).
#[derive(Debug, Clone, Copy)]
struct RawKey {
    vk: u32,
    pressed: bool,
}

thread_local! {
    static RAW_TX: RefCell<Option<Sender<RawKey>>> = const { RefCell::new(None) };
}

#[derive(Clone)]
pub struct GlobalHotkeysHandle {
    commands: mpsc::Sender<Command>,
}

impl GlobalHotkeysHandle {
    pub fn apply(&self, enabled: bool, bindings: &BTreeMap<HotkeyAction, HotkeyBinding>) {
        let bindings = bindings.iter().map(|(a, b)| (*a, b.clone())).collect();
        let _ = self.commands.send(Command::Apply { enabled, bindings });
    }

    pub fn stop(&self) {
        let _ = self.commands.send(Command::Stop);
    }
}

pub fn spawn(wakeup: Wakeup) -> (GlobalHotkeysHandle, Receiver<GlobalHotkeyNotice>) {
    let (cmd_tx, cmd_rx) = mpsc::channel();
    let (notice_tx_raw, notice_rx) = mpsc::channel();
    let notice_tx = NoticeTx::new(notice_tx_raw, wakeup);

    let _ = thread::Builder::new()
        .name("windows-global-hotkeys".to_owned())
        .spawn(move || run(cmd_rx, notice_tx));

    (GlobalHotkeysHandle { commands: cmd_tx }, notice_rx)
}

fn run(commands: Receiver<Command>, notices: NoticeTx<GlobalHotkeyNotice>) {
    let (raw_tx, raw_rx) = mpsc::channel::<RawKey>();
    RAW_TX.with(|cell| *cell.borrow_mut() = Some(raw_tx));

    // Низкоуровневый перехват: **только наблюдение**, нажатия не глотаются.
    // `dwThreadId=0` — все потоки; хук требует крутить очередь сообщений этого потока.
    let hook = unsafe { SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_hook), std::ptr::null_mut(), 0) };

    if hook.is_null() {
        send_status(&notices, GlobalHotkeysState::Unavailable("Windows: SetWindowsHookExW(WH_KEYBOARD_LL) отказал".to_owned()));
    }

    let hwnd: HWND = std::ptr::null_mut();
    let mut msg: MSG = unsafe { std::mem::zeroed() };
    let _ = unsafe { PeekMessageW(&mut msg, hwnd, 0, 0, PM_REMOVE) };

    let mut combo = ComboTracker::new();
    let mut enabled = false;
    let mut bindings: BTreeMap<HotkeyAction, HotkeyBinding> = BTreeMap::new();

    send_status(&notices, GlobalHotkeysState::Off);

    loop {
        match commands.try_recv() {
            Ok(Command::Apply { enabled: new_enabled, bindings: new_bindings }) => {
                log::debug!("win apply enabled={new_enabled} bindings={new_bindings:?}");
                enabled = new_enabled;
                bindings = new_bindings.into_iter().collect();
                if !enabled {
                    combo.clear();
                }
                send_status(
                    &notices,
                    if enabled {
                        GlobalHotkeysState::Active { rejected: BTreeSet::new() }
                    } else {
                        GlobalHotkeysState::Off
                    },
                );
            }
            Ok(Command::Stop) => {
                combo.clear();
                break;
            }
            Err(TryRecvError::Empty) => {}
            Err(TryRecvError::Disconnected) => break,
        }

        // Качаем очередь сообщений (иначе хук не вызывается).
        while unsafe { PeekMessageW(&mut msg, hwnd, 0, 0, PM_REMOVE) } != 0 {}

        while let Ok(raw) = raw_rx.try_recv() {
            if !enabled {
                continue;
            }
            let Some(key) = code_from_vk(raw.vk).map(PhysicalKeyId::Code) else {
                continue;
            };
            let now = Instant::now();
            log::debug!("win raw key={key:?} pressed={} pressed_set={:?}", raw.pressed, combo.pressed());
            let actions = if raw.pressed {
                combo.key_down(key, false, &bindings, now)
            } else {
                combo.key_up(key, &bindings);
                Vec::new()
            };
            for action in actions {
                let _ = notices.send(GlobalHotkeyNotice::Action(action));
            }
        }

        if enabled {
            for action in combo.tick(&bindings, Instant::now()) {
                let _ = notices.send(GlobalHotkeyNotice::Action(action));
            }
        }

        thread::sleep(POLL_SLEEP);
    }

    if !hook.is_null() {
        let _ = unsafe { UnhookWindowsHookEx(hook) };
    }

    send_status(&notices, GlobalHotkeysState::Off);
}

unsafe extern "system" fn keyboard_hook(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    // HC_ACTION == 0; остальное просто пробрасываем дальше.
    if code == 0 {
        let info = &*(lparam as *const KBDLLHOOKSTRUCT);
        let pressed = wparam == WM_KEYDOWN as WPARAM || wparam == WM_SYSKEYDOWN as WPARAM;
        let released = wparam == WM_KEYUP as WPARAM || wparam == WM_SYSKEYUP as WPARAM;

        if pressed || released {
            log::debug!("win hook vk={:#x} pressed={pressed}", info.vkCode);
            let raw = RawKey { vk: info.vkCode, pressed };
            RAW_TX.with(|cell| {
                if let Some(tx) = cell.borrow().as_ref() {
                    let _ = tx.send(raw);
                }
            });
        }
    }

    CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam)
}

fn send_status(notices: &NoticeTx<GlobalHotkeyNotice>, state: GlobalHotkeysState) {
    let _ = notices.send(GlobalHotkeyNotice::Status(state));
}

/// Виртуальный код клавиши Windows (`VK_…`) -> код клавиши `iced_core`.
fn code_from_vk(vk: u32) -> Option<Code> {
    Some(match vk {
        // Буквы.
        0x41 => Code::KeyA,
        0x42 => Code::KeyB,
        0x43 => Code::KeyC,
        0x44 => Code::KeyD,
        0x45 => Code::KeyE,
        0x46 => Code::KeyF,
        0x47 => Code::KeyG,
        0x48 => Code::KeyH,
        0x49 => Code::KeyI,
        0x4A => Code::KeyJ,
        0x4B => Code::KeyK,
        0x4C => Code::KeyL,
        0x4D => Code::KeyM,
        0x4E => Code::KeyN,
        0x4F => Code::KeyO,
        0x50 => Code::KeyP,
        0x51 => Code::KeyQ,
        0x52 => Code::KeyR,
        0x53 => Code::KeyS,
        0x54 => Code::KeyT,
        0x55 => Code::KeyU,
        0x56 => Code::KeyV,
        0x57 => Code::KeyW,
        0x58 => Code::KeyX,
        0x59 => Code::KeyY,
        0x5A => Code::KeyZ,
        // Цифры основного ряда.
        0x30 => Code::Digit0,
        0x31 => Code::Digit1,
        0x32 => Code::Digit2,
        0x33 => Code::Digit3,
        0x34 => Code::Digit4,
        0x35 => Code::Digit5,
        0x36 => Code::Digit6,
        0x37 => Code::Digit7,
        0x38 => Code::Digit8,
        0x39 => Code::Digit9,
        // Функциональные.
        0x70 => Code::F1,
        0x71 => Code::F2,
        0x72 => Code::F3,
        0x73 => Code::F4,
        0x74 => Code::F5,
        0x75 => Code::F6,
        0x76 => Code::F7,
        0x77 => Code::F8,
        0x78 => Code::F9,
        0x79 => Code::F10,
        0x7A => Code::F11,
        0x7B => Code::F12,
        0x7C => Code::F13,
        0x7D => Code::F14,
        0x7E => Code::F15,
        0x7F => Code::F16,
        0x80 => Code::F17,
        0x81 => Code::F18,
        0x82 => Code::F19,
        0x83 => Code::F20,
        0x84 => Code::F21,
        0x85 => Code::F22,
        0x86 => Code::F23,
        0x87 => Code::F24,
        // Основные.
        0x20 => Code::Space,
        0x0D => Code::Enter,
        0x08 => Code::Backspace,
        0x09 => Code::Tab,
        0x1B => Code::Escape,
        0x2E => Code::Delete,
        0x2D => Code::Insert,
        0x24 => Code::Home,
        0x23 => Code::End,
        0x21 => Code::PageUp,
        0x22 => Code::PageDown,
        0x25 => Code::ArrowLeft,
        0x26 => Code::ArrowUp,
        0x27 => Code::ArrowRight,
        0x28 => Code::ArrowDown,
        // Пунктуация (OEM).
        0xBA => Code::Semicolon,
        0xBB => Code::Equal,
        0xBC => Code::Comma,
        0xBD => Code::Minus,
        0xBE => Code::Period,
        0xBF => Code::Slash,
        0xC0 => Code::Backquote,
        0xDB => Code::BracketLeft,
        0xDC => Code::Backslash,
        0xDD => Code::BracketRight,
        0xDE => Code::Quote,
        0xE2 => Code::IntlBackslash,
        // Дополнительная клавиатура.
        0x60 => Code::Numpad0,
        0x61 => Code::Numpad1,
        0x62 => Code::Numpad2,
        0x63 => Code::Numpad3,
        0x64 => Code::Numpad4,
        0x65 => Code::Numpad5,
        0x66 => Code::Numpad6,
        0x67 => Code::Numpad7,
        0x68 => Code::Numpad8,
        0x69 => Code::Numpad9,
        0x6A => Code::NumpadMultiply,
        0x6B => Code::NumpadAdd,
        0x6D => Code::NumpadSubtract,
        0x6E => Code::NumpadDecimal,
        0x6F => Code::NumpadDivide,
        // Клавиши-модификаторы и замки.
        0x10 => Code::ShiftLeft,
        0xA0 => Code::ShiftLeft,
        0xA1 => Code::ShiftRight,
        0x11 => Code::ControlLeft,
        0xA2 => Code::ControlLeft,
        0xA3 => Code::ControlRight,
        0x12 => Code::AltLeft,
        0xA4 => Code::AltLeft,
        0xA5 => Code::AltRight,
        0x5B => Code::SuperLeft,
        0x5C => Code::SuperRight,
        0x14 => Code::CapsLock,
        0x90 => Code::NumLock,
        0x91 => Code::ScrollLock,
        0x2C => Code::PrintScreen,
        0x13 => Code::Pause,
        0x5D => Code::ContextMenu,
        // Мультимедиа и браузер.
        0xB0 => Code::MediaTrackNext,
        0xB1 => Code::MediaTrackPrevious,
        0xB2 => Code::MediaStop,
        0xB3 => Code::MediaPlayPause,
        0xAD => Code::AudioVolumeMute,
        0xAE => Code::AudioVolumeDown,
        0xAF => Code::AudioVolumeUp,
        0xA6 => Code::BrowserBack,
        0xA7 => Code::BrowserForward,
        0xA8 => Code::BrowserRefresh,
        0xA9 => Code::BrowserStop,
        0xAA => Code::BrowserSearch,
        0xAB => Code::BrowserFavorites,
        0xAC => Code::BrowserHome,
        0xB4 => Code::LaunchMail,
        0xB6 => Code::LaunchApp1,
        0xB7 => Code::LaunchApp2,
        _ => return None,
    })
}
