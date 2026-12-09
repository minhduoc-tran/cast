//! The first open of `notes-library.db`: it starts as a copy of the older
//! `notes.db`, brought to the current schema. `notes.db` is only ever read,
//! so a cast that still uses it keeps working (and keeps its own notes).

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::time::Duration;

use rusqlite::backup::Backup;
use rusqlite::{Connection, OpenFlags};

use super::NoteStore;

/// Does nothing unless `library` is missing and `legacy` exists. The copy is
/// made beside `library` (one per process) and linked into place, so a crash
/// leaves no half-written library. Linking fails if the file is already
/// there: when two casts import at once, the first one's library is kept.
pub(super) fn import_if_missing(library: &Path, legacy: &Path) -> rusqlite::Result<()> {
    if library.exists() || !legacy.exists() {
        return Ok(());
    }
    let copy = with_suffix(library, &format!(".tmp-{}", std::process::id()));
    remove_database_files(&copy)?;
    let result = copy_and_migrate(legacy, &copy).and_then(|()| link_into_place(&copy, library));
    // The library has its own link now (or the other cast's); best effort.
    let _ = remove_database_files(&copy);
    result
}

fn copy_and_migrate(legacy: &Path, copy: &Path) -> rusqlite::Result<()> {
    {
        let source = Connection::open_with_flags(legacy, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        let mut target = Connection::open(copy)?;
        Backup::new(&source, &mut target)?.run_to_completion(256, Duration::ZERO, None)?;
    }
    // Opening migrates it; closing folds the write-ahead log back into the file.
    let store = NoteStore::open(copy)?;
    store.connection.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))?;
    Ok(())
}

/// Gives `copy` a second name, `library`; a library already there is kept.
pub(super) fn link_into_place(copy: &Path, library: &Path) -> rusqlite::Result<()> {
    match std::fs::hard_link(copy, library) {
        Err(error) if error.kind() != std::io::ErrorKind::AlreadyExists => Err(io_error(error)),
        _ => Ok(()),
    }
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name: OsString = path.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

fn remove_database_files(path: &Path) -> rusqlite::Result<()> {
    for suffix in ["", "-wal", "-shm"] {
        match std::fs::remove_file(with_suffix(path, suffix)) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(io_error(error)),
        }
    }
    Ok(())
}

fn io_error(error: std::io::Error) -> rusqlite::Error {
    rusqlite::Error::ToSqlConversionFailure(Box::new(error))
}
