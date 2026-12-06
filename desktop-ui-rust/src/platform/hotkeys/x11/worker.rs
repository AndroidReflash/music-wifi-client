use std::collections::BTreeSet;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;
use std::time::{Duration, Instant};

use eframe::egui;
use x11rb::connection::Connection;

use crate::app::RepaintTx;
use x11rb::protocol::record::{self, ConnectionExt as _};
use x11rb::protocol::xkb;
use x11rb::protocol::xproto::{self, ConnectionExt as _, Keycode};
use x11rb::rust_connection::RustConnection;

use crate::settings::hotkey::x11::keysym_to_code;
use crate::settings::{ComboTracker, HotkeyAction, HotkeyBinding, PhysicalKeyId};

use crate::platform::hotkeys::{GlobalHotkeyNotice, GlobalHotkeysState};

/// Период опроса каналов команд и сырых нажатий.
const POLL_SLEEP: Duration = Duration::from_millis(10);

/// X11: KeyPress / KeyRelease.
const EVENT_KEY_PRESS: u8 = 2;
const EVENT_KEY_RELEASE: u8 = 3;
/// Размер протокольного события X11 в байтах.
const EVENT_LEN: usize = 32;

enum Command {
    Apply {
        enabled: bool,
        bindings: Vec<(HotkeyAction, HotkeyBinding)>,
    },
    Stop,
}

/// Сырое нажатие/отпускание клавиши сырым X11 keycode.
#[derive(Debug, Clone, Copy)]
struct RawKey {
    keycode: Keycode,
    pressed: bool,
}

#[derive(Clone)]
pub struct GlobalHotkeysHandle {
    commands: mpsc::Sender<Command>,
}

impl GlobalHotkeysHandle {
    pub fn apply(&self, enabled: bool, bindings: &std::collections::BTreeMap<HotkeyAction, HotkeyBinding>) {
        let bindings = bindings.iter().map(|(a, b)| (*a, b.clone())).collect();
        let _ = self.commands.send(Command::Apply { enabled, bindings });
    }

    pub fn stop(&self) {
        let _ = self.commands.send(Command::Stop);
    }
}

pub fn spawn(ctx: egui::Context) -> (GlobalHotkeysHandle, Receiver<GlobalHotkeyNotice>) {
    let (cmd_tx, cmd_rx) = mpsc::channel();
    let (notice_tx_raw, notice_rx) = mpsc::channel();
    let notice_tx = RepaintTx::new(notice_tx_raw, ctx);

    let _ = thread::Builder::new()
        .name("x11-global-hotkeys".to_owned())
        .spawn(move || run(cmd_rx, notice_tx));

    (GlobalHotkeysHandle { commands: cmd_tx }, notice_rx)
}

fn run(commands: Receiver<Command>, notices: RepaintTx<GlobalHotkeyNotice>) {
    // Раскладку читаем отдельным подключением; XRecord-поток живёт на своём.
    let (mapping, _) = match RustConnection::connect(None) {
        Ok(pair) => pair,
        Err(error) => {
            send_status(
                &notices,
                GlobalHotkeysState::Unavailable(format!("не удалось подключиться к X11: {error}")),
            );
            drain_commands(commands, &notices);
            return;
        }
    };

    let keyboard = match load_keyboard(&mapping) {
        Ok(value) => value,
        Err(reason) => {
            send_status(&notices, GlobalHotkeysState::Unavailable(reason));
            drain_commands(commands, &notices);
            return;
        }
    };

    let (record, _) = match RustConnection::connect(None) {
        Ok(pair) => pair,
        Err(error) => {
            send_status(
                &notices,
                GlobalHotkeysState::Unavailable(format!("X11 XRecord: не удалось подключиться: {error}")),
            );
            drain_commands(commands, &notices);
            return;
        }
    };

    let _ = enable_detectable_auto_repeat(&record);

    let context = match record.generate_id() {
        Ok(id) => id,
        Err(error) => {
            send_status(&notices, GlobalHotkeysState::Unavailable(format!("X11 XRecord: {error}")));
            drain_commands(commands, &notices);
            return;
        }
    };

    if let Err(error) = create_record_context(&record, context) {
        send_status(&notices, GlobalHotkeysState::Unavailable(format!("X11 XRecord: {error}")));
        drain_commands(commands, &notices);
        return;
    }

    // XRecord выдаёт бесконечный поток ответов; читаем его отдельным потоком.
    let (raw_tx, raw_rx) = mpsc::channel::<RawKey>();
    let _record_thread = thread::Builder::new()
        .name("x11-record-stream".to_owned())
        .spawn(move || {
            match record.record_enable_context(context) {
                Ok(stream) => {
                    for reply in stream {
                        match reply {
                            Ok(reply) => {
                                for event in parse_key_events(&reply.data) {
                                    let _ = raw_tx.send(event);
                                }
                            }
                            Err(_) => break,
                        }
                    }
                }
                Err(_) => {}
            }
        });

    let mut combo = ComboTracker::new();
    let mut enabled = false;
    let mut bindings: std::collections::BTreeMap<HotkeyAction, HotkeyBinding> = std::collections::BTreeMap::new();

    send_status(&notices, GlobalHotkeysState::Off);

    loop {
        match commands.try_recv() {
            Ok(Command::Apply { enabled: new_enabled, bindings: new_bindings }) => {
                log::debug!("x11 apply enabled={new_enabled} bindings={new_bindings:?}");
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
                let _ = mapping.record_disable_context(context);
                let _ = mapping.flush();
                send_status(&notices, GlobalHotkeysState::Off);
                return;
            }
            Err(TryRecvError::Empty) => {}
            Err(TryRecvError::Disconnected) => {
                let _ = mapping.record_disable_context(context);
                let _ = mapping.flush();
                return;
            }
        }

        // Сырой поток клавиш (неблокирующий дренаж).
        while let Ok(raw) = raw_rx.try_recv() {
            if !enabled {
                continue;
            }
            let key = key_id(&keyboard, raw.keycode);
            let now = Instant::now();
            log::debug!("x11 raw key={key:?} pressed={} pressed_set={:?} enabled={enabled}", raw.pressed, combo.pressed());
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

        // Повторы удерживаемых сочетаний.
        if enabled {
            for action in combo.tick(&bindings, Instant::now()) {
                let _ = notices.send(GlobalHotkeyNotice::Action(action));
            }
        }

        thread::sleep(POLL_SLEEP);
    }
}

fn create_record_context(conn: &RustConnection, context: record::Context) -> Result<(), String> {
    let nothing8 = record::Range8::default();
    let nothing16 = record::Range16::default();
    let range = record::Range {
        core_requests: nothing8,
        core_replies: nothing8,
        ext_requests: record::ExtRange { major: nothing8, minor: nothing16 },
        ext_replies: record::ExtRange { major: nothing8, minor: nothing16 },
        delivered_events: nothing8,
        device_events: record::Range8 { first: EVENT_KEY_PRESS, last: EVENT_KEY_RELEASE },
        errors: nothing8,
        client_started: false,
        client_died: false,
    };

    conn.record_create_context(
        context,
        0,
        &[record::CS::ALL_CLIENTS.into()],
        &[range],
    )
    .map_err(|error| error.to_string())?
    .check()
    .map_err(|error| error.to_string())?;

    conn.flush().map_err(|error| error.to_string())?;
    Ok(())
}

/// Разбирает поток протокола X11 из XRecord, извлекая KeyPress/KeyRelease.
fn parse_key_events(data: &[u8]) -> Vec<RawKey> {
    let mut events = Vec::new();
    let mut offset = 0;

    while offset + EVENT_LEN <= data.len() {
        let event_type = data[offset];
        let keycode = data[offset + 1];

        match event_type {
            EVENT_KEY_PRESS => events.push(RawKey { keycode, pressed: true }),
            EVENT_KEY_RELEASE => events.push(RawKey { keycode, pressed: false }),
            _ => {}
        }

        offset += EVENT_LEN;
    }

    events
}

fn key_id(keyboard: &KeyboardInfo, keycode: Keycode) -> PhysicalKeyId {
    let keysyms = keysyms_for_keycode(keycode, keyboard.min_keycode, keyboard.keysyms_per_keycode, &keyboard.keysyms);

    for keysym in keysyms {
        if let Some(code) = keysym_to_code(*keysym) {
            return PhysicalKeyId::Code(code);
        }
    }

    PhysicalKeyId::Xkb(u32::from(keycode))
}

fn drain_commands(commands: Receiver<Command>, notices: &RepaintTx<GlobalHotkeyNotice>) {
    while let Ok(command) = commands.recv() {
        match command {
            Command::Stop => {
                send_status(notices, GlobalHotkeysState::Off);
                return;
            }
            Command::Apply { enabled, .. } if !enabled => {
                send_status(notices, GlobalHotkeysState::Off);
            }
            Command::Apply { .. } => {}
        }
    }
}

struct KeyboardInfo {
    min_keycode: Keycode,
    keysyms_per_keycode: u8,
    keysyms: Vec<xproto::Keysym>,
}

fn load_keyboard(conn: &RustConnection) -> Result<KeyboardInfo, String> {
    let setup = conn.setup();
    let min_keycode = setup.min_keycode;
    let max_keycode = setup.max_keycode;
    if max_keycode < min_keycode {
        return Err("X11: неверный диапазон клавиш".to_owned());
    }
    let count = max_keycode - min_keycode + 1;
    let mapping = conn
        .get_keyboard_mapping(min_keycode, count)
        .map_err(|e| format!("X11: не удалось получить раскладку: {e}"))?
        .reply()
        .map_err(|e| format!("X11: раскладка клавиатуры недоступна: {e}"))?;

    let keysyms_per_keycode = mapping.keysyms_per_keycode;
    let keysyms = mapping.keysyms;

    Ok(KeyboardInfo {
        min_keycode,
        keysyms_per_keycode,
        keysyms,
    })
}

fn keysyms_for_keycode(
    keycode: Keycode,
    min_keycode: Keycode,
    keysyms_per_keycode: u8,
    keysyms: &[xproto::Keysym],
) -> &[xproto::Keysym] {
    if keycode < min_keycode || keysyms_per_keycode == 0 {
        return &[];
    }
    let index = (keycode - min_keycode) as usize * keysyms_per_keycode as usize;
    let end = index.saturating_add(keysyms_per_keycode as usize).min(keysyms.len());
    if index >= end {
        &[]
    } else {
        &keysyms[index..end]
    }
}

fn enable_detectable_auto_repeat(conn: &RustConnection) -> Result<(), ()> {
    let ext = match xkb::use_extension(conn, 1, 0) {
        Ok(cookie) => match cookie.reply() {
            Ok(reply) => reply,
            Err(_) => return Err(()),
        },
        Err(_) => return Err(()),
    };
    if !ext.supported {
        return Err(());
    }
    let flag = xkb::PerClientFlag::DETECTABLE_AUTO_REPEAT;
    let reply = match xkb::per_client_flags(
        conn,
        256u16,
        flag,
        flag,
        xkb::BoolCtrl::from(0u32),
        xkb::BoolCtrl::from(0u32),
        xkb::BoolCtrl::from(0u32),
    ) {
        Ok(cookie) => match cookie.reply() {
            Ok(reply) => reply,
            Err(_) => return Err(()),
        },
        Err(_) => return Err(()),
    };
    if reply.value.contains(flag) {
        Ok(())
    } else {
        Err(())
    }
}

fn send_status(notices: &RepaintTx<GlobalHotkeyNotice>, state: GlobalHotkeysState) {
    let _ = notices.send(GlobalHotkeyNotice::Status(state));
}
