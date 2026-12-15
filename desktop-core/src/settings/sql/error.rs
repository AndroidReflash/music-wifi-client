use std::fmt;
use std::io;

#[derive(Debug)]
pub enum SettingsDbError {
    Io(io::Error),
    Sql(rusqlite::Error),
    NoParent,
}

impl fmt::Display for SettingsDbError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => {
                write!(f, "ошибка файла настроек: {error}")
            }
            Self::Sql(error) => {
                write!(f, "ошибка БД настроек: {error}")
            }
            Self::NoParent => {
                f.write_str("у исполняемого файла нет каталога")
            }
        }
    }
}

pub fn from_io(error: io::Error) -> SettingsDbError {
    SettingsDbError::Io(error)
}

pub fn from_sql(error: rusqlite::Error) -> SettingsDbError {
    SettingsDbError::Sql(error)
}
