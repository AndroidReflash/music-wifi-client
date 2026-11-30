use std::collections::BTreeSet;
use std::fmt;
use std::str::FromStr;

use iced_core::keyboard::key::Code;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::physical::PhysicalKeyId;

/// Максимальное число клавиш в одном сочетании.
pub const MAX_COMBO_KEYS: usize = 3;

/// Назначенное нажатие: множество из 1..=[MAX_COMBO_KEYS] клавиш, зажатых одновременно.
///
/// Произвольные клавиши в любом порядке, включая клавиши-модификаторы: отдельной роли у
/// Ctrl/Alt/Shift/Win нет, это обычные клавиши. Левый и правый вариант клавиши различаются
/// (`ControlLeft` и `ControlRight` — разные идентификаторы). Порядок нажатия не важен;
/// сочетание срабатывает при точном совпадении набора зажатых клавиш.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct HotkeyBinding {
    keys: BTreeSet<PhysicalKeyId>,
}

impl HotkeyBinding {
    /// Собирает сочетание. `None`, если клавиш нет или больше [MAX_COMBO_KEYS].
    pub fn new(keys: impl IntoIterator<Item = PhysicalKeyId>) -> Option<Self> {
        let keys: BTreeSet<PhysicalKeyId> = keys.into_iter().collect();

        if keys.is_empty() || keys.len() > MAX_COMBO_KEYS {
            return None;
        }

        Some(Self { keys })
    }

    /// Сочетание из одной клавиши.
    pub fn single(key: PhysicalKeyId) -> Self {
        Self::new([key]).expect("one key is a valid combination")
    }

    pub fn keys(&self) -> &BTreeSet<PhysicalKeyId> {
        &self.keys
    }
}

impl fmt::Display for HotkeyBinding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut parts = Vec::with_capacity(self.keys.len());

        for key in &self.keys {
            parts.push(key.to_string());
        }

        f.write_str(&parts.join("+"))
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

            // Старый формат сохранённых настроек: модификаторы были отдельными флагами
            // `ctrl`/`alt`/`shift`, а не клавишами. Читаем их как левые клавиши-модификаторы.
            let key = match part.to_ascii_lowercase().as_str() {
                "ctrl" => PhysicalKeyId::Code(Code::ControlLeft),
                "alt" => PhysicalKeyId::Code(Code::AltLeft),
                "shift" => PhysicalKeyId::Code(Code::ShiftLeft),
                _ => PhysicalKeyId::from_str(part)
                    .map_err(|_| HotkeyParseError::UnknownKey(part.to_owned()))?,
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

impl Serialize for HotkeyBinding {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for HotkeyBinding {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        Self::from_str(&value).map_err(serde::de::Error::custom)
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
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("пустая комбинация"),
            Self::UnknownKey(key) => write!(f, "неизвестная клавиша: {key}"),
            Self::TooManyKeys => write!(f, "больше {MAX_COMBO_KEYS} клавиш в комбинации"),
            Self::MissingKey => f.write_str("в комбинации нет клавиши"),
        }
    }
}

impl std::error::Error for HotkeyParseError {}
