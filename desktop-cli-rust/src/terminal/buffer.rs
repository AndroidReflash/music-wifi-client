use crossterm::style::Color;
use unicode_width::UnicodeWidthChar;

use super::cell::Cell;

pub struct Buffer {
    width: u16,
    height: u16,
    cells: Vec<Cell>,
}

impl Buffer {
    pub fn new(width: u16, height: u16) -> Self {
        Self {
            width,
            height,
            cells: blank_cells(width, height),
        }
    }

    pub fn width(&self) -> u16 {
        self.width
    }

    pub fn height(&self) -> u16 {
        self.height
    }

    pub fn resize(&mut self, width: u16, height: u16) {
        self.width = width;
        self.height = height;
        self.cells = blank_cells(width, height);
    }

    pub fn cell(&self, x: u16, y: u16) -> Cell {
        let index = usize::from(y) * usize::from(self.width) + usize::from(x);
        self.cells[index]
    }

    pub fn clear(&mut self) {
        for cell in &mut self.cells {
            *cell = Cell::blank();
        }
    }

    pub fn put(&mut self, x: u16, y: u16, cell: Cell) {
        if x >= self.width || y >= self.height {
            return;
        }
        let index = usize::from(y) * usize::from(self.width) + usize::from(x);
        self.cells[index] = cell;
    }

    pub fn fill(
        &mut self,
        x: u16,
        y: u16,
        width: u16,
        height: u16,
        cell: Cell,
    ) {
        for row in 0..height {
            for column in 0..width {
                self.put(x.saturating_add(column), y.saturating_add(row), cell);
            }
        }
    }

    pub fn write_text(
        &mut self,
        x: u16,
        y: u16,
        text: &str,
        fg: Color,
        bg: Color,
        max_width: u16,
    ) {
        let base = Cell::new(' ', fg, bg);
        let mut used: u16 = 0;
        for ch in text.chars() {
            let width = ch.width().unwrap_or(0);
            let width = u16::try_from(width).unwrap_or(u16::MAX);
            if width == 0 {
                continue;
            }
            if used.saturating_add(width) > max_width {
                break;
            }
            let offset = used;
            self.put(
                x.saturating_add(offset),
                y,
                Cell { ch, ..base },
            );
            if width > 1 {
                let fill = Cell { ch: ' ', ..base };
                let mut extra: u16 = 1;
                while extra < width {
                    self.put(
                        x.saturating_add(offset).saturating_add(extra),
                        y,
                        fill,
                    );
                    extra = extra.saturating_add(1);
                }
            }
            used = used.saturating_add(width);
        }
    }

    pub fn copy_from(&mut self, other: &Self) {
        self.width = other.width;
        self.height = other.height;
        self.cells.clear();
        self.cells.extend_from_slice(&other.cells);
    }
}

fn blank_cells(width: u16, height: u16) -> Vec<Cell> {
    let count = usize::from(width) * usize::from(height);
    vec![Cell::blank(); count]
}
