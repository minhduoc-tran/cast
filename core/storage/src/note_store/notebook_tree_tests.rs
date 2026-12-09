//! `NoteStore`'s notebook tree: nesting, moves, icons and subtree deletes.

use super::*;

#[test]
fn names_are_unique_per_parent_only() {
    let store = NoteStore::open_in_memory().unwrap();
    let work = store.create_notebook("Work", None).unwrap();
    let home = store.create_notebook("Home", None).unwrap();
    let under_work = store.create_notebook("Notes", Some(work.id)).unwrap();
    assert_eq!(under_work.parent_id, Some(work.id));
    assert!(store.create_notebook("NOTES", Some(home.id)).is_ok());
    assert!(store.create_notebook("notes", Some(work.id)).is_err());
    assert!(store.create_notebook("Notes", Some(999)).is_err());
    assert!(store.rename_notebook(under_work.id, "Home").unwrap());
    assert!(store.create_notebook("home", None).is_err());
}

#[test]
fn moving_into_itself_or_a_descendant_is_refused() {
    let store = NoteStore::open_in_memory().unwrap();
    let a = store.create_notebook("A", None).unwrap();
    let b = store.create_notebook("B", Some(a.id)).unwrap();
    let c = store.create_notebook("C", Some(b.id)).unwrap();
    assert!(!store.move_notebook(a.id, Some(a.id)).unwrap());
    assert!(!store.move_notebook(a.id, Some(c.id)).unwrap());
    assert!(store.move_notebook(c.id, Some(a.id)).unwrap());
    assert!(store.move_notebook(c.id, None).unwrap());
    assert!(!store.move_notebook(999, None).unwrap());
    let parents: Vec<_> = store.list_notebooks().unwrap().iter().map(|notebook| notebook.parent_id).collect();
    assert_eq!(parents, [None, Some(a.id), None]);
    // A namesake under the new parent blocks the move.
    store.create_notebook("B", None).unwrap();
    assert!(store.move_notebook(b.id, None).is_err());
}

#[test]
fn icons_are_set_and_cleared() {
    let store = NoteStore::open_in_memory().unwrap();
    let work = store.create_notebook("Work", None).unwrap();
    assert!(store.set_notebook_icon(work.id, Some("briefcase")).unwrap());
    assert_eq!(store.list_notebooks().unwrap()[0].icon.as_deref(), Some("briefcase"));
    assert!(store.set_notebook_icon(work.id, None).unwrap());
    assert_eq!(store.list_notebooks().unwrap()[0].icon, None);
    assert!(!store.set_notebook_icon(999, None).unwrap());
}

#[test]
fn deleting_a_notebook_trashes_the_notes_of_its_whole_subtree() {
    let store = NoteStore::open_in_memory().unwrap();
    let a = store.create_notebook("A", None).unwrap();
    let b = store.create_notebook("B", Some(a.id)).unwrap();
    let other = store.create_notebook("Other", None).unwrap();
    let in_a = store.create(Some(a.id)).unwrap();
    let in_b = store.create(Some(b.id)).unwrap();
    let already = store.create(Some(b.id)).unwrap();
    let outside = store.create(Some(other.id)).unwrap();
    store.trash(already.id).unwrap();
    assert_eq!(store.delete_notebook(a.id).unwrap(), 2);
    let names: Vec<_> = store.list_notebooks().unwrap().into_iter().map(|notebook| notebook.name).collect();
    assert_eq!(names, ["Other"]);
    let notes = store.list().unwrap();
    let find = |id: i64| notes.iter().find(|note| note.id == id).unwrap();
    for id in [in_a.id, in_b.id, already.id] {
        assert!(find(id).deleted_at.is_some());
        assert_eq!(find(id).notebook_id, None);
    }
    assert_eq!((find(outside.id).deleted_at, find(outside.id).notebook_id), (None, Some(other.id)));
    // Restored, a note lands in the Inbox.
    assert!(store.restore(in_b.id).unwrap());
    assert_eq!(store.list().unwrap().iter().find(|note| note.id == in_b.id).unwrap().notebook_id, None);
}

#[test]
fn a_parent_cycle_in_the_file_does_not_hang_deleting_or_moving() {
    let store = NoteStore::open_in_memory().unwrap();
    let (a, b) = (store.create_notebook("A", None).unwrap(), store.create_notebook("B", None).unwrap());
    store.connection.execute_batch("PRAGMA foreign_keys = OFF").unwrap();
    store.connection.execute("UPDATE notebooks SET parent_id = ?1 WHERE id = ?2", [b.id, a.id]).unwrap();
    store.connection.execute("UPDATE notebooks SET parent_id = ?1 WHERE id = ?2", [a.id, b.id]).unwrap();
    assert!(!store.move_notebook(a.id, Some(b.id)).unwrap());
    store.delete_notebook(a.id).unwrap();
    assert!(store.list_notebooks().unwrap().is_empty());
}
