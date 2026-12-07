//! Notes: the `Notes` window's plain-text notes, in SQLite (`notes.db` next
//! to the settings file), one row each. A note is only its text: the first
//! line is its title, as in Apple Notes.

use std::path::Path;

use rusqlite::{Connection, params};

use crate::sqlite_setup::{self, now};

/// `PRAGMA user_version` of the schema below; bump it with a migration.
const SCHEMA_VERSION: i64 = 1;

const SCHEMA: &str = "
    CREATE TABLE IF NOT EXISTS notes (
        id         INTEGER PRIMARY KEY,
        body       TEXT    NOT NULL,
        created_at INTEGER NOT NULL,
        updated_at INTEGER NOT NULL
    );
";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredNote {
    pub id: i64,
    pub body: String,
    /// Unix seconds.
    pub created_at: i64,
    /// Unix seconds, of the last edit.
    pub updated_at: i64,
}

pub struct NoteStore {
    connection: Connection,
}

impl NoteStore {
    /// Opens (or creates, with its folder) the database at `path`.
    pub fn open(path: &Path) -> rusqlite::Result<Self> {
        Self::set_up(sqlite_setup::open_file(path)?)
    }

    pub fn open_in_memory() -> rusqlite::Result<Self> {
        Self::set_up(Connection::open_in_memory()?)
    }

    fn set_up(connection: Connection) -> rusqlite::Result<Self> {
        Ok(Self { connection: sqlite_setup::set_up(connection, SCHEMA, SCHEMA_VERSION)? })
    }

    /// Every note, the last edited first.
    pub fn list(&self) -> rusqlite::Result<Vec<StoredNote>> {
        let mut statement = self
            .connection
            .prepare("SELECT id, body, created_at, updated_at FROM notes ORDER BY updated_at DESC, id DESC")?;
        let rows = statement.query_map([], |row| {
            Ok(StoredNote { id: row.get(0)?, body: row.get(1)?, created_at: row.get(2)?, updated_at: row.get(3)? })
        })?;
        rows.collect()
    }

    /// A new, empty note.
    pub fn create(&self) -> rusqlite::Result<StoredNote> {
        let now = now();
        self.connection
            .execute("INSERT INTO notes (body, created_at, updated_at) VALUES ('', ?1, ?1)", params![now])?;
        Ok(StoredNote { id: self.connection.last_insert_rowid(), body: String::new(), created_at: now, updated_at: now })
    }

    /// Replaces note `id`'s text; returns its new `updated_at`.
    pub fn save(&self, id: i64, body: &str) -> rusqlite::Result<i64> {
        let now = now();
        self.connection.execute("UPDATE notes SET body = ?1, updated_at = ?2 WHERE id = ?3", params![body, now, id])?;
        Ok(now)
    }

    /// Drops every note with no text (blank lines and spaces only).
    pub fn delete_empty(&self) -> rusqlite::Result<usize> {
        self.connection.execute(
            "DELETE FROM notes WHERE trim(body, ' ' || char(9) || char(10) || char(13)) = ''",
            [],
        )
    }

    /// `false` if there was no such note.
    pub fn delete(&self, id: i64) -> rusqlite::Result<bool> {
        Ok(self.connection.execute("DELETE FROM notes WHERE id = ?1", params![id])? > 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_save_list_and_delete() {
        let store = NoteStore::open_in_memory().unwrap();
        let shopping = store.create().unwrap();
        let ideas = store.create().unwrap();
        assert_eq!(shopping.body, "");
        store.save(shopping.id, "Đi chợ\ntrứng, sữa").unwrap();
        let notes = store.list().unwrap();
        // Same second: the later id first.
        assert_eq!(notes.iter().map(|note| note.id).collect::<Vec<_>>(), [ideas.id, shopping.id]);
        assert_eq!(notes[1].body, "Đi chợ\ntrứng, sữa");
        assert!(store.delete(ideas.id).unwrap());
        assert!(!store.delete(ideas.id).unwrap());
        assert_eq!(store.list().unwrap().len(), 1);
        let blank = store.create().unwrap();
        store.save(blank.id, " \n\t\r\n").unwrap();
        assert_eq!(store.delete_empty().unwrap(), 1);
        assert_eq!(store.list().unwrap().iter().map(|note| note.id).collect::<Vec<_>>(), [shopping.id]);
    }

    #[test]
    fn a_file_keeps_its_notes_across_opens() {
        let folder = std::env::temp_dir().join(format!("cast-notes-{}", std::process::id()));
        let path = folder.join("nested").join("notes.db");
        let store = NoteStore::open(&path).unwrap();
        let note = store.create().unwrap();
        store.save(note.id, "ghi chú").unwrap();
        drop(store);
        assert_eq!(NoteStore::open(&path).unwrap().list().unwrap()[0].body, "ghi chú");
        let _ = std::fs::remove_dir_all(folder);
    }
}
