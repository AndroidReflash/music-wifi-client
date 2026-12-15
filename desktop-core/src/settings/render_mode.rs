use std::fmt;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RenderMode {
    Ascii,
    Unicode,
    Braille,
}

impl RenderMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Ascii => "ascii",
            Self::Unicode => "unicode",
            Self::Braille => "braille",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Ascii => Self::Unicode,
            Self::Unicode => Self::Braille,
            Self::Braille => Self::Ascii,
        }
    }
}

impl Default for RenderMode {
    fn default() -> Self {
        Self::Unicode
    }
}

impl fmt::Display for RenderMode {
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        formatter.write_str(self.label())
    }
}

impl FromStr for RenderMode {
    type Err = ();

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.trim().to_ascii_lowercase().as_str() {
            "ascii" => Ok(Self::Ascii),
            "unicode" => Ok(Self::Unicode),
            "braille" => Ok(Self::Braille),
            _ => Err(()),
        }
    }
}
