//! Statuses: seeding, the custom ones' life cycle, and how a note reads an unknown one.

use super::*;

#[test]
fn a_fresh_store_seeds_the_four_built_ins_once() {
    let store = NoteStore::open_in_memory().unwrap();
    let statuses = store.list_statuses().unwrap();
    let shown: Vec<_> = statuses.iter().map(|status| (status.id, status.position, status.builtin)).collect();
    assert_eq!(shown, [(1, 1, true), (2, 2, true), (3, 3, true), (4, 4, true)]);
    assert!(statuses.iter().all(|status| status.name.is_empty() && status.color.is_none()));
    // Re-running the schema (every open does) keeps what the user changed.
    store.rename_status(1, "Doing").unwrap();
    store.connection.execute_batch(note_schema::SCHEMA).unwrap();
    let again = store.list_statuses().unwrap();
    assert_eq!((again.len(), again[0].name.as_str()), (4, "Doing"));
}

#[test]
fn create_rename_and_recolor() {
    let store = NoteStore::open_in_memory().unwrap();
    let review = store.create_status("Review", 3).unwrap();
    let waiting = store.create_status("Waiting", 5).unwrap();
    assert_eq!((review.id, review.position, review.builtin), (5, 5, false));
    assert_eq!((waiting.id, waiting.position), (6, 6));
    assert!(store.rename_status(review.id, "In review").unwrap());
    assert!(store.set_status_color(review.id, 7).unwrap());
    assert!(!store.rename_status(99, "x").unwrap());
    assert!(!store.set_status_color(99, 1).unwrap());
    let statuses = store.list_statuses().unwrap();
    assert_eq!((statuses[4].name.as_str(), statuses[4].color), ("In review", Some(7)));
    assert_eq!(statuses[5].name.as_str(), "Waiting");
}

#[test]
fn delete_clears_the_notes_and_refuses_built_ins() {
    let store = NoteStore::open_in_memory().unwrap();
    let review = store.create_status("Review", 3).unwrap();
    let note = store.create(None).unwrap();
    let other = store.create(None).unwrap();
    store.set_status(note.id, review.id).unwrap();
    store.set_status(other.id, 1).unwrap();
    assert!(!store.delete_status(1).unwrap());
    assert!(store.delete_status(review.id).unwrap());
    assert!(!store.delete_status(review.id).unwrap());
    let statuses: Vec<_> = store.list().unwrap().iter().map(|note| (note.id, note.status)).collect();
    assert_eq!(statuses, [(other.id, 1), (note.id, 0)]);
    assert_eq!(store.list_statuses().unwrap().len(), 4);
    // An id is not reused for the next status' notes to inherit by mistake.
    assert_eq!(store.create_status("Next", 0).unwrap().id, 5);
}

#[test]
fn an_unknown_status_id_reads_as_none() {
    let store = NoteStore::open_in_memory().unwrap();
    let note = store.create(None).unwrap();
    store.set_status(note.id, 42).unwrap();
    assert_eq!(store.list().unwrap()[0].status, 0);
    assert_eq!(store.get(note.id).unwrap().unwrap().status, 0);
}
