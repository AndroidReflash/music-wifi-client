use std::io::{self, Write};

use crossterm::cursor::MoveTo;
use crossterm::queue;
use crossterm::style::{
    Color, Print, ResetColor, SetBackgroundColor, SetForegroundColor,
};

use super::buffer::Buffer;

pub struct Renderer {
    previous: Buffer,
    dirty: bool,
}

impl Renderer {
    pub fn new(width: u16, height: u16) -> Self {
        Self {
            previous: Buffer::new(width, height),
            dirty: true,
        }
    }

    pub fn invalidate(&mut self) {
        self.dirty = true;
    }

    pub fn present(
        &mut self,
        frame: &Buffer,
        out: &mut impl Write,
    ) -> io::Result<()> {
        if self.previous.width() != frame.width()
            || self.previous.height() != frame.height()
        {
            self.previous.resize(frame.width(), frame.height());
            self.dirty = true;
        }

        let full = self.dirty;
        let mut changed = false;
        let mut fg: Option<Color> = None;
        let mut bg: Option<Color> = None;

        for y in 0..frame.height() {
            for x in 0..frame.width() {
                let cell = frame.cell(x, y);
                if !full && cell == self.previous.cell(x, y) {
                    continue;
                }
                changed = true;
                queue!(out, MoveTo(x, y))?;
                if fg != Some(cell.fg) {
                    queue!(out, SetForegroundColor(cell.fg))?;
                    fg = Some(cell.fg);
                }
                if bg != Some(cell.bg) {
                    queue!(out, SetBackgroundColor(cell.bg))?;
                    bg = Some(cell.bg);
                }
                queue!(out, Print(cell.ch))?;
            }
        }

        if changed {
            queue!(out, ResetColor)?;
            out.flush()?;
        }

        self.previous.copy_from(frame);
        self.dirty = false;
        Ok(())
    }
}
