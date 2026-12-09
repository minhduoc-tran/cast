//! The tools that change notes: create_note and append_to_note. They return the text the model
//! sees, or an error message.

use cast_storage::{NoteStore, SaveOutcome, next_palette_color};

use crate::library_access::Library;
use crate::notebook_paths::{location, resolve};
use crate::params::{AppendToNoteParams, CreateNoteParams};
use crate::status_match;

fn db(error: impl std::fmt::Display) -> String {
    format!("database error: {error}")
}

/// The ids of the tags named `names`, creating the missing ones with the next palette colour.
fn tag_ids(store: &NoteStore, names: &[String]) -> Result<Vec<i64>, String> {
    let mut tags = store.list_tags().map_err(db)?;
    let mut ids = Vec::new();
    for name in names.iter().map(|name| name.trim()).filter(|name| !name.is_empty()) {
        let existing = tags.iter().find(|tag| tag.name.to_lowercase() == name.to_lowercase());
        let id = match existing {
            Some(tag) => tag.id,
            None => {
                let color = next_palette_color(tags.iter().map(|tag| tag.color));
                let tag = store.create_tag(name, color).map_err(db)?;
                tags.push(tag.clone());
                tag.id
            }
        };
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    Ok(ids)
}

pub fn create_note(library: &Library, params: CreateNoteParams) -> Result<String, String> {
    let store = &library.store;
    let title = params.title.trim().to_string();
    if title.is_empty() {
        return Err("`title` must not be empty".into());
    }
    // Everything that can be refused is checked before the note exists.
    let notebooks = store.list_notebooks().map_err(db)?;
    let notebook_id = match params.notebook.as_deref() {
        Some(path) => resolve(&notebooks, path)?,
        None => None,
    };
    let status_id = match params.status.as_deref() {
        Some(name) => status_match::resolve(&store.list_statuses().map_err(db)?, name, library.language)?,
        None => 0,
    };

    let note = store.create(notebook_id).map_err(db)?;
    let id = note.id;
    let after = |step: &str, error: String| format!("note {id} was created but {step} failed: {error}");
    match store.save_text(id, &title, &params.body, note.revision).map_err(db)? {
        SaveOutcome::Saved { .. } => {}
        _ => return Err(format!("note {id} was created but changed under us; check it with get_note")),
    }
    for tag_id in tag_ids(store, &params.tags).map_err(|e| after("adding tags", e))? {
        store.add_tag(id, tag_id).map_err(|e| after("adding tags", db(e)))?;
    }
    if status_id != 0 {
        store.set_status(id, status_id).map_err(|e| after("setting the status", db(e)))?;
    }
    if params.pinned {
        store.set_pinned(id, true).map_err(|e| after("pinning", db(e)))?;
    }
    Ok(format!("Created note {id} \"{title}\" in {}.", location(&notebooks, notebook_id)))
}

/// `body` + `text` after a blank line.
fn appended(body: &str, text: &str) -> String {
    let existing = body.trim_end();
    if existing.is_empty() { text.to_string() } else { format!("{existing}\n\n{text}") }
}

pub fn append_to_note(library: &Library, params: AppendToNoteParams) -> Result<String, String> {
    let store = &library.store;
    let text = params.text.trim_end();
    if text.trim().is_empty() {
        return Err("`text` must not be empty".into());
    }
    let id = params.id;
    let mut note = store.get(id).map_err(db)?.ok_or_else(|| format!("no note {id}"))?;
    // One retry: the app may have saved the note between our read and our write.
    for _ in 0..2 {
        if note.deleted_at.is_some() {
            return Err(format!("note {id} is in the Trash; appending is refused"));
        }
        let body = appended(&note.body, text);
        match store.save_text(id, &note.title, &body, note.revision).map_err(db)? {
            SaveOutcome::Saved { .. } => {
                return Ok(format!("Appended {} characters to note {id} \"{}\".", text.chars().count(), note.title));
            }
            SaveOutcome::Conflict { theirs } => note = theirs,
            SaveOutcome::Gone => return Err(format!("note {id} was deleted")),
        }
    }
    Err(format!("note {id} keeps changing; nothing was appended, try again"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use cast_config::Language;

    fn library() -> Library {
        Library { store: NoteStore::open_in_memory().unwrap(), language: Language::En }
    }

    fn create(title: &str) -> CreateNoteParams {
        CreateNoteParams {
            title: title.into(),
            body: "body".into(),
            notebook: None,
            tags: vec![],
            status: None,
            pinned: false,
        }
    }

    #[test]
    fn creates_in_inbox_with_tags_status_and_pin() {
        let library = library();
        let params = CreateNoteParams {
            tags: vec!["Idea".into(), "idea".into(), " new ".into()],
            status: Some("completed".into()),
            pinned: true,
            ..create("Hello")
        };
        let text = create_note(&library, params).unwrap();
        assert!(text.contains("in Inbox"), "{text}");
        let note = library.store.get(1).unwrap().unwrap();
        assert_eq!((note.title.as_str(), note.body.as_str(), note.status, note.pinned), ("Hello", "body", 3, true));
        assert_eq!(note.tag_ids.len(), 2);
        let tags = library.store.list_tags().unwrap();
        assert_ne!(tags[0].color, tags[1].color);
    }

    #[test]
    fn refuses_before_creating_anything() {
        let library = library();
        let bad_notebook = CreateNoteParams { notebook: Some("Nope".into()), ..create("a") };
        assert!(create_note(&library, bad_notebook).unwrap_err().contains("Existing notebooks"));
        let bad_status = CreateNoteParams { status: Some("zzz".into()), ..create("a") };
        assert!(create_note(&library, bad_status).unwrap_err().contains("No status"));
        assert!(create_note(&library, create("  ")).is_err());
        assert!(library.store.list().unwrap().is_empty());
    }

    #[test]
    fn creates_in_a_nested_notebook() {
        let library = library();
        let work = library.store.create_notebook("Work", None).unwrap();
        let projects = library.store.create_notebook("Projects", Some(work.id)).unwrap();
        let params = CreateNoteParams { notebook: Some("work/projects".into()), ..create("a") };
        assert!(create_note(&library, params).unwrap().contains("Work/Projects"));
        assert_eq!(library.store.get(1).unwrap().unwrap().notebook_id, Some(projects.id));
    }

    #[test]
    fn appends_after_a_blank_line_and_refuses_trash_and_missing() {
        let library = library();
        create_note(&library, create("T")).unwrap();
        append_to_note(&library, AppendToNoteParams { id: 1, text: "more\n".into() }).unwrap();
        assert_eq!(library.store.get(1).unwrap().unwrap().body, "body\n\nmore");
        assert!(append_to_note(&library, AppendToNoteParams { id: 9, text: "x".into() }).is_err());
        assert!(append_to_note(&library, AppendToNoteParams { id: 1, text: " ".into() }).is_err());
        library.store.trash(1).unwrap();
        let refused = append_to_note(&library, AppendToNoteParams { id: 1, text: "x".into() });
        assert!(refused.unwrap_err().contains("Trash"));
    }

    #[test]
    fn append_to_an_empty_body_has_no_leading_blank_lines() {
        assert_eq!(appended("", "x"), "x");
        assert_eq!(appended("a\n\n\n", "x"), "a\n\nx");
    }
}
