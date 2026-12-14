use std::io;
use std::sync::mpsc::Sender;
use std::thread::{self, JoinHandle};

use crossterm::event;

use crate::event::LoopEvent;

pub fn spawn(sender: Sender<LoopEvent>) -> io::Result<JoinHandle<()>> {
    thread::Builder::new()
        .name("musicwifi-cli-input".to_owned())
        .spawn(move || read_loop(sender))
}

fn read_loop(sender: Sender<LoopEvent>) {
    loop {
        match event::read() {
            Ok(event) => {
                if sender.send(LoopEvent::Input(event)).is_err() {
                    return;
                }
            }
            Err(error) => {
                let message = error.to_string();
                drop(sender.send(LoopEvent::InputFailed(message)));
                return;
            }
        }
    }
}
