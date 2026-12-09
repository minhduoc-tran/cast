//! `save_text`: two casts on one file, a stale save must not overwrite the other's text.

use super::*;

fn folder(name: &str) -> std::path::PathBuf {
    let folder = std::env::temp_dir().join(format!("cast-notes-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    folder
}

#[test]
fn a_save_in_the_same_second_as_the_last_is_not_a_conflict() {
    let store = NoteStore::open_in_memory().unwrap();
    let note = store.create(None).unwrap();
    let SaveOutcome::Saved { revision, .. } = store.save_text(note.id, "t", "one", note.revision).unwrap() else {
        panic!("first save should succeed");
    };
    let outcome = store.save_text(note.id, "t", "two", revision).unwrap();
    assert!(matches!(outcome, SaveOutcome::Saved { revision: 2, .. }));
    assert_eq!(store.get(note.id).unwrap().unwrap().body, "two");
}

#[test]
fn a_stale_save_conflicts_and_loses_no_text() {
    let dir = folder("conflict");
    let path = dir.join("notes-library.db");
    let (first, second) = (NoteStore::open(&path).unwrap(), NoteStore::open(&path).unwrap());
    let note = first.create(None).unwrap();
    let tag = first.create_tag("idea", 1).unwrap();
    first.add_tag(note.id, tag.id).unwrap();
    let seen = second.get(note.id).unwrap().unwrap();

    assert!(matches!(first.save_text(note.id, "A", "from first", 0).unwrap(), SaveOutcome::Saved { .. }));
    let SaveOutcome::Conflict { theirs } = second.save_text(note.id, "B", "from second", seen.revision).unwrap() else {
        panic!("the second save is stale");
    };
    assert_eq!((theirs.title.as_str(), theirs.body.as_str(), theirs.revision), ("A", "from first", 1));
    assert_eq!(first.get(note.id).unwrap().unwrap().body, "from first");

    // The loser keeps its text as a copy in the same notebook, with the tags.
    let mut ours = seen.clone();
    (ours.title, ours.body) = ("B".to_string(), "from second".to_string());
    let copy = second.create_conflict_copy(&ours, "(conflict)").unwrap();
    assert_eq!((copy.title.as_str(), copy.body.as_str()), ("B (conflict)", "from second"));
    assert_eq!((copy.tag_ids.len(), copy.notebook_id, copy.pinned), (1, None, false));
    // Retrying on top of theirs succeeds.
    let retried = second.save_text(note.id, "B", "merged", theirs.revision).unwrap();
    assert!(matches!(retried, SaveOutcome::Saved { revision: 2, .. }));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn saving_a_deleted_note_is_gone() {
    let store = NoteStore::open_in_memory().unwrap();
    let note = store.create(None).unwrap();
    store.delete(note.id).unwrap();
    assert_eq!(store.save_text(note.id, "", "x", 0).unwrap(), SaveOutcome::Gone);
    assert_eq!(store.get(note.id).unwrap(), None);
}

#[test]
fn data_version_changes_only_for_other_connections_writes() {
    let dir = folder("data-version");
    let path = dir.join("notes-library.db");
    let (first, second) = (NoteStore::open(&path).unwrap(), NoteStore::open(&path).unwrap());
    let before = first.data_version().unwrap();
    first.create(None).unwrap();
    assert_eq!(first.data_version().unwrap(), before);
    second.create(None).unwrap();
    assert_ne!(first.data_version().unwrap(), before);
    let _ = std::fs::remove_dir_all(&dir);
}
