//! `NoteStore`: notes, titles, the Trash and the metadata setters.

use super::*;

fn temp_path(name: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("cast-notes-{name}-{}", std::process::id())).join("notes.db")
}

fn remove_folder(path: &Path) {
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

#[test]
fn create_save_list_and_delete() {
    let store = NoteStore::open_in_memory().unwrap();
    let shopping = store.create(None).unwrap();
    let ideas = store.create(None).unwrap();
    assert_eq!(shopping.body, "");
    store.save(shopping.id, "Đi chợ\ntrứng, sữa").unwrap();
    let notes = store.list().unwrap();
    // Same second: the later id first.
    assert_eq!(notes.iter().map(|note| note.id).collect::<Vec<_>>(), [ideas.id, shopping.id]);
    assert_eq!(notes[1].body, "Đi chợ\ntrứng, sữa");
    assert!(store.delete(ideas.id).unwrap());
    assert!(!store.delete(ideas.id).unwrap());
    assert_eq!(store.list().unwrap().len(), 1);
    let blank = store.create(None).unwrap();
    store.save(blank.id, " \n\t\r\n").unwrap();
    assert_eq!(store.delete_empty(0).unwrap(), 1);
    assert_eq!(store.list().unwrap().iter().map(|note| note.id).collect::<Vec<_>>(), [shopping.id]);
}

#[test]
fn a_file_keeps_its_notes_across_opens() {
    let path = temp_path("reopen");
    let store = NoteStore::open(&path).unwrap();
    let note = store.create(None).unwrap();
    store.save(note.id, "ghi chú").unwrap();
    drop(store);
    assert_eq!(NoteStore::open(&path).unwrap().list().unwrap()[0].body, "ghi chú");
    remove_folder(&path);
}

#[test]
fn setters_keep_updated_at_and_pinned_notes_list_first() {
    let store = NoteStore::open_in_memory().unwrap();
    let old = store.create(None).unwrap();
    let new = store.create(None).unwrap();
    // Backdate so the setters' effect on `updated_at` would show.
    store.connection.execute("UPDATE notes SET updated_at = 100 WHERE id = ?1", params![old.id]).unwrap();
    let notebook = store.create_notebook("Work", None).unwrap();
    let tag = store.create_tag("idea", 1).unwrap();
    store.set_pinned(old.id, true).unwrap();
    store.set_status(old.id, NoteStatus::OnHold).unwrap();
    store.set_notebook(old.id, Some(notebook.id)).unwrap();
    store.add_tag(old.id, tag.id).unwrap();
    let notes = store.list().unwrap();
    assert_eq!(notes.iter().map(|note| note.id).collect::<Vec<_>>(), [old.id, new.id]);
    let pinned = &notes[0];
    assert_eq!(pinned.updated_at, 100);
    assert!(pinned.pinned);
    assert_eq!(pinned.status, NoteStatus::OnHold);
    assert_eq!(pinned.notebook_id, Some(notebook.id));
    assert_eq!(pinned.tag_ids, [tag.id]);
    store.set_pinned(old.id, false).unwrap();
    assert_eq!(store.list().unwrap()[0].id, new.id);
}

#[test]
fn opening_sweeps_tag_links_of_notes_an_older_cast_deleted() {
    let path = temp_path("orphans");
    let store = NoteStore::open(&path).unwrap();
    let tag = store.create_tag("idea", 0).unwrap();
    let note = store.create(None).unwrap();
    store.add_tag(note.id, tag.id).unwrap();
    // Like cast 0.1.12: no foreign keys, so the delete leaves the link behind.
    store.connection.pragma_update(None, "foreign_keys", false).unwrap();
    store.delete(note.id).unwrap();
    let left = |store: &NoteStore| -> i64 {
        store.connection.query_row("SELECT count(*) FROM note_tags", [], |row| row.get(0)).unwrap()
    };
    assert_eq!(left(&store), 1);
    drop(store);
    assert_eq!(left(&NoteStore::open(&path).unwrap()), 0);
    remove_folder(&path);
}

#[test]
fn a_title_is_saved_apart_from_the_body_and_a_titled_note_is_not_empty() {
    let store = NoteStore::open_in_memory().unwrap();
    let note = store.create(None).unwrap();
    store.connection.execute("UPDATE notes SET updated_at = 5", []).unwrap();
    let updated = store.save_title(note.id, "Đi chợ").unwrap();
    assert!(updated > 5);
    let listed = store.list().unwrap();
    assert_eq!((listed[0].title.as_str(), listed[0].body.as_str()), ("Đi chợ", ""));
    assert_eq!(store.delete_empty(0).unwrap(), 0);
    store.save_title(note.id, "  ").unwrap();
    assert_eq!(store.delete_empty(0).unwrap(), 1);
}

#[test]
fn trash_restore_and_empty() {
    let store = NoteStore::open_in_memory().unwrap();
    let kept = store.create(None).unwrap();
    let gone = store.create(None).unwrap();
    let blank = store.create(None).unwrap();
    store.save_title(kept.id, "kept").unwrap();
    store.connection.execute("UPDATE notes SET updated_at = 100", []).unwrap();
    assert!(store.trash(gone.id).unwrap());
    assert!(!store.trash(gone.id).unwrap());
    assert!(store.trash(blank.id).unwrap());
    let notes = store.list().unwrap();
    let trashed: Vec<_> = notes.iter().filter(|note| note.deleted_at.is_some()).map(|note| note.id).collect();
    assert_eq!(trashed.len(), 2);
    assert!(notes.iter().all(|note| note.updated_at == 100));
    // Blank notes already in the Trash are not swept as empty.
    assert_eq!(store.delete_empty(0).unwrap(), 0);
    assert!(store.restore(gone.id).unwrap());
    assert!(!store.restore(gone.id).unwrap());
    assert!(!store.restore(kept.id).unwrap());
    assert!(store.trash(gone.id).unwrap());
    assert_eq!(store.empty_trash().unwrap(), 2);
    assert_eq!(store.list().unwrap().iter().map(|note| note.id).collect::<Vec<_>>(), [kept.id]);
}
