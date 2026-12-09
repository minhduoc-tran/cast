//! Tests of the read tools, over an in-memory library.

use super::*;
use crate::note_write_ops::create_note;
use crate::params::CreateNoteParams;
use cast_config::Language;
use cast_storage::NoteStore;

fn library_with_notes() -> Library {
    let library = Library { store: NoteStore::open_in_memory().unwrap(), language: Language::En };
    let work = library.store.create_notebook("Work", None).unwrap();
    library.store.create_notebook("Projects", Some(work.id)).unwrap();
    for (title, body, notebook, tag, status) in [
        ("Alpha", "first Rust note", None, None, None),
        ("Beta", "rust in work", Some("Work"), Some("dev"), Some("Active")),
        ("Gamma", "deep", Some("Work/Projects"), Some("dev"), None),
    ] {
        let params = CreateNoteParams {
            title: title.into(),
            body: body.into(),
            notebook: notebook.map(Into::into),
            tags: tag.into_iter().map(String::from).collect(),
            status: status.map(Into::into),
            pinned: false,
        };
        create_note(&library, params).unwrap();
    }
    library
}

fn search(library: &Library, build: impl FnOnce(&mut SearchNotesParams)) -> String {
    let mut params = SearchNotesParams {
        query: None,
        notebook: None,
        tag: None,
        status: None,
        limit: None,
        include_trash: false,
    };
    build(&mut params);
    search_notes(library, params).unwrap_or_else(|error| error)
}

#[test]
fn filters_combine() {
    let library = library_with_notes();
    assert!(search(&library, |_| {}).starts_with("3 note(s)"));
    let text = search(&library, |p| p.query = Some("RUST".into()));
    assert!(text.starts_with("2 note(s)") && text.contains("first Rust note"), "{text}");
    let text = search(&library, |p| p.notebook = Some("work".into()));
    assert!(text.starts_with("2 note(s)"), "{text}"); // includes Work/Projects
    let text = search(&library, |p| p.notebook = Some("Inbox".into()));
    assert!(text.starts_with("1 note(s)") && text.contains("Alpha"), "{text}");
    let text = search(&library, |p| p.status = Some("active".into()));
    assert!(text.starts_with("1 note(s)") && text.contains("Beta"), "{text}");
    let text = search(&library, |p| p.tag = Some("DEV".into()));
    assert!(text.starts_with("2 note(s)"), "{text}");
    assert!(search(&library, |p| p.tag = Some("zzz".into())).contains("Tags: dev"));
    assert!(search(&library, |p| p.limit = Some(1)).contains("showing 1"));
}

#[test]
fn trash_is_hidden_unless_asked() {
    let library = library_with_notes();
    library.store.trash(1).unwrap();
    assert_eq!(search(&library, |_| {}).matches("\n#").count(), 2);
    assert_eq!(search(&library, |p| p.include_trash = true).matches("\n#").count(), 3);
}

#[test]
fn get_note_has_metadata_and_body_and_lists_count() {
    let library = library_with_notes();
    let text = get_note(&library, GetNoteParams { id: 2 }).unwrap();
    assert!(text.contains("# Beta") && text.contains("notebook: Work") && text.contains("status: Active"));
    assert!(text.ends_with("rust in work"));
    assert!(get_note(&library, GetNoteParams { id: 99 }).is_err());
    let notebooks = list_notebooks(&library).unwrap();
    assert!(notebooks.contains("Inbox (default): 1 notes") && notebooks.contains("Work/Projects: 1 notes"));
    assert!(list_tags(&library).unwrap().contains("dev: 2 notes"));
    assert!(list_statuses(&library).unwrap().starts_with("Active\nOn Hold"));
}
