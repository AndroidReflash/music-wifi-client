use crate::constants::{MILLIS_PER_SECOND, SECONDS_PER_MINUTE};

pub fn time(ms: u64) -> String {
    let total = ms / MILLIS_PER_SECOND;
    let minutes = total / SECONDS_PER_MINUTE;
    let seconds = total % SECONDS_PER_MINUTE;
    format!("{minutes:02}:{seconds:02}")
}

pub fn duration(ms: Option<u64>) -> String {
    match ms {
        Some(value) => time(value),
        None => "--:--".to_owned(),
    }
}
