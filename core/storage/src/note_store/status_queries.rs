//! `NoteStore`'s statuses: the four built-in progress markers plus the ones the user adds.

use rusqlite::params;

use super::NoteStore;

/// Ids `1..=BUILTIN_STATUS_COUNT` are the built-ins (Active, On Hold, Completed, Dropped).
pub const BUILTIN_STATUS_COUNT: i64 = 4;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredStatus {
    pub id: i64,
    /// Empty: a built-in still showing its localized name.
    pub name: String,
    /// Index into the UI's tag palette; `None`: the built-in's own glyph.
    pub color: Option<u8>,
    pub position: i64,
    pub builtin: bool,
}

impl NoteStore {
    /// Every status, by position.
    pub fn list_statuses(&self) -> rusqlite::Result<Vec<StoredStatus>> {
        let mut statement =
            self.connection.prepare("SELECT id, name, color, position FROM statuses ORDER BY position, id")?;
        let rows = statement.query_map([], |row| {
            let id: i64 = row.get(0)?;
            Ok(StoredStatus {
                id,
                name: row.get(1)?,
                color: row.get(2)?,
                position: row.get(3)?,
                builtin: id <= BUILTIN_STATUS_COUNT,
            })
        })?;
        rows.collect()
    }

    /// Adds a status after the last one; its id is above the built-ins'.
    pub fn create_status(&self, name: &str, color: u8) -> rusqlite::Result<StoredStatus> {
        let transaction = self.connection.unchecked_transaction()?;
        // Ids only grow past the built-ins, even if the table is somehow missing rows.
        transaction.execute(
            "INSERT INTO statuses (id, name, color, position)
             SELECT max(?1, (SELECT ifnull(max(id), 0) FROM statuses)) + 1, ?2, ?3,
                    (SELECT ifnull(max(position), 0) FROM statuses) + 1",
            params![BUILTIN_STATUS_COUNT, name, color],
        )?;
        let id = transaction.last_insert_rowid();
        let position = transaction.query_row("SELECT position FROM statuses WHERE id = ?1", [id], |row| row.get(0))?;
        transaction.commit()?;
        Ok(StoredStatus { id, name: name.to_string(), color: Some(color), position, builtin: false })
    }

    /// `false` if there was no such status. A built-in stores the name it is renamed to.
    pub fn rename_status(&self, id: i64, name: &str) -> rusqlite::Result<bool> {
        Ok(self.connection.execute("UPDATE statuses SET name = ?1 WHERE id = ?2", params![name, id])? > 0)
    }

    /// `false` if there was no such status.
    pub fn set_status_color(&self, id: i64, color: u8) -> rusqlite::Result<bool> {
        Ok(self.connection.execute("UPDATE statuses SET color = ?1 WHERE id = ?2", params![color, id])? > 0)
    }

    /// Custom statuses only; its notes go back to no status. `false` for a built-in or no such status.
    pub fn delete_status(&self, id: i64) -> rusqlite::Result<bool> {
        if id <= BUILTIN_STATUS_COUNT {
            return Ok(false);
        }
        let transaction = self.connection.unchecked_transaction()?;
        transaction.execute("UPDATE notes SET status = 0 WHERE status = ?1", params![id])?;
        let removed = transaction.execute("DELETE FROM statuses WHERE id = ?1", params![id])? > 0;
        transaction.commit()?;
        Ok(removed)
    }

    /// 0 clears it. Like `set_pinned`, leaves `updated_at` alone.
    pub fn set_status(&self, note_id: i64, status_id: i64) -> rusqlite::Result<()> {
        self.connection.execute("UPDATE notes SET status = ?1 WHERE id = ?2", params![status_id, note_id])?;
        Ok(())
    }
}
