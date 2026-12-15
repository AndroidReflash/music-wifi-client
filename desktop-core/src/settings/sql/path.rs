use std::fs::create_dir_all;
use std::path::{Path, PathBuf};

use rusqlite::Connection;

use super::error::{from_io, from_sql, SettingsDbError};

pub fn settings_db_path() -> Result<PathBuf, SettingsDbError> {
    let executable = std::env::current_exe().map_err(from_io)?;
    let directory = executable
        .parent()
        .ok_or(SettingsDbError::NoParent)?;
    Ok(directory.join("database").join("settings.db"))
}

pub fn open(path: &Path) -> Result<Connection, SettingsDbError> {
    if let Some(directory) = path.parent() {
        create_dir_all(directory).map_err(from_io)?;
    }
    let connection = Connection::open(path).map_err(from_sql)?;
    connection
        .execute_batch(
            "CREATE TABLE IF NOT EXISTS settings (
                key TEXT PRIMARY KEY NOT NULL,
                value TEXT NOT NULL
            );",
        )
        .map_err(from_sql)?;
    Ok(connection)
}

pub fn open_default() -> Result<Connection, SettingsDbError> {
    open(&settings_db_path()?)
}
