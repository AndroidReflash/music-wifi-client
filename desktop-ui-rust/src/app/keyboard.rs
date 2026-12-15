use desktop_core::settings::{
    HotkeyAction, HotkeyBinding, PhysicalKeyId, MAX_COMBO_KEYS,
};
use player_core::PlayerState;

use crate::platform::hotkeys::{self, GlobalHotkeysState};

use super::dialog::{ChangeIpState, Dialog, HotkeysCaptureState};
use super::persist::{save, settings_repeat};
use super::App;

/// Клавиатура и горячие клавиши: оконные и глобальные, захват сочетания, выполнение действия.
///
/// Вынесено из `update`, чтобы не смешивать обработку клавиш с остальной логикой приложения.

/// Esc в захвате отменяет, сама Esc назначиться не может.
const CANCEL_CAPTURE: PhysicalKeyId = PhysicalKeyId::Code(iced_core::keyboard::key::Code::Escape);

pub fn key_pressed(app: &mut App, key: PhysicalKeyId, repeat: bool) {
    log::debug!(
        "key_pressed key={key:?} repeat={repeat} global={} active={} search={} hotkeys={:?}",
        app.settings.hotkeys_global,
        global_active(app),
        app.search_active,
        app.settings.hotkeys
    );
    if matches!(&app.dialog, Some(Dialog::HotkeysCapture(_))) {
        if key == CANCEL_CAPTURE {
            app.dialog = None;
            app.combo.clear();
            return;
        }
        if repeat {
            return;
        }
        let mut commit = false;
        if let Some(Dialog::HotkeysCapture(state)) = &mut app.dialog {
            state.pressed.insert(key);
            if state.pressed.len() > state.max_pressed.len() {
                state.max_pressed = state.pressed.clone();
            }
            commit = state.max_pressed.len() == MAX_COMBO_KEYS && !state.committed;
        }
        if commit {
            commit_capture(app);
        }
        return;
    }

    if global_active(app) {
        return;
    }

    let now = std::time::Instant::now();
    let actions = app.combo.key_down(key, repeat, &app.settings.hotkeys, now);
    let clear_after = !app.search_active && !actions.is_empty() && !actions.iter().any(|action| action.repeats());
    if !app.search_active {
        for action in actions {
            perform_action(app, action);
        }
    }
    if clear_after {
        app.combo.clear();
    }
}

pub fn key_released(app: &mut App, key: PhysicalKeyId) {
    log::debug!("key_released key={key:?} pressed_set={:?}", app.combo.pressed());
    if matches!(&app.dialog, Some(Dialog::HotkeysCapture(_))) {
        let mut commit = false;
        if let Some(Dialog::HotkeysCapture(state)) = &mut app.dialog {
            state.pressed.remove(&key);
            // Назначить по первому отпусканию после нажатия; отменяющая Esc сюда не попадает.
            commit = !state.committed && !state.max_pressed.is_empty() && key != CANCEL_CAPTURE;
        }
        if commit {
            commit_capture(app);
        }
        return;
    }

    app.combo.key_up(key, &app.settings.hotkeys);
}

/// Повторы удерживаемых сочетаний (перемотка/громкость); только оконные клавиши.
pub fn repeat_tick(app: &mut App, now: std::time::Instant) {
    if global_active(app) {
        return;
    }
    let actions = app.combo.tick(&app.settings.hotkeys, now);
    if !app.search_active {
        for action in actions {
            perform_action(app, action);
        }
    }
}

pub fn window_unfocused(app: &mut App) {
    app.combo.clear();
}

pub fn capture_open(app: &mut App, action: HotkeyAction) {
    app.dialog = Some(Dialog::HotkeysCapture(HotkeysCaptureState::new(action)));
    app.combo.clear();
}

/// Назначить или снять (`None`) сочетание; сочетание снимается с прежнего действия.
pub fn captured(app: &mut App, binding: Option<HotkeyBinding>) {
    if let Some(Dialog::HotkeysCapture(state)) = &app.dialog {
        let action = state.action;
        if let Some(binding) = binding {
            app.settings.hotkeys.retain(|_, bound| bound.keys() != binding.keys());
            app.settings.hotkeys.insert(action, binding);
        } else {
            app.settings.hotkeys.remove(&action);
        }
        save(app);
        sync_global_hotkeys(app);
    }
    app.dialog = Some(Dialog::ChangeIp(ChangeIpState::new(app.settings.server_address.clone())));
    app.combo.clear();
}

pub fn global_toggled(app: &mut App, value: bool) {
    app.settings.hotkeys_global = value;
    save(app);
    if value && hotkeys::wayland_session() {
        app.global_hotkeys_state = GlobalHotkeysState::Unavailable(hotkeys::wayland::unavailable_reason());
    } else {
        sync_global_hotkeys(app);
    }
}

pub fn global_notice(app: &mut App, notice: hotkeys::GlobalHotkeyNotice) {
    log::debug!("global_hotkey {notice:?}");
    match notice {
        hotkeys::GlobalHotkeyNotice::Status(state) => {
            if matches!(state, GlobalHotkeysState::Active { .. }) {
                app.combo.clear();
            }
            app.global_hotkeys_state = state;
        }
        hotkeys::GlobalHotkeyNotice::Action(action) => {
            app.combo.clear();
            perform_action(app, action);
        }
        hotkeys::GlobalHotkeyNotice::Capture { .. } => {}
    }
}

fn commit_capture(app: &mut App) {
    let keys = match &app.dialog {
        Some(Dialog::HotkeysCapture(state)) if !state.committed => state.max_pressed.clone(),
        _ => return,
    };
    let Some(binding) = HotkeyBinding::new(keys.into_iter()) else {
        return;
    };
    captured(app, Some(binding));
}

/// Глобальный перехват сейчас работает и сам присылает срабатывания; оконный не дублирует.
fn global_active(app: &App) -> bool {
    app.settings.hotkeys_global && matches!(app.global_hotkeys_state, GlobalHotkeysState::Active { .. })
}

pub fn sync_global_hotkeys(app: &mut App) {
    log::debug!(
        "sync_global_hotkeys global={} wayland={} hotkeys={:?}",
        app.settings.hotkeys_global,
        hotkeys::wayland_session(),
        app.settings.hotkeys
    );
    if app.settings.hotkeys_global && hotkeys::wayland_session() {
        app.global_hotkeys_state = GlobalHotkeysState::Unavailable(hotkeys::wayland::unavailable_reason());
        return;
    }
    app.global_hotkeys.apply(app.settings.hotkeys_global, &app.settings.hotkeys);
}

pub fn perform_action(app: &mut App, action: HotkeyAction) {
    app.autoplay_pending = false;
    match action {
        HotkeyAction::Shuffle => {
            app.settings.shuffle = !app.settings.shuffle;
            save(app);
            if let Some(player) = &app.player {
                if let Err(error) = player.set_shuffle(app.settings.shuffle) {
                    app.player_error = Some(error.to_string());
                }
            }
        }
        HotkeyAction::Previous => {
            if let Some(player) = &app.player {
                if let Err(error) = player.previous() {
                    app.player_error = Some(error.to_string());
                }
            }
        }
        HotkeyAction::PlayPause => {
            if let Some(player) = &app.player {
                let playing = app.snapshot.as_ref().map(|s| s.state == PlayerState::Playing).unwrap_or(false);
                let result = if playing { player.pause() } else { player.play() };
                if let Err(error) = result {
                    app.player_error = Some(error.to_string());
                }
            }
        }
        HotkeyAction::Next => {
            if let Some(player) = &app.player {
                if let Err(error) = player.next() {
                    app.player_error = Some(error.to_string());
                }
            }
        }
        HotkeyAction::Repeat => {
            app.settings.repeat = !app.settings.repeat;
            save(app);
            if let Some(player) = &app.player {
                if let Err(error) = player.set_repeat(settings_repeat(app.settings.repeat)) {
                    app.player_error = Some(error.to_string());
                }
            }
        }
        HotkeyAction::Rewind => {
            let delta = 5_000i64;
            if let (Some(player), Some(snapshot)) = (&app.player, &app.snapshot) {
                let pos = snapshot.position_ms as i64;
                let target = (pos - delta).max(0) as u64;
                if let Err(error) = player.seek(target) {
                    app.player_error = Some(error.to_string());
                }
            }
        }
        HotkeyAction::Forward => {
            let delta = 5_000u64;
            if let (Some(player), Some(snapshot)) = (&app.player, &app.snapshot) {
                let dur = snapshot.duration_ms.unwrap_or(u64::MAX);
                let target = (snapshot.position_ms + delta).min(dur);
                if let Err(error) = player.seek(target) {
                    app.player_error = Some(error.to_string());
                }
            }
        }
        HotkeyAction::VolumeDown => {
            let next = (app.settings.volume - 0.05).max(0.0);
            app.settings.volume = next;
            save(app);
            if let Some(player) = &app.player {
                player.set_volume(next);
            }
        }
        HotkeyAction::VolumeUp => {
            let next = (app.settings.volume + 0.05).min(1.0);
            app.settings.volume = next;
            save(app);
            if let Some(player) = &app.player {
                player.set_volume(next);
            }
        }
    }
}
