//! `NoteStore`'s tags: named, coloured labels a note can carry many of.

use rusqlite::params;

use super::NoteStore;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredTag {
    pub id: i64,
    pub name: String,
    /// Index into the UI's tag palette.
    pub color: u8,
}

impl NoteStore {
    /// Every tag, by name (case-insensitive).
    pub fn list_tags(&self) -> rusqlite::Result<Vec<StoredTag>> {
        let mut statement = self.connection.prepare("SELECT id, name, color FROM tags ORDER BY name")?;
        let rows =
            statement.query_map([], |row| Ok(StoredTag { id: row.get(0)?, name: row.get(1)?, color: row.get(2)? }))?;
        rows.collect()
    }

    /// Errors if another tag already has `name` (case-insensitive).
    pub fn create_tag(&self, name: &str, color: u8) -> rusqlite::Result<StoredTag> {
        self.connection.execute("INSERT INTO tags (name, color) VALUES (?1, ?2)", params![name, color])?;
        Ok(StoredTag { id: self.connection.last_insert_rowid(), name: name.to_string(), color })
    }

    /// Errors if another tag already has `name`; `false` if there was no such tag.
    pub fn rename_tag(&self, id: i64, name: &str) -> rusqlite::Result<bool> {
        Ok(self.connection.execute("UPDATE tags SET name = ?1 WHERE id = ?2", params![name, id])? > 0)
    }

    /// `false` if there was no such tag.
    pub fn set_tag_color(&self, id: i64, color: u8) -> rusqlite::Result<bool> {
        Ok(self.connection.execute("UPDATE tags SET color = ?1 WHERE id = ?2", params![color, id])? > 0)
    }

    /// Removes the tag from every note too. `false` if there was no such tag.
    pub fn delete_tag(&self, id: i64) -> rusqlite::Result<bool> {
        // Explicit, so it holds even where foreign keys are off.
        let transaction = self.connection.unchecked_transaction()?;
        transaction.execute("DELETE FROM note_tags WHERE tag_id = ?1", params![id])?;
        let removed = transaction.execute("DELETE FROM tags WHERE id = ?1", params![id])? > 0;
        transaction.commit()?;
        Ok(removed)
    }

    /// Tags the note; already tagged is fine.
    pub fn add_tag(&self, note_id: i64, tag_id: i64) -> rusqlite::Result<()> {
        self.connection
            .execute("INSERT OR IGNORE INTO note_tags (note_id, tag_id) VALUES (?1, ?2)", params![note_id, tag_id])?;
        Ok(())
    }

    pub fn remove_tag(&self, note_id: i64, tag_id: i64) -> rusqlite::Result<()> {
        self.connection
            .execute("DELETE FROM note_tags WHERE note_id = ?1 AND tag_id = ?2", params![note_id, tag_id])?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_rename_recolor_and_reject_duplicates() {
        let store = NoteStore::open_in_memory().unwrap();
        let idea = store.create_tag("idea", 2).unwrap();
        let todo = store.create_tag("todo", 0).unwrap();
        assert!(store.create_tag("IDEA", 1).is_err());
        assert!(store.rename_tag(todo.id, "Idea").is_err());
        assert!(store.rename_tag(todo.id, "Later").unwrap());
        assert!(store.set_tag_color(idea.id, 5).unwrap());
        assert!(!store.set_tag_color(999, 5).unwrap());
        let tags = store.list_tags().unwrap();
        let shown: Vec<_> = tags.iter().map(|tag| (tag.name.as_str(), tag.color)).collect();
        assert_eq!(shown, [("idea", 5), ("Later", 0)]);
    }

    #[test]
    fn links_are_unique_and_follow_note_and_tag_deletes() {
        let store = NoteStore::open_in_memory().unwrap();
        let note = store.create(None).unwrap();
        let other = store.create(None).unwrap();
        let tag = store.create_tag("idea", 0).unwrap();
        store.add_tag(note.id, tag.id).unwrap();
        store.add_tag(note.id, tag.id).unwrap();
        store.add_tag(other.id, tag.id).unwrap();
        let tags_of = |id| store.list().unwrap().into_iter().find(|note| note.id == id).unwrap().tag_ids;
        assert_eq!(tags_of(note.id), [tag.id]);
        store.remove_tag(note.id, tag.id).unwrap();
        assert!(tags_of(note.id).is_empty());
        // Deleting a note drops its links (cascade); deleting a tag drops its links.
        store.add_tag(note.id, tag.id).unwrap();
        assert!(store.delete(note.id).unwrap());
        assert!(store.delete_tag(tag.id).unwrap());
        assert!(!store.delete_tag(tag.id).unwrap());
        assert!(tags_of(other.id).is_empty());
        let links: i64 = store.connection.query_row("SELECT count(*) FROM note_tags", [], |row| row.get(0)).unwrap();
        assert_eq!(links, 0);
    }
}
