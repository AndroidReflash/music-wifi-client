use crossterm::style::Color;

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
        let cell = Cell::new(' ', fg, bg);
        let chars = text.chars().take(usize::from(max_width));
        for (offset, ch) in chars.enumerate() {
            let offset = u16::try_from(offset).unwrap_or(u16::MAX);
            let cell = Cell { ch, ..cell };
            self.put(x.saturating_add(offset), y, cell);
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
