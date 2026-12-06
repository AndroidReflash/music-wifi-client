use std::sync::mpsc::{SendError, Sender};
use std::time::Duration;

use eframe::egui;

const REPAINT_INTERVAL: Duration = Duration::from_millis(10);

pub struct RepaintTx<T> {
    inner: Sender<T>,
    ctx: egui::Context,
}

impl<T> Clone for RepaintTx<T> {
    fn clone(&self) -> Self {
        Self { inner: self.inner.clone(), ctx: self.ctx.clone() }
    }
}

impl<T> RepaintTx<T> {
    pub fn new(inner: Sender<T>, ctx: egui::Context) -> Self {
        Self { inner, ctx }
    }

    pub fn send(&self, value: T) -> Result<(), SendError<T>> {
        let result = self.inner.send(value);
        self.ctx.request_repaint_after(REPAINT_INTERVAL);
        result
    }

    pub fn send_silent(&self, value: T) -> Result<(), SendError<T>> {
        self.inner.send(value)
    }
}
