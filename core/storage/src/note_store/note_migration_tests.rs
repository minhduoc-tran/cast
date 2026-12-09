//! `NoteStore`: opening older files (v1, v2), fresh ones, and importing `notes.db`.

use super::*;

fn folder(name: &str) -> std::path::PathBuf {
    let folder = std::env::temp_dir().join(format!("cast-notes-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    folder
}

fn user_version(path: &Path) -> i64 {
    let connection = Connection::open(path).unwrap();
    connection.pragma_query_value(None, "user_version", |row| row.get(0)).unwrap()
}

/// The exact schema cast 0.1.0 wrote.
fn write_v1(path: &Path) {
    let connection = Connection::open(path).unwrap();
    connection
        .execute_batch(
            "CREATE TABLE notes (id INTEGER PRIMARY KEY, body TEXT NOT NULL,
                 created_at INTEGER NOT NULL, updated_at INTEGER NOT NULL);
             INSERT INTO notes (body, created_at, updated_at) VALUES
                 ('# Đi chợ\n\ntrứng', 10, 20), ('second\nline', 11, 30), ('  ', 12, 40);
             PRAGMA user_version = 1;",
        )
        .unwrap();
}

/// The schema between 0.1.12 and this version (only dev builds wrote it), with a notebook holding a note.
fn write_v2(path: &Path) {
    let connection = Connection::open(path).unwrap();
    connection
        .execute_batch(
            "CREATE TABLE notebooks (id INTEGER PRIMARY KEY, name TEXT NOT NULL UNIQUE COLLATE NOCASE,
                 created_at INTEGER NOT NULL);
             CREATE TABLE notes (id INTEGER PRIMARY KEY, body TEXT NOT NULL, created_at INTEGER NOT NULL,
                 updated_at INTEGER NOT NULL, notebook_id INTEGER REFERENCES notebooks(id) ON DELETE SET NULL,
                 pinned INTEGER NOT NULL DEFAULT 0, status INTEGER NOT NULL DEFAULT 0);
             CREATE TABLE tags (id INTEGER PRIMARY KEY, name TEXT NOT NULL UNIQUE COLLATE NOCASE,
                 color INTEGER NOT NULL DEFAULT 0);
             CREATE TABLE note_tags (note_id INTEGER NOT NULL REFERENCES notes(id) ON DELETE CASCADE,
                 tag_id INTEGER NOT NULL REFERENCES tags(id) ON DELETE CASCADE, PRIMARY KEY (note_id, tag_id));
             INSERT INTO notebooks VALUES (1, 'Work', 5), (2, 'Home', 6);
             INSERT INTO notes (body, created_at, updated_at, notebook_id, pinned, status) VALUES
                 ('# Plan\n\nstep one', 10, 20, 1, 1, 2), ('Chỉ tiêu đề', 11, 30, 2, 0, 0),
                 ('loose', 12, 40, NULL, 0, 0);
             INSERT INTO tags VALUES (1, 'idea', 3);
             INSERT INTO note_tags VALUES (1, 1);
             PRAGMA user_version = 2;",
        )
        .unwrap();
}

fn assert_v1_notes(store: &NoteStore) {
    let notes = store.list().unwrap();
    let pairs: Vec<_> = notes.iter().map(|note| (note.title.as_str(), note.body.as_str())).collect();
    assert_eq!(pairs, [("", "  "), ("second", "line"), ("Đi chợ", "trứng")]);
    assert_eq!((notes[2].created_at, notes[2].updated_at), (10, 20));
    assert!(notes.iter().all(|note| note.notebook_id.is_none() && note.deleted_at.is_none()));
}

#[test]
fn a_v1_file_migrates_once_and_keeps_its_notes() {
    let dir = folder("v1");
    let path = dir.join("notes.db");
    write_v1(&path);
    for _ in 0..2 {
        let store = NoteStore::open(&path).unwrap();
        assert_v1_notes(&store);
        // The new tables work on the migrated file.
        let notebook = store.create_notebook("Work", None).unwrap();
        let note = store.list().unwrap()[0].id;
        store.set_notebook(note, Some(notebook.id)).unwrap();
        store.set_notebook(note, None).unwrap();
        store.delete_notebook(notebook.id).unwrap();
        assert_eq!(user_version(&path), 5);
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_v2_file_migrates_keeping_notebooks_tags_and_memberships() {
    let dir = folder("v2");
    let path = dir.join("notes.db");
    write_v2(&path);
    for _ in 0..2 {
        let store = NoteStore::open(&path).unwrap();
        let notes = store.list().unwrap();
        // Pinned first, then by `updated_at`.
        let rows: Vec<_> = notes.iter().map(|note| (note.id, note.title.as_str(), note.notebook_id)).collect();
        assert_eq!(rows, [(1, "Plan", Some(1)), (3, "loose", None), (2, "Chỉ tiêu đề", Some(2))]);
        assert_eq!((notes[0].body.as_str(), notes[0].updated_at, notes[0].tag_ids.clone()), ("step one", 20, vec![1]));
        assert_eq!((notes[0].pinned, notes[0].status), (true, 2));
        let notebooks = store.list_notebooks().unwrap();
        assert_eq!(notebooks.iter().map(|notebook| notebook.name.as_str()).collect::<Vec<_>>(), ["Home", "Work"]);
        assert!(notebooks.iter().all(|notebook| notebook.parent_id.is_none() && notebook.icon.is_none()));
        // Same name under another parent is fine now, under the same one still not.
        assert!(store.create_notebook("Work", Some(2)).is_ok());
        assert!(store.create_notebook("work", None).is_err());
        assert_eq!(user_version(&path), 5);
        store.connection.execute("DELETE FROM notebooks WHERE parent_id = 2", []).unwrap();
        let violations = store.connection.prepare("PRAGMA foreign_key_check").unwrap().exists([]).unwrap();
        assert!(!violations);
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_fresh_file_is_v4() {
    let dir = folder("fresh");
    let path = dir.join("notes-library.db");
    drop(NoteStore::open(&path).unwrap());
    assert_eq!(user_version(&path), 5);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn importing_copies_a_v1_or_v2_file_and_leaves_the_old_one_byte_identical() {
    for (name, write) in [("import-v1", write_v1 as fn(&Path)), ("import-v2", write_v2)] {
        let dir = folder(name);
        let (legacy, library) = (dir.join("notes.db"), dir.join("notes-library.db"));
        write(&legacy);
        let before = std::fs::read(&legacy).unwrap();
        let count = {
            let store = NoteStore::open_importing(&library, &legacy).unwrap();
            store.create(None).unwrap();
            store.list().unwrap().len()
        };
        assert_eq!(count, 4);
        assert_eq!(user_version(&library), 5);
        assert_eq!(user_version(&legacy), if name == "import-v1" { 1 } else { 2 });
        assert_eq!(std::fs::read(&legacy).unwrap(), before);
        assert!(!dir.join(format!("notes-library.db.tmp-{}", std::process::id())).exists());
        // Once it exists the old file is not looked at again.
        write_v1(&dir.join("other.db"));
        let reopened = NoteStore::open_importing(&library, &dir.join("other.db")).unwrap();
        assert_eq!(reopened.list().unwrap().len(), 4);
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[test]
fn importing_replaces_a_leftover_copy_and_a_fresh_install_starts_empty() {
    let dir = folder("import-crash");
    let (legacy, library) = (dir.join("notes.db"), dir.join("notes-library.db"));
    write_v2(&legacy);
    std::fs::write(dir.join(format!("notes-library.db.tmp-{}", std::process::id())), b"half-written garbage").unwrap();
    let store = NoteStore::open_importing(&library, &legacy).unwrap();
    assert_eq!(store.list().unwrap().len(), 3);
    drop(store);
    let _ = std::fs::remove_dir_all(&dir);

    // Another cast linked its library in first: ours is dropped, theirs kept.
    let dir = folder("import-race");
    let (legacy, library) = (dir.join("notes.db"), dir.join("notes-library.db"));
    write_v2(&legacy);
    NoteStore::open_importing(&library, &legacy).unwrap().create(None).unwrap();
    let ours = dir.join("ours.db");
    write_v1(&ours);
    super::note_library_import::link_into_place(&ours, &library).unwrap();
    assert_eq!(NoteStore::open(&library).unwrap().list().unwrap().len(), 4);
    let _ = std::fs::remove_dir_all(&dir);

    let dir = folder("import-none");
    let library = dir.join("notes-library.db");
    let store = NoteStore::open_importing(&library, &dir.join("notes.db")).unwrap();
    assert!(store.list().unwrap().is_empty());
    assert_eq!(user_version(&library), 5);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_v2_file_with_dangling_references_still_migrates() {
    let dir = folder("v2-dangling");
    let (legacy, library) = (dir.join("notes.db"), dir.join("notes-library.db"));
    write_v2(&legacy);
    // Written by a tool that does not enforce foreign keys.
    Connection::open(&legacy)
        .unwrap()
        .execute_batch(
            "PRAGMA foreign_keys = OFF;
             INSERT INTO note_tags VALUES (99, 1), (1, 77);
             INSERT INTO notes (body, created_at, updated_at, notebook_id) VALUES ('lost', 13, 50, 42);",
        )
        .unwrap();
    for (path, import) in [(&legacy, false), (&library, true)] {
        let store = if import { NoteStore::open_importing(path, &legacy) } else { NoteStore::open(path) }.unwrap();
        let notes = store.list().unwrap();
        assert_eq!(notes.len(), 4);
        let lost = notes.iter().find(|note| note.title == "lost").unwrap();
        assert_eq!(lost.notebook_id, None);
        assert_eq!(notes.iter().find(|note| note.title == "Plan").unwrap().tag_ids, [1]);
        let violations = store.connection.prepare("PRAGMA foreign_key_check").unwrap().exists([]).unwrap();
        assert!(!violations);
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_v4_file_migrates_to_v5_keeping_statuses_and_seeding_the_built_ins() {
    let dir = folder("v4");
    let path = dir.join("notes.db");
    {
        let store = NoteStore::open(&path).unwrap();
        let first = store.create(None).unwrap();
        let second = store.create(None).unwrap();
        store.set_status(first.id, 3).unwrap();
        store.set_status(second.id, 4).unwrap();
        // Back to what 0.1.13 left: no statuses table, version 4.
        store.connection.execute_batch("DROP TABLE statuses; PRAGMA user_version = 4;").unwrap();
    }
    for _ in 0..2 {
        let store = NoteStore::open(&path).unwrap();
        let mut statuses: Vec<_> = store.list().unwrap().iter().map(|note| note.status).collect();
        statuses.sort();
        assert_eq!(statuses, [3, 4]);
        assert_eq!(store.list_statuses().unwrap().len(), 4);
        assert_eq!(user_version(&path), 5);
    }
    let _ = std::fs::remove_dir_all(&dir);
}
