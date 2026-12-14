use std::sync::mpsc::{SendError, Sender};

use super::Wakeup;

pub struct NoticeTx<T> {
    inner: Sender<T>,
    wake: Wakeup,
}

impl<T> Clone for NoticeTx<T> {
    fn clone(&self) -> Self {
        Self {
            inner: self.inner.clone(),
            wake: self.wake.clone(),
        }
    }
}

impl<T> NoticeTx<T> {
    pub fn new(inner: Sender<T>, wake: Wakeup) -> Self {
        Self { inner, wake }
    }

    pub fn send(&self, value: T) -> Result<(), SendError<T>> {
        let result = self.inner.send(value);
        (self.wake)();
        result
    }

    pub fn send_silent(&self, value: T) -> Result<(), SendError<T>> {
        self.inner.send(value)
    }
}
