//! Saving a note's text only if no other cast saved it since this one read it.

use rusqlite::{OptionalExtension, params};

use super::{NoteStore, StoredNote, note_from_row, now};

/// What `NoteStore::save_text` did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SaveOutcome {
    /// Written; the note's new `updated_at` and `revision`.
    Saved { updated_at: i64, revision: i64 },
    /// Another cast saved the note first; nothing was written. `theirs` is what is stored now.
    Conflict { theirs: StoredNote },
    /// The note's row is gone (another cast deleted it).
    Gone,
}

impl NoteStore {
    /// Replaces note `id`'s title and text, but only if its `revision` is still `expected_revision`
    /// (the one this cast last read or saved).
    pub fn save_text(&self, id: i64, title: &str, body: &str, expected_revision: i64) -> rusqlite::Result<SaveOutcome> {
        let now = now();
        let changed = self.connection.execute(
            "UPDATE notes SET title = ?1, body = ?2, updated_at = ?3, revision = revision + 1
             WHERE id = ?4 AND revision = ?5",
            params![title, body, now, id, expected_revision],
        )?;
        if changed > 0 {
            return Ok(SaveOutcome::Saved { updated_at: now, revision: expected_revision + 1 });
        }
        Ok(match self.get(id)? {
            Some(theirs) => SaveOutcome::Conflict { theirs },
            None => SaveOutcome::Gone,
        })
    }

    /// Note `id` as stored now, with its tags; `None` if it is gone.
    pub fn get(&self, id: i64) -> rusqlite::Result<Option<StoredNote>> {
        let note = self
            .connection
            .query_row(
                "SELECT id, title, body, created_at, updated_at, notebook_id, pinned, status, deleted_at, revision
                 FROM notes WHERE id = ?1",
                [id],
                note_from_row,
            )
            .optional()?;
        let Some(mut note) = note else { return Ok(None) };
        note.tag_ids = self
            .connection
            .prepare("SELECT tag_id FROM note_tags WHERE note_id = ?1 ORDER BY tag_id")?
            .query_map([id], |row| row.get(0))?
            .collect::<rusqlite::Result<_>>()?;
        Ok(Some(note))
    }

    /// Stores a new note with `note`'s notebook, tags and text, titled `"<title> <suffix>"`
    /// (just `suffix` if untitled): where the text that lost a conflict is kept. Not pinned, no status.
    pub fn create_conflict_copy(&self, note: &StoredNote, suffix: &str) -> rusqlite::Result<StoredNote> {
        let title = format!("{} {suffix}", note.title).trim().to_string();
        let transaction = self.connection.unchecked_transaction()?;
        let now = now();
        transaction.execute(
            "INSERT INTO notes (title, body, created_at, updated_at, notebook_id)
             VALUES (?1, ?2, ?3, ?3, (SELECT id FROM notebooks WHERE id = ?4))",
            params![title, note.body, now, note.notebook_id],
        )?;
        let id = transaction.last_insert_rowid();
        for tag_id in &note.tag_ids {
            transaction.execute(
                "INSERT INTO note_tags (note_id, tag_id) SELECT ?1, id FROM tags WHERE id = ?2",
                params![id, tag_id],
            )?;
        }
        transaction.commit()?;
        self.get(id)?.ok_or(rusqlite::Error::QueryReturnedNoRows)
    }

    /// Changes whenever another connection (another cast) committed a write since the last call
    /// on this one; this connection's own writes leave it alone.
    pub fn data_version(&self) -> rusqlite::Result<i64> {
        self.connection.pragma_query_value(None, "data_version", |row| row.get(0))
    }
}
