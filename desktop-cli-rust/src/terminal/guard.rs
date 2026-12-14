use std::io::{Error, Result, Write, stdout};

use crossterm::cursor::{Hide, Show};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen,
    LeaveAlternateScreen,
};

pub struct TerminalGuard {
    active: bool,
}

impl TerminalGuard {
    pub fn enter(out: &mut impl Write) -> Result<Self> {
        enable_raw_mode()?;
        let entered = execute!(out, EnterAlternateScreen, Hide);
        if let Err(error) = entered {
            if let Err(restore) = disable_raw_mode() {
                let message = format!(
                    "{error}; raw-режим не снят: {restore}"
                );
                return Err(Error::new(error.kind(), message));
            }
            return Err(error);
        }
        Ok(Self { active: true })
    }

    pub fn restore(&mut self, out: &mut impl Write) -> Result<()> {
        if !self.active {
            return Ok(());
        }
        execute!(out, Show, LeaveAlternateScreen)?;
        disable_raw_mode()?;
        self.active = false;
        Ok(())
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        if !self.active {
            return;
        }
        let mut out = stdout();
        if let Err(error) = self.restore(&mut out) {
            eprintln!("musicwifi-cli: терминал не восстановлен: {error}");
        }
    }
}
