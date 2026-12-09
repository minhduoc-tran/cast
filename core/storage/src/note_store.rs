//! Notes: the `Notes` window's notes, in SQLite (`notes-library.db` next to
//! the settings file), one row each. A note is a title and a text plus a
//! notebook, a pin, a status, tags and, once deleted, a place in the Trash.

mod note_conflict_safe_save;
mod note_library_import;
#[cfg(test)]
mod note_conflict_tests;
#[cfg(test)]
mod note_migration_tests;
mod note_recreate;
mod note_schema;
#[cfg(test)]
mod note_store_tests;
mod note_title_split;
mod note_trash_queries;
mod notebook_queries;
#[cfg(test)]
mod notebook_tree_tests;
mod status_queries;
#[cfg(test)]
mod status_tests;
mod tag_queries;

use std::collections::HashMap;
use std::path::Path;

use rusqlite::{Connection, Row, params};

use crate::sqlite_setup::{self, now};
use note_schema::{SCHEMA, SCHEMA_VERSION};
pub use note_conflict_safe_save::SaveOutcome;
pub use status_queries::{BUILTIN_STATUS_COUNT, StoredStatus};
pub use notebook_queries::StoredNotebook;
pub use tag_queries::StoredTag;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredNote {
    pub id: i64,
    /// Empty: untitled.
    pub title: String,
    pub body: String,
    /// Unix seconds.
    pub created_at: i64,
    /// Unix seconds, of the last edit of the text (not of pin, status, notebook or tags).
    pub updated_at: i64,
    /// `None`: the Inbox.
    pub notebook_id: Option<i64>,
    pub pinned: bool,
    /// A `StoredStatus` id; 0: no status (also what an unknown id reads as).
    pub status: i64,
    pub tag_ids: Vec<i64>,
    /// Unix seconds it went to the Trash; `None`: not in the Trash.
    pub deleted_at: Option<i64>,
    /// Counts the saves of the text; `save_text` compares it to spot another cast's edit.
    pub revision: i64,
}

pub struct NoteStore {
    connection: Connection,
}

impl NoteStore {
    /// Opens (or creates, with its folder) the database at `path`.
    pub fn open(path: &Path) -> rusqlite::Result<Self> {
        Self::set_up(sqlite_setup::open_file(path)?)
    }

    /// Opens the library at `path`; if there is none yet, it starts as a
    /// migrated copy of the older `legacy` database (which is left untouched).
    pub fn open_importing(path: &Path, legacy: &Path) -> rusqlite::Result<Self> {
        note_library_import::import_if_missing(path, legacy)?;
        Self::open(path)
    }

    pub fn open_in_memory() -> rusqlite::Result<Self> {
        Self::set_up(Connection::open_in_memory()?)
    }

    fn set_up(connection: Connection) -> rusqlite::Result<Self> {
        let connection =
            sqlite_setup::set_up_with_migration(connection, SCHEMA, SCHEMA_VERSION, note_schema::migrate)?;
        // An older cast deletes notes without cascading to their tag links.
        connection.execute("DELETE FROM note_tags WHERE note_id NOT IN (SELECT id FROM notes)", [])?;
        Ok(Self { connection })
    }

    /// Every note, trashed ones too: pinned first, then the last edited first.
    pub fn list(&self) -> rusqlite::Result<Vec<StoredNote>> {
        let mut links: HashMap<i64, Vec<i64>> = HashMap::new();
        let mut statement = self.connection.prepare("SELECT note_id, tag_id FROM note_tags ORDER BY tag_id")?;
        for link in statement.query_map([], |row| Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?)))? {
            let (note_id, tag_id) = link?;
            links.entry(note_id).or_default().push(tag_id);
        }
        let mut statement = self.connection.prepare(&format!(
            "SELECT {NOTE_COLUMNS} FROM notes ORDER BY pinned DESC, updated_at DESC, id DESC"
        ))?;
        let rows = statement.query_map([], note_from_row)?;
        let mut notes = rows.collect::<rusqlite::Result<Vec<_>>>()?;
        for note in &mut notes {
            note.tag_ids = links.remove(&note.id).unwrap_or_default();
        }
        Ok(notes)
    }

    /// A new, empty note in `notebook_id` (`None`: the Inbox).
    pub fn create(&self, notebook_id: Option<i64>) -> rusqlite::Result<StoredNote> {
        let now = now();
        self.connection.execute(
            "INSERT INTO notes (title, body, created_at, updated_at, notebook_id) VALUES ('', '', ?1, ?1, ?2)",
            params![now, notebook_id],
        )?;
        Ok(StoredNote {
            id: self.connection.last_insert_rowid(),
            title: String::new(),
            body: String::new(),
            created_at: now,
            updated_at: now,
            notebook_id,
            pinned: false,
            status: 0,
            tag_ids: Vec::new(),
            deleted_at: None,
            revision: 0,
        })
    }

    /// Replaces note `id`'s title; returns its new `updated_at`. Errors with `is_note_gone` if
    /// the note is no longer there (another cast deleted it).
    pub fn save_title(&self, id: i64, title: &str) -> rusqlite::Result<i64> {
        let now = now();
        let sql = "UPDATE notes SET title = ?1, updated_at = ?2, revision = revision + 1 WHERE id = ?3";
        let changed = self.connection.execute(sql, params![title, now, id])?;
        expect_a_row(changed).map(|()| now)
    }

    /// Replaces note `id`'s text; returns its new `updated_at`. Errors like `save_title`.
    pub fn save(&self, id: i64, body: &str) -> rusqlite::Result<i64> {
        let now = now();
        let sql = "UPDATE notes SET body = ?1, updated_at = ?2, revision = revision + 1 WHERE id = ?3";
        let changed = self.connection.execute(sql, params![body, now, id])?;
        expect_a_row(changed).map(|()| now)
    }

    /// The setters below leave `updated_at` alone: only the text is an edit.
    pub fn set_pinned(&self, id: i64, pinned: bool) -> rusqlite::Result<()> {
        self.connection.execute("UPDATE notes SET pinned = ?1 WHERE id = ?2", params![pinned, id])?;
        Ok(())
    }

    /// `None` moves the note to the Inbox.
    pub fn set_notebook(&self, id: i64, notebook_id: Option<i64>) -> rusqlite::Result<()> {
        self.connection.execute("UPDATE notes SET notebook_id = ?1 WHERE id = ?2", params![notebook_id, id])?;
        Ok(())
    }

    /// Drops the notes outside the Trash with no title and no text (blank lines and spaces only)
    /// last edited at least `older_than_secs` ago: a younger one may be another cast's new note.
    pub fn delete_empty(&self, older_than_secs: i64) -> rusqlite::Result<usize> {
        self.connection.execute(
            "DELETE FROM notes WHERE deleted_at IS NULL AND updated_at <= ?1
               AND trim(title, ' ' || char(9) || char(10) || char(13)) = ''
               AND trim(body, ' ' || char(9) || char(10) || char(13)) = ''",
            params![now() - older_than_secs],
        )
    }

    /// Removes the note for good. `false` if there was no such note.
    pub fn delete(&self, id: i64) -> rusqlite::Result<bool> {
        Ok(self.connection.execute("DELETE FROM notes WHERE id = ?1", params![id])? > 0)
    }
}

/// The columns `note_from_row` reads, in order; a status no `statuses` row has (a newer cast's) reads as 0.
const NOTE_COLUMNS: &str = "id, title, body, created_at, updated_at, notebook_id, pinned,
     CASE WHEN status IN (SELECT id FROM statuses) THEN status ELSE 0 END, deleted_at, revision";

/// How old a blank note must be for `delete_empty` on open to drop it.
pub const EMPTY_NOTE_GRACE_SECS: i64 = 10 * 60;

/// Whether `error` from `save` or `save_title` means the note's row is gone.
pub fn is_note_gone(error: &rusqlite::Error) -> bool {
    matches!(error, rusqlite::Error::StatementChangedRows(0))
}

fn expect_a_row(changed: usize) -> rusqlite::Result<()> {
    if changed == 0 { Err(rusqlite::Error::StatementChangedRows(0)) } else { Ok(()) }
}

/// Columns in `list`'s order; the tags are filled in afterwards.
fn note_from_row(row: &Row) -> rusqlite::Result<StoredNote> {
    Ok(StoredNote {
        id: row.get(0)?,
        title: row.get(1)?,
        body: row.get(2)?,
        created_at: row.get(3)?,
        updated_at: row.get(4)?,
        notebook_id: row.get(5)?,
        pinned: row.get(6)?,
        status: row.get(7)?,
        tag_ids: Vec::new(),
        deleted_at: row.get(8)?,
        revision: row.get(9)?,
    })
}
