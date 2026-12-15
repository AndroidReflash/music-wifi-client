use std::collections::{BTreeMap, BTreeSet};
use std::sync::mpsc::{
    self, Receiver, RecvTimeoutError, Sender,
};
use std::thread;
use std::time::Instant;

use log::debug;
use x11rb::connection::Connection;
use x11rb::protocol::record::{
    ConnectionExt as _, Context, ExtRange, Range, Range16, Range8, CS,
};
use x11rb::protocol::xkb::{
    per_client_flags, use_extension, BoolCtrl, PerClientFlag,
};
use x11rb::protocol::xproto::{
    ConnectionExt as _, Keycode, Keysym,
};
use x11rb::rust_connection::RustConnection;

use super::constants::{
    X11_EVENT_SIZE, X11_KEY_PRESS, X11_KEY_RELEASE,
    XKB_PER_CLIENT_FLAGS,
};
use super::{GlobalHotkeyNotice, GlobalHotkeysState};
use crate::notify::{NoticeTx, Wakeup};
use crate::settings::hotkey::x11::keysym_to_code;
use crate::settings::{
    ComboTracker, HotkeyAction, HotkeyBinding, PhysicalKeyId,
};

enum Command {
    Apply {
        enabled: bool,
        bindings: BTreeMap<HotkeyAction, HotkeyBinding>,
    },
    StartCapture,
    StopCapture,
    Stop,
}

enum WorkerEvent {
    Command(Command),
    Raw(RawKey),
    RecordLost(String),
}

#[derive(Debug, Clone, Copy)]
struct RawKey {
    keycode: Keycode,
    pressed: bool,
}

#[derive(Clone)]
pub struct GlobalHotkeysHandle {
    events: Sender<WorkerEvent>,
}

impl GlobalHotkeysHandle {
    pub fn apply(
        &self,
        enabled: bool,
        bindings: &BTreeMap<HotkeyAction, HotkeyBinding>,
    ) {
        let _ = self.events.send(WorkerEvent::Command(
            Command::Apply {
                enabled,
                bindings: bindings.clone(),
            },
        ));
    }

    pub fn start_capture(&self) {
        let _ = self
            .events
            .send(WorkerEvent::Command(Command::StartCapture));
    }

    pub fn stop_capture(&self) {
        let _ = self
            .events
            .send(WorkerEvent::Command(Command::StopCapture));
    }

    pub fn stop(&self) {
        let _ = self
            .events
            .send(WorkerEvent::Command(Command::Stop));
    }
}

pub fn spawn(
    wakeup: Wakeup,
) -> (
    GlobalHotkeysHandle,
    Receiver<GlobalHotkeyNotice>,
) {
    let (events_tx, events_rx) = mpsc::channel();
    let (notice_tx_raw, notice_rx) = mpsc::channel();
    let notice_tx = NoticeTx::new(notice_tx_raw, wakeup);
    let worker_tx = events_tx.clone();

    let _ = thread::Builder::new()
        .name("x11-global-hotkeys".to_owned())
        .spawn(move || run(events_rx, worker_tx, notice_tx));

    (GlobalHotkeysHandle { events: events_tx }, notice_rx)
}

fn run(
    events: Receiver<WorkerEvent>,
    worker_tx: Sender<WorkerEvent>,
    notices: NoticeTx<GlobalHotkeyNotice>,
) {
    let (mapping, _) = match RustConnection::connect(None) {
        Ok(pair) => pair,
        Err(error) => {
            fail_startup(
                events,
                &notices,
                format!("не удалось подключиться к X11: {error}"),
            );
            return;
        }
    };

    let keyboard = match load_keyboard(&mapping) {
        Ok(value) => value,
        Err(reason) => {
            fail_startup(events, &notices, reason);
            return;
        }
    };

    let (record, _) = match RustConnection::connect(None) {
        Ok(pair) => pair,
        Err(error) => {
            fail_startup(
                events,
                &notices,
                format!(
                    "X11 XRecord: не удалось подключиться: {error}"
                ),
            );
            return;
        }
    };

    let _ = enable_detectable_auto_repeat(&record);

    let context = match mapping.generate_id() {
        Ok(id) => id,
        Err(error) => {
            fail_startup(
                events,
                &notices,
                format!("X11 XRecord: {error}"),
            );
            return;
        }
    };

    if let Err(error) = create_record_context(&mapping, context) {
        fail_startup(
            events,
            &notices,
            format!("X11 XRecord: {error}"),
        );
        return;
    }

    let record_thread = thread::Builder::new()
        .name("x11-record-stream".to_owned())
        .spawn(move || record_stream(record, context, worker_tx));
    if let Err(error) = record_thread {
        let _ = mapping.record_disable_context(context);
        let _ = mapping.flush();
        fail_startup(
            events,
            &notices,
            format!("X11 XRecord stream thread: {error}"),
        );
        return;
    }

    let mut combo = ComboTracker::new();
    let mut enabled = false;
    let mut capturing = false;
    let mut record_error: Option<String> = None;
    let mut bindings =
        BTreeMap::<HotkeyAction, HotkeyBinding>::new();

    send_status(&notices, GlobalHotkeysState::Off);

    loop {
        let timeout = if enabled
            && !capturing
            && record_error.is_none()
        {
            combo.next_repeat_at().map(|at| {
                at.saturating_duration_since(Instant::now())
            })
        } else {
            None
        };
        let event = match timeout {
            Some(duration) => {
                match events.recv_timeout(duration) {
                    Ok(event) => Some(event),
                    Err(RecvTimeoutError::Timeout) => None,
                    Err(RecvTimeoutError::Disconnected) => break,
                }
            }
            None => match events.recv() {
                Ok(event) => Some(event),
                Err(_) => break,
            },
        };
        if let Some(event) = event {
            match event {
                WorkerEvent::Command(Command::Apply {
                    enabled: new_enabled,
                    bindings: new_bindings,
                }) => {
                    debug!(
                        "x11 apply enabled={new_enabled} \
                         bindings={new_bindings:?}"
                    );
                    bindings = new_bindings;
                    if let Some(reason) = &record_error {
                        enabled = false;
                        combo.clear();
                        send_status(
                            &notices,
                            GlobalHotkeysState::Unavailable(
                                reason.clone(),
                            ),
                        );
                    } else {
                        enabled = new_enabled;
                        if !enabled {
                            combo.clear();
                        }
                        send_status(
                            &notices,
                            if enabled {
                                GlobalHotkeysState::Active {
                                    rejected: BTreeSet::new(),
                                }
                            } else {
                                GlobalHotkeysState::Off
                            },
                        );
                    }
                }
                WorkerEvent::Command(Command::StartCapture) => {
                    capturing = true;
                    combo.clear();
                    if let Some(reason) = &record_error {
                        send_status(
                            &notices,
                            GlobalHotkeysState::Unavailable(
                                reason.clone(),
                            ),
                        );
                    }
                }
                WorkerEvent::Command(Command::StopCapture) => {
                    capturing = false;
                    combo.clear();
                }
                WorkerEvent::Command(Command::Stop) => {
                    combo.clear();
                    let _ =
                        mapping.record_disable_context(context);
                    let _ = mapping.flush();
                    send_status(
                        &notices,
                        GlobalHotkeysState::Off,
                    );
                    return;
                }
                WorkerEvent::Raw(raw) => {
                    if record_error.is_some() {
                        continue;
                    }
                    let key = key_id(&keyboard, raw.keycode);
                    if capturing {
                        let _ = notices.send(
                            GlobalHotkeyNotice::Capture {
                                key,
                                pressed: raw.pressed,
                            },
                        );
                        continue;
                    }
                    if !enabled {
                        continue;
                    }
                    let now = Instant::now();
                    debug!(
                        "x11 raw key={key:?} pressed={} \
                         pressed_set={:?} enabled={enabled}",
                        raw.pressed,
                        combo.pressed(),
                    );
                    let actions = if raw.pressed {
                        combo.key_down(
                            key,
                            false,
                            &bindings,
                            now,
                        )
                    } else {
                        combo.key_up(key, &bindings);
                        Vec::new()
                    };
                    for action in actions {
                        let _ = notices.send(
                            GlobalHotkeyNotice::Action(action),
                        );
                    }
                }
                WorkerEvent::RecordLost(reason) => {
                    combo.clear();
                    enabled = false;
                    record_error = Some(reason.clone());
                    let _ = mapping.record_disable_context(context);
                    let _ = mapping.flush();
                    send_status(
                        &notices,
                        GlobalHotkeysState::Unavailable(reason),
                    );
                }
            }
        }

        if enabled
            && !capturing
            && record_error.is_none()
        {
            for action in combo.tick(&bindings, Instant::now()) {
                let _ = notices.send(
                    GlobalHotkeyNotice::Action(action),
                );
            }
        }
    }

    let _ = mapping.record_disable_context(context);
    let _ = mapping.flush();
}

fn record_stream(
    record: RustConnection,
    context: Context,
    events: Sender<WorkerEvent>,
) {
    let stream = match record.record_enable_context(context) {
        Ok(stream) => stream,
        Err(error) => {
            let _ = events.send(WorkerEvent::RecordLost(format!(
                "X11 XRecord: {error}"
            )));
            return;
        }
    };
    for reply in stream {
        match reply {
            Ok(reply) => {
                for event in parse_key_events(&reply.data) {
                    if events
                        .send(WorkerEvent::Raw(event))
                        .is_err()
                    {
                        return;
                    }
                }
            }
            Err(error) => {
                let _ = events.send(WorkerEvent::RecordLost(
                    format!("X11 XRecord stream: {error}"),
                ));
                return;
            }
        }
    }
    let _ = events.send(WorkerEvent::RecordLost(
        "X11 XRecord stream closed".to_owned(),
    ));
}

fn create_record_context(
    conn: &RustConnection,
    context: Context,
) -> Result<(), String> {
    let nothing8 = Range8::default();
    let nothing16 = Range16::default();
    let range = Range {
        core_requests: nothing8,
        core_replies: nothing8,
        ext_requests: ExtRange {
            major: nothing8,
            minor: nothing16,
        },
        ext_replies: ExtRange {
            major: nothing8,
            minor: nothing16,
        },
        delivered_events: nothing8,
        device_events: Range8 {
            first: X11_KEY_PRESS,
            last: X11_KEY_RELEASE,
        },
        errors: nothing8,
        client_started: false,
        client_died: false,
    };

    conn.record_create_context(
        context,
        0,
        &[CS::ALL_CLIENTS.into()],
        &[range],
    )
    .map_err(|error| error.to_string())?
    .check()
    .map_err(|error| error.to_string())?;

    conn.flush().map_err(|error| error.to_string())?;
    Ok(())
}

fn parse_key_events(data: &[u8]) -> Vec<RawKey> {
    let mut events = Vec::new();
    let mut offset = 0;

    while offset + X11_EVENT_SIZE <= data.len() {
        let event_type = data[offset];
        let keycode = data[offset + 1];

        match event_type {
            X11_KEY_PRESS => events.push(RawKey {
                keycode,
                pressed: true,
            }),
            X11_KEY_RELEASE => events.push(RawKey {
                keycode,
                pressed: false,
            }),
            _ => {}
        }

        offset += X11_EVENT_SIZE;
    }

    events
}

fn key_id(
    keyboard: &KeyboardInfo,
    keycode: Keycode,
) -> PhysicalKeyId {
    let keysyms = keysyms_for_keycode(
        keycode,
        keyboard.min_keycode,
        keyboard.keysyms_per_keycode,
        &keyboard.keysyms,
    );

    for keysym in keysyms {
        if let Some(code) = keysym_to_code(*keysym) {
            return PhysicalKeyId::Code(code);
        }
    }

    PhysicalKeyId::Xkb(u32::from(keycode))
}

fn fail_startup(
    events: Receiver<WorkerEvent>,
    notices: &NoticeTx<GlobalHotkeyNotice>,
    reason: String,
) {
    send_status(
        notices,
        GlobalHotkeysState::Unavailable(reason.clone()),
    );
    drain_commands(events, notices, &reason);
}

fn drain_commands(
    events: Receiver<WorkerEvent>,
    notices: &NoticeTx<GlobalHotkeyNotice>,
    reason: &str,
) {
    while let Ok(event) = events.recv() {
        match event {
            WorkerEvent::Command(Command::Stop) => {
                send_status(notices, GlobalHotkeysState::Off);
                return;
            }
            WorkerEvent::Command(Command::Apply {
                enabled: false,
                ..
            }) => {
                send_status(notices, GlobalHotkeysState::Off);
            }
            WorkerEvent::Command(Command::Apply {
                enabled: true,
                ..
            })
            | WorkerEvent::Command(Command::StartCapture) => {
                send_status(
                    notices,
                    GlobalHotkeysState::Unavailable(
                        reason.to_owned(),
                    ),
                );
            }
            WorkerEvent::Command(Command::StopCapture) => {}
            WorkerEvent::Raw(_) => {}
            WorkerEvent::RecordLost(_) => {}
        }
    }
}

struct KeyboardInfo {
    min_keycode: Keycode,
    keysyms_per_keycode: u8,
    keysyms: Vec<Keysym>,
}

fn load_keyboard(
    conn: &RustConnection,
) -> Result<KeyboardInfo, String> {
    let setup = conn.setup();
    let min_keycode = setup.min_keycode;
    let max_keycode = setup.max_keycode;
    if max_keycode < min_keycode {
        return Err(
            "X11: неверный диапазон клавиш".to_owned(),
        );
    }
    let count = max_keycode - min_keycode + 1;
    let mapping = conn
        .get_keyboard_mapping(min_keycode, count)
        .map_err(|error| {
            format!(
                "X11: не удалось получить раскладку: {error}"
            )
        })?
        .reply()
        .map_err(|error| {
            format!(
                "X11: раскладка клавиатуры недоступна: {error}"
            )
        })?;

    Ok(KeyboardInfo {
        min_keycode,
        keysyms_per_keycode: mapping.keysyms_per_keycode,
        keysyms: mapping.keysyms,
    })
}

fn keysyms_for_keycode(
    keycode: Keycode,
    min_keycode: Keycode,
    keysyms_per_keycode: u8,
    keysyms: &[Keysym],
) -> &[Keysym] {
    if keycode < min_keycode || keysyms_per_keycode == 0 {
        return &[];
    }
    let index = usize::from(keycode - min_keycode)
        * usize::from(keysyms_per_keycode);
    let end = index
        .saturating_add(usize::from(keysyms_per_keycode))
        .min(keysyms.len());
    if index >= end {
        &[]
    } else {
        &keysyms[index..end]
    }
}

fn enable_detectable_auto_repeat(
    conn: &RustConnection,
) -> Result<(), ()> {
    let ext = match use_extension(conn, 1, 0) {
        Ok(cookie) => match cookie.reply() {
            Ok(reply) => reply,
            Err(_) => return Err(()),
        },
        Err(_) => return Err(()),
    };
    if !ext.supported {
        return Err(());
    }
    let flag = PerClientFlag::DETECTABLE_AUTO_REPEAT;
    let reply = match per_client_flags(
        conn,
        XKB_PER_CLIENT_FLAGS,
        flag,
        flag,
        BoolCtrl::from(0u32),
        BoolCtrl::from(0u32),
        BoolCtrl::from(0u32),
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

fn send_status(
    notices: &NoticeTx<GlobalHotkeyNotice>,
    state: GlobalHotkeysState,
) {
    let _ = notices.send(GlobalHotkeyNotice::Status(state));
}
