use std::collections::BTreeSet;
use std::fmt;
use std::str::FromStr;

use iced_core::keyboard::key::Code;

use super::physical::PhysicalKeyId;

/// Максимальное число клавиш в одном сочетании.
pub const MAX_COMBO_KEYS: usize = 3;

/// Назначенное нажатие: множество из 1..=[MAX_COMBO_KEYS] клавиш, зажатых одновременно.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct HotkeyBinding {
    keys: BTreeSet<PhysicalKeyId>,
}

impl HotkeyBinding {
    pub fn new(
        keys: impl IntoIterator<Item = PhysicalKeyId>,
    ) -> Option<Self> {
        let keys: BTreeSet<PhysicalKeyId> = keys.into_iter().collect();
        if keys.is_empty() || keys.len() > MAX_COMBO_KEYS {
            return None;
        }
        Some(Self { keys })
    }

    pub fn single(key: PhysicalKeyId) -> Self {
        Self::new([key]).expect("one key is a valid combination")
    }

    pub fn keys(&self) -> &BTreeSet<PhysicalKeyId> {
        &self.keys
    }
}

impl fmt::Display for HotkeyBinding {
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        let mut parts = Vec::with_capacity(self.keys.len());
        for key in &self.keys {
            parts.push(key.to_string());
        }
        formatter.write_str(&parts.join("+"))
    }
}

impl FromStr for HotkeyBinding {
    type Err = HotkeyParseError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let mut keys = BTreeSet::new();
        for part in input.split('+') {
            let part = part.trim();
            if part.is_empty() {
                return Err(HotkeyParseError::Empty);
            }
            let key = match part.to_ascii_lowercase().as_str() {
                "ctrl" => PhysicalKeyId::Code(Code::ControlLeft),
                "alt" => PhysicalKeyId::Code(Code::AltLeft),
                "shift" => PhysicalKeyId::Code(Code::ShiftLeft),
                _ => PhysicalKeyId::from_str(part).map_err(
                    |_| {
                        HotkeyParseError::UnknownKey(
                            part.to_owned(),
                        )
                    },
                )?,
            };
            keys.insert(key);
            if keys.len() > MAX_COMBO_KEYS {
                return Err(HotkeyParseError::TooManyKeys);
            }
        }
        if keys.is_empty() {
            return Err(HotkeyParseError::MissingKey);
        }
        Ok(Self { keys })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HotkeyParseError {
    Empty,
    UnknownKey(String),
    TooManyKeys,
    MissingKey,
}

impl fmt::Display for HotkeyParseError {
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        match self {
            Self::Empty => {
                formatter.write_str("пустая комбинация")
            }
            Self::UnknownKey(key) => {
                write!(formatter, "неизвестная клавиша: {key}")
            }
            Self::TooManyKeys => write!(
                formatter,
                "больше {MAX_COMBO_KEYS} клавиш в комбинации"
            ),
            Self::MissingKey => {
                formatter.write_str("в комбинации нет клавиши")
            }
        }
    }
}

impl std::error::Error for HotkeyParseError {}
