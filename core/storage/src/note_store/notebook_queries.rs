//! `NoteStore`'s notebooks: a tree of folders, names unique within a parent.

use rusqlite::{TransactionBehavior, params};

use super::NoteStore;
use crate::sqlite_setup::now;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredNotebook {
    pub id: i64,
    pub name: String,
    /// `None`: at the top.
    pub parent_id: Option<i64>,
    /// A built-in icon's key; `None`: the default one.
    pub icon: Option<String>,
}

/// `id` and everything below it, as a `WITH` clause named `subtree`.
const SUBTREE: &str = "WITH RECURSIVE subtree(id) AS (
    SELECT ?1 UNION SELECT notebooks.id FROM notebooks JOIN subtree ON notebooks.parent_id = subtree.id)";

impl NoteStore {
    /// Every notebook at every level, by name (case-insensitive).
    pub fn list_notebooks(&self) -> rusqlite::Result<Vec<StoredNotebook>> {
        let mut statement = self.connection.prepare("SELECT id, name, parent_id, icon FROM notebooks ORDER BY name")?;
        let rows = statement.query_map([], |row| {
            Ok(StoredNotebook { id: row.get(0)?, name: row.get(1)?, parent_id: row.get(2)?, icon: row.get(3)? })
        })?;
        rows.collect()
    }

    /// Errors if `parent_id` already has a notebook called `name` (case-insensitive).
    pub fn create_notebook(&self, name: &str, parent_id: Option<i64>) -> rusqlite::Result<StoredNotebook> {
        self.connection.execute(
            "INSERT INTO notebooks (name, created_at, parent_id) VALUES (?1, ?2, ?3)",
            params![name, now(), parent_id],
        )?;
        Ok(StoredNotebook { id: self.connection.last_insert_rowid(), name: name.to_string(), parent_id, icon: None })
    }

    /// Errors if a sibling already has `name`; `false` if there was no such notebook.
    pub fn rename_notebook(&self, id: i64, name: &str) -> rusqlite::Result<bool> {
        Ok(self.connection.execute("UPDATE notebooks SET name = ?1 WHERE id = ?2", params![name, id])? > 0)
    }

    /// `None`: the default icon. `false` if there was no such notebook.
    pub fn set_notebook_icon(&self, id: i64, icon: Option<&str>) -> rusqlite::Result<bool> {
        Ok(self.connection.execute("UPDATE notebooks SET icon = ?1 WHERE id = ?2", params![icon, id])? > 0)
    }

    /// Re-parents the notebook (`None`: to the top). `false` if there was no such notebook or
    /// `parent_id` is the notebook itself or inside it; errors if the new parent has a namesake.
    pub fn move_notebook(&self, id: i64, parent_id: Option<i64>) -> rusqlite::Result<bool> {
        // One write lock for the check and the update: another instance can't slip a cycle in between.
        let transaction = rusqlite::Transaction::new_unchecked(&self.connection, TransactionBehavior::Immediate)?;
        if let Some(parent) = parent_id {
            let inside = format!("{SUBTREE} SELECT 1 FROM subtree WHERE id = ?2");
            if transaction.prepare(&inside)?.exists(params![id, parent])? {
                return Ok(false);
            }
        }
        let moved = transaction.execute("UPDATE notebooks SET parent_id = ?1 WHERE id = ?2", params![parent_id, id])?;
        transaction.commit()?;
        Ok(moved > 0)
    }

    /// Removes the notebook and everything below it. Their notes go to the Trash (and, restored,
    /// to the Inbox); returns how many. `0` also if there was no such notebook.
    pub fn delete_notebook(&self, id: i64) -> rusqlite::Result<usize> {
        // Explicit, so it holds even where foreign keys are off.
        let transaction = self.connection.unchecked_transaction()?;
        let in_subtree = "notebook_id IN (SELECT id FROM subtree)";
        let trash = format!("{SUBTREE} UPDATE notes SET deleted_at = ?2 WHERE deleted_at IS NULL AND {in_subtree}");
        let trashed = transaction.execute(&trash, params![id, now()])?;
        let detach = format!("{SUBTREE} UPDATE notes SET notebook_id = NULL WHERE {in_subtree}");
        transaction.execute(&detach, params![id])?;
        let remove = format!("{SUBTREE} DELETE FROM notebooks WHERE id IN (SELECT id FROM subtree)");
        transaction.execute(&remove, params![id])?;
        transaction.commit()?;
        Ok(trashed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_rename_list_and_reject_duplicates() {
        let store = NoteStore::open_in_memory().unwrap();
        let work = store.create_notebook("Work", None).unwrap();
        let home = store.create_notebook("home", None).unwrap();
        assert!(store.create_notebook("WORK", None).is_err());
        assert!(store.rename_notebook(home.id, "wORk").is_err());
        assert!(store.rename_notebook(home.id, "Alpha").unwrap());
        assert!(!store.rename_notebook(999, "Nope").unwrap());
        let names: Vec<_> = store.list_notebooks().unwrap().into_iter().map(|notebook| notebook.name).collect();
        assert_eq!(names, ["Alpha", "Work"]);
        // Renaming to its own name in another case is fine.
        assert!(store.rename_notebook(work.id, "work").unwrap());
    }

    #[test]
    fn deleting_a_notebook_sends_its_notes_to_the_trash() {
        let store = NoteStore::open_in_memory().unwrap();
        let work = store.create_notebook("Work", None).unwrap();
        let inside = store.create(Some(work.id)).unwrap();
        assert_eq!(inside.notebook_id, Some(work.id));
        assert_eq!(store.delete_notebook(work.id).unwrap(), 1);
        assert_eq!(store.delete_notebook(work.id).unwrap(), 0);
        let notes = store.list().unwrap();
        assert_eq!(notes.len(), 1);
        assert_eq!(notes[0].notebook_id, None);
        assert!(notes[0].deleted_at.is_some());
        assert!(store.list_notebooks().unwrap().is_empty());
    }
}
