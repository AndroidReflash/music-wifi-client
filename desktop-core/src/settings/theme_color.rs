use std::fmt;

use super::color_error::ColorError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThemeColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl ThemeColor {
    pub const CYAN: Self = Self {
        r: 0,
        g: 255,
        b: 255,
        a: 255,
    };

    pub const RED: Self = Self {
        r: 255,
        g: 0,
        b: 0,
        a: 255,
    };

    pub const GREEN: Self = Self {
        r: 0,
        g: 255,
        b: 0,
        a: 255,
    };

    pub const ORANGE: Self = Self {
        r: 255,
        g: 165,
        b: 0,
        a: 255,
    };

    pub const VIOLET: Self = Self {
        r: 180,
        g: 130,
        b: 255,
        a: 255,
    };

    pub fn parse(input: &str) -> Result<Self, ColorError> {
        let hex = input.strip_prefix('#').ok_or_else(|| {
            ColorError::new("цвет должен начинаться с #")
        })?;

        if hex.len() != 6 && hex.len() != 8 {
            return Err(ColorError::new(
                "ожидается #rrggbb или #rrggbbaa",
            ));
        }

        if !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err(ColorError::new(
                "цвет должен быть шестнадцатеричным",
            ));
        }

        let parse = |start: usize| {
            u8::from_str_radix(&hex[start..start + 2], 16)
                .map_err(|_| {
                    ColorError::new(
                        "цвет должен быть шестнадцатеричным",
                    )
                })
        };

        Ok(Self {
            r: parse(0)?,
            g: parse(2)?,
            b: parse(4)?,
            a: if hex.len() == 8 { parse(6)? } else { 255 },
        })
    }

    pub fn to_hex(self) -> String {
        if self.a == 255 {
            format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
        } else {
            format!(
                "#{:02x}{:02x}{:02x}{:02x}",
                self.r, self.g, self.b, self.a
            )
        }
    }

    pub fn rgba(self) -> (u8, u8, u8, u8) {
        (self.r, self.g, self.b, self.a)
    }
}

impl Default for ThemeColor {
    fn default() -> Self {
        Self::CYAN
    }
}

impl fmt::Display for ThemeColor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_hex())
    }
}
