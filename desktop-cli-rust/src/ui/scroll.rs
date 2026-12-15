use crate::constants::{BOTTOM_BORDER, LIST_TOP};

pub fn list_rows(height: u16, hint_rows: u16) -> u16 {
    height.saturating_sub(
        LIST_TOP
            .saturating_add(hint_rows)
            .saturating_add(BOTTOM_BORDER),
    )
}

pub fn visible_start(current: usize, selected: usize, rows: u16) -> usize {
    if rows == 0 {
        return 0;
    }
    let rows = usize::from(rows);
    if selected < current {
        selected
    } else if selected >= current.saturating_add(rows) {
        selected.saturating_sub(rows - 1)
    } else {
        current
    }
}
