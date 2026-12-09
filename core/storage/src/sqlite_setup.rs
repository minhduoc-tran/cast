//! What every cast database shares: where it opens, how it is tuned, and
//! the clock its rows are stamped with.

use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use rusqlite::{Connection, Transaction, TransactionBehavior};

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
    set_up_with_migration(connection, schema, schema_version, |_, _| Ok(()))
}

/// Like `set_up`, but a database already marked with an older (non-zero)
/// version is first brought forward by `migrate(transaction, from_version)`.
/// All of it runs in one write transaction, so two processes opening the
/// same file at once migrate it only once.
pub(crate) fn set_up_with_migration(
    mut connection: Connection,
    schema: &str,
    schema_version: i64,
    migrate: fn(&Transaction, i64) -> rusqlite::Result<()>,
) -> rusqlite::Result<Connection> {
    // WAL + NORMAL: a row saved on the UI thread costs no fsync wait.
    connection.pragma_update(None, "journal_mode", "WAL")?;
    connection.pragma_update(None, "synchronous", "NORMAL")?;
    // Off while setting up: a table rebuild's DROP would otherwise act on the
    // rows that reference it. A no-op inside a transaction, so set around it.
    connection.pragma_update(None, "foreign_keys", false)?;
    // The installed app and a dev build may write at the same moment.
    connection.busy_timeout(Duration::from_secs(2))?;
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    // Read inside the lock: another process may have migrated since we opened.
    let version: i64 = transaction.pragma_query_value(None, "user_version", |row| row.get(0))?;
    let migrating = version > 0 && version < schema_version;
    if migrating {
        migrate(&transaction, version)?;
    }
    transaction.execute_batch(schema)?;
    if migrating && transaction.prepare("PRAGMA foreign_key_check")?.exists([])? {
        let code = rusqlite::ffi::SQLITE_CONSTRAINT_FOREIGNKEY;
        let message = "migration left rows that break a foreign key".to_string();
        return Err(rusqlite::Error::SqliteFailure(rusqlite::ffi::Error::new(code), Some(message)));
    }
    // Never lowered: a newer cast's schema stays marked as such.
    if version < schema_version {
        transaction.pragma_update(None, "user_version", schema_version)?;
    }
    transaction.commit()?;
    // Per connection: from here on deletes cascade and references hold.
    connection.pragma_update(None, "foreign_keys", true)?;
    Ok(connection)
}

/// Unix seconds.
pub(crate) fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_secs() as i64)
}
