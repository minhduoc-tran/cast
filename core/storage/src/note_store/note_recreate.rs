//! Putting a note back that another cast deleted while it was open here.

use rusqlite::params;

use super::{NoteStore, StoredNote};

impl NoteStore {
    /// Inserts `note` again under a fresh id (its row was deleted under it): same text, dates,
    /// pin, status and Trash place; its notebook and tags only if they still exist.
    pub fn recreate(&self, note: &StoredNote) -> rusqlite::Result<StoredNote> {
        let transaction = self.connection.unchecked_transaction()?;
        transaction.execute(
            "INSERT INTO notes (title, body, created_at, updated_at, notebook_id, pinned, status, deleted_at,
                                revision)
             VALUES (?1, ?2, ?3, ?4, (SELECT id FROM notebooks WHERE id = ?5), ?6, ?7, ?8, ?9)",
            params![
                note.title,
                note.body,
                note.created_at,
                note.updated_at,
                note.notebook_id,
                note.pinned,
                note.status.as_i64(),
                note.deleted_at,
                note.revision
            ],
        )?;
        let id = transaction.last_insert_rowid();
        for tag_id in &note.tag_ids {
            transaction.execute(
                "INSERT INTO note_tags (note_id, tag_id) SELECT ?1, id FROM tags WHERE id = ?2",
                params![id, tag_id],
            )?;
        }
        let notebook_id = transaction.query_row("SELECT notebook_id FROM notes WHERE id = ?1", [id], |row| row.get(0))?;
        let tag_ids = transaction
            .prepare("SELECT tag_id FROM note_tags WHERE note_id = ?1 ORDER BY tag_id")?
            .query_map([id], |row| row.get(0))?
            .collect::<rusqlite::Result<Vec<i64>>>()?;
        transaction.commit()?;
        Ok(StoredNote { id, notebook_id, tag_ids, ..note.clone() })
    }
}

#[cfg(test)]
mod tests {
    use super::super::{NoteStatus, is_note_gone};
    use super::*;

    #[test]
    fn saving_a_deleted_note_fails_and_recreate_brings_it_back() {
        let store = NoteStore::open_in_memory().unwrap();
        let work = store.create_notebook("Work", None).unwrap();
        let tag = store.create_tag("idea", 1).unwrap();
        let note = store.create(Some(work.id)).unwrap();
        store.save(note.id, "text").unwrap();
        store.set_pinned(note.id, true).unwrap();
        store.set_status(note.id, NoteStatus::OnHold).unwrap();
        store.add_tag(note.id, tag.id).unwrap();
        let known = store.list().unwrap().remove(0);
        assert!(store.delete(note.id).unwrap());
        assert!(is_note_gone(&store.save(note.id, "more").unwrap_err()));
        assert!(is_note_gone(&store.save_title(note.id, "t").unwrap_err()));

        let back = store.recreate(&known).unwrap();
        assert_eq!(store.list().unwrap(), std::slice::from_ref(&back));
        assert_eq!((back.body.as_str(), back.pinned, back.status), ("text", true, NoteStatus::OnHold));
        assert_eq!((back.notebook_id, back.tag_ids.clone()), (Some(work.id), vec![tag.id]));
        assert!(store.save(back.id, "again").is_ok());

        // A notebook or tag deleted meanwhile is simply left out.
        store.delete_notebook(work.id).unwrap();
        store.delete_tag(tag.id).unwrap();
        let bare = store.recreate(&known).unwrap();
        assert_eq!((bare.notebook_id, bare.tag_ids.len()), (None, 0));
    }

    #[test]
    fn delete_empty_spares_notes_younger_than_the_grace_period() {
        let store = NoteStore::open_in_memory().unwrap();
        let fresh = store.create(None).unwrap();
        let stale = store.create(None).unwrap();
        store.connection.execute("UPDATE notes SET updated_at = updated_at - 700 WHERE id = ?1", [stale.id]).unwrap();
        assert_eq!(store.delete_empty(super::super::EMPTY_NOTE_GRACE_SECS).unwrap(), 1);
        assert_eq!(store.list().unwrap().iter().map(|note| note.id).collect::<Vec<_>>(), [fresh.id]);
        assert_eq!(store.delete_empty(0).unwrap(), 1);
    }
}
