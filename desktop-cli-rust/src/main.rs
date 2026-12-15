#[cfg(target_os = "linux")]
mod alsa;
mod app;
mod constants;
mod dialog;
mod event;
mod global_hotkeys;
mod input;
mod keys;
mod terminal;
mod ui;
mod view;

use std::error::Error as StdError;
use std::io::{Error as IoError, ErrorKind, IsTerminal, stdin, stdout};
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::mpsc;

use crossterm::terminal::size as terminal_size;

use desktop_core::global_hotkeys as shared_global_hotkeys;
use desktop_core::network::NetworkHandle;
use desktop_core::notify::Wakeup;
use desktop_core::player::PlayerHandle;
use desktop_core::settings::{self, Settings};

#[cfg(target_os = "linux")]
use crate::alsa::silence_errors;
use crate::app::App;
use crate::event::LoopEvent;
use crate::terminal::TerminalGuard;

fn main() -> ExitCode {
    #[cfg(target_os = "linux")]
    silence_errors();
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("musicwifi-cli: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn StdError>> {
    require_tty()?;
    let settings = load_settings();

    let mut out = stdout().lock();
    let mut guard = TerminalGuard::enter(&mut out)?;

    let (sender, receiver) = mpsc::channel();
    drop(input::spawn(sender.clone())?);

    let wake_sender = sender.clone();
    let wakeup: Wakeup = Arc::new(move || {
        drop(wake_sender.send(LoopEvent::Wake));
    });

    let (global_hotkeys, global_hotkeys_notices) =
        shared_global_hotkeys::spawn(wakeup.clone());
    let (network, network_notices) =
        NetworkHandle::start(wakeup.clone());
    let playback = PlayerHandle::start(
        settings.folder_address.clone(),
        wakeup,
    );
    let (width, height) = terminal_size()?;
    let mut app = App::new(
        width,
        height,
        settings,
        playback,
        network,
        network_notices,
        global_hotkeys,
        global_hotkeys_notices,
        sender.clone(),
    );
    drop(sender);

    while app.is_running() {
        app.draw();
        app.present(&mut out)?;
        let event = receiver.recv()?;
        app.handle_loop(event);
    }

    guard.restore(&mut out)?;
    Ok(())
}

fn load_settings() -> Settings {
    match settings::load() {
        Ok(settings) => settings,
        Err(error) => {
            eprintln!("musicwifi-cli: {error}");
            Settings::default()
        }
    }
}

fn require_tty() -> Result<(), Box<dyn StdError>> {
    if !stdin().is_terminal() || !stdout().is_terminal() {
        let message = "нужен терминал на stdin и stdout";
        return Err(IoError::new(ErrorKind::NotConnected, message).into());
    }
    Ok(())
}
