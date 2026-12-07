//! What every cast database shares: where it opens, how it is tuned, and
//! the clock its rows are stamped with.

use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use rusqlite::Connection;

/// Opens (or creates, with its folder) the database at `path`.
pub(crate) fn open_file(path: &Path) -> rusqlite::Result<Connection> {
    if let Some(folder) = path.parent() {
        // A failure here shows up as the open's own error just below.
        let _ = std::fs::create_dir_all(folder);
    }
    Connection::open(path)
}

/// Tunes `connection`, creates `schema`'s tables and marks them as
/// `schema_version` (`PRAGMA user_version`; bump it with a migration).
pub(crate) fn set_up(connection: Connection, schema: &str, schema_version: i64) -> rusqlite::Result<Connection> {
    // WAL + NORMAL: a row saved on the UI thread costs no fsync wait.
    connection.pragma_update(None, "journal_mode", "WAL")?;
    connection.pragma_update(None, "synchronous", "NORMAL")?;
    // The installed app and a dev build may write at the same moment.
    connection.busy_timeout(Duration::from_secs(2))?;
    connection.execute_batch(schema)?;
    // Never lowered: a newer cast's schema stays marked as such.
    let version: i64 = connection.pragma_query_value(None, "user_version", |row| row.get(0))?;
    if version < schema_version {
        connection.pragma_update(None, "user_version", schema_version)?;
    }
    Ok(connection)
}

/// Unix seconds.
pub(crate) fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_secs() as i64)
}
