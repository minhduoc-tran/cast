//! Tests of the tools that change existing notes, over an in-memory library.

use super::*;
use crate::note_write_ops::create_note;
use crate::params::CreateNoteParams;
use cast_config::Language;

fn library_with_note(body: &str) -> Library {
    let library = Library { store: NoteStore::open_in_memory().unwrap(), language: Language::En };
    let params = CreateNoteParams {
        title: "Plan".into(),
        body: body.into(),
        notebook: None,
        tags: vec!["old".into(), "keep".into()],
        status: None,
        pinned: false,
    };
    create_note(&library, params).unwrap();
    library
}

fn update(id: i64) -> UpdateNoteParams {
    UpdateNoteParams {
        id,
        title: None,
        body: None,
        revision: None,
        notebook: None,
        tags: None,
        clear_tags: false,
        status: None,
        pinned: None,
    }
}

fn replace(old: &str, new: &str, replace_all: bool) -> ReplaceInNoteParams {
    ReplaceInNoteParams { id: 1, old_text: old.into(), new_text: new.into(), replace_all }
}

#[test]
fn update_changes_only_what_is_given() {
    let library = library_with_note("body");
    library.store.create_notebook("Work", None).unwrap();
    let params = UpdateNoteParams {
        title: Some(" New ".into()),
        notebook: Some("work".into()),
        tags: Some(vec!["Keep".into(), "fresh".into()]),
        status: Some("active".into()),
        pinned: Some(true),
        ..update(1)
    };
    let text = update_note(&library, params).unwrap();
    assert!(text.contains("\"New\": title, tags, status, pinned, moved to Work"), "{text}");
    let note = library.store.get(1).unwrap().unwrap();
    assert_eq!((note.title.as_str(), note.body.as_str(), note.status, note.pinned), ("New", "body", 1, true));
    let tags = library.store.list_tags().unwrap();
    let names: Vec<&str> =
        note.tag_ids.iter().map(|id| tags.iter().find(|tag| tag.id == *id).unwrap().name.as_str()).collect();
    assert_eq!(names, ["keep", "fresh"]);

    let revision = library.store.get(1).unwrap().unwrap().revision;
    let params = UpdateNoteParams {
        body: Some("all new".into()),
        revision: Some(revision),
        notebook: Some("Inbox".into()),
        ..update(1)
    };
    update_note(&library, params).unwrap();
    let note = library.store.get(1).unwrap().unwrap();
    assert_eq!((note.title.as_str(), note.body.as_str(), note.notebook_id), ("New", "all new", None));
}

#[test]
fn empty_values_keep_and_clear_tags_clears() {
    let library = library_with_note("body");
    library.store.create_notebook("Work", None).unwrap();
    library.store.set_notebook(1, Some(1)).unwrap();
    let params = UpdateNoteParams { pinned: Some(true), notebook: Some(" ".into()), tags: Some(vec![]), ..update(1) };
    assert!(update_note(&library, params).unwrap().ends_with(": pinned."));
    let note = library.store.get(1).unwrap().unwrap();
    assert_eq!((note.notebook_id, note.tag_ids.len()), (Some(1), 2));
    update_note(&library, UpdateNoteParams { clear_tags: true, ..update(1) }).unwrap();
    assert!(library.store.get(1).unwrap().unwrap().tag_ids.is_empty());
}

#[test]
fn a_new_body_is_refused_if_the_note_changed_since_it_was_read() {
    let library = library_with_note("body");
    let read = library.store.get(1).unwrap().unwrap().revision;
    let no_revision = UpdateNoteParams { body: Some("x".into()), ..update(1) };
    assert!(update_note(&library, no_revision).unwrap_err().contains("revision"));
    // The user types in the app after the model read the note.
    library.store.save_text(1, "Plan", "body typed by the user", read).unwrap();
    let stale = UpdateNoteParams { body: Some("model's copy".into()), revision: Some(read), ..update(1) };
    assert!(update_note(&library, stale).unwrap_err().contains("changed since"));
    assert_eq!(library.store.get(1).unwrap().unwrap().body, "body typed by the user");
}

#[test]
fn update_refuses_before_writing_anything() {
    let library = library_with_note("body");
    assert!(update_note(&library, update(1)).unwrap_err().contains("nothing to change"));
    let bad = UpdateNoteParams { title: Some("x".into()), notebook: Some("Nope".into()), ..update(1) };
    assert!(update_note(&library, bad).is_err());
    let bad = UpdateNoteParams { title: Some("x".into()), status: Some("zzz".into()), ..update(1) };
    assert!(update_note(&library, bad).is_err());
    assert!(update_note(&library, UpdateNoteParams { title: Some("  ".into()), ..update(1) }).is_err());
    assert!(update_note(&library, UpdateNoteParams { title: Some("x".into()), ..update(9) }).is_err());
    assert_eq!(library.store.get(1).unwrap().unwrap().title, "Plan");
    library.store.trash(1).unwrap();
    let trashed = update_note(&library, UpdateNoteParams { title: Some("x".into()), ..update(1) });
    assert!(trashed.unwrap_err().contains("Trash"));
}

#[test]
fn replace_needs_a_unique_match_unless_replace_all() {
    let library = library_with_note("a cat and a cat");
    assert!(replace_in_note(&library, replace("dog", "x", false)).unwrap_err().contains("not in note"));
    assert!(replace_in_note(&library, replace("cat", "dog", false)).unwrap_err().contains("2 times"));
    assert!(replace_in_note(&library, replace("", "x", false)).is_err());
    assert!(replace_in_note(&library, replace("a cat and", "one cat and", false)).unwrap().contains("1 place"));
    assert!(replace_in_note(&library, replace("cat", "dog", true)).unwrap().contains("2 places"));
    assert_eq!(library.store.get(1).unwrap().unwrap().body, "one dog and a dog");
}

#[test]
fn rewrite_retries_on_the_newer_text_when_the_app_saved_in_between() {
    let library = library_with_note("one");
    let mut calls = 0;
    let result = rewrite_text(&library.store, 1, |note| {
        calls += 1;
        if calls == 1 {
            // The app saves while the edit is being made.
            library.store.save_text(1, &note.title, "two", note.revision).unwrap();
        }
        Ok((note.title.clone(), format!("{} + edit", note.body)))
    });
    assert_eq!(result.unwrap().1, "two + edit");
    assert_eq!(calls, 2);
}

#[test]
fn delete_moves_to_the_trash_and_restore_brings_back() {
    let library = library_with_note("body");
    assert!(delete_note(&library, NoteIdParams { id: 1 }).unwrap().contains("to the Trash"));
    assert!(library.store.get(1).unwrap().unwrap().deleted_at.is_some());
    assert!(delete_note(&library, NoteIdParams { id: 1 }).unwrap().contains("already"));
    assert!(restore_note(&library, NoteIdParams { id: 1 }).unwrap().contains("to Inbox"));
    assert!(library.store.get(1).unwrap().unwrap().deleted_at.is_none());
    assert!(restore_note(&library, NoteIdParams { id: 1 }).unwrap().contains("not in the Trash"));
    assert!(delete_note(&library, NoteIdParams { id: 9 }).is_err());
}
