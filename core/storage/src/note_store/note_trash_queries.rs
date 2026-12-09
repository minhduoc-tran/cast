//! `NoteStore`'s Trash: a trashed note keeps its row, flagged with the time.

use rusqlite::params;

use super::NoteStore;
use crate::sqlite_setup::now;

impl NoteStore {
    /// Moves the note to the Trash (`updated_at` is left alone). `false` if there was no such note.
    pub fn trash(&self, id: i64) -> rusqlite::Result<bool> {
        let moved = self.connection.execute(
            "UPDATE notes SET deleted_at = ?1 WHERE id = ?2 AND deleted_at IS NULL",
            params![now(), id],
        )?;
        Ok(moved > 0)
    }

    /// Takes the note out of the Trash, into its notebook, or the Inbox if that
    /// notebook is gone. `false` if there was no such trashed note.
    pub fn restore(&self, id: i64) -> rusqlite::Result<bool> {
        let moved = self.connection.execute(
            "UPDATE notes SET deleted_at = NULL WHERE id = ?1 AND deleted_at IS NOT NULL",
            params![id],
        )?;
        Ok(moved > 0)
    }

    /// Removes every trashed note for good; how many.
    pub fn empty_trash(&self) -> rusqlite::Result<usize> {
        self.connection.execute("DELETE FROM notes WHERE deleted_at IS NOT NULL", [])
    }
}
