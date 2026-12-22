//! The tools that change a note that exists: update_note, replace_in_note, delete_note and restore_note.
//! Deleting only moves a note to the Trash, where the app (or restore_note) can bring it back.

use cast_storage::{NoteStore, SaveOutcome, StoredNote};

use crate::library_access::{Library, db};
use crate::note_write_ops::tag_ids;
use crate::notebook_paths::{location, resolve};
use crate::params::{NoteIdParams, ReplaceInNoteParams, UpdateNoteParams};
use crate::status_match;

fn find(store: &NoteStore, id: i64) -> Result<StoredNote, String> {
    store.get(id).map_err(db)?.ok_or_else(|| format!("no note {id}"))
}

/// Writes `edit(note)` (the new title and body) over note `id`, if nothing saved it since it was read; once
/// more with the newer note if something (the app) did. Refuses a note in the Trash. Returns what was written.
pub(crate) fn rewrite_text(
    store: &NoteStore,
    id: i64,
    mut edit: impl FnMut(&StoredNote) -> Result<(String, String), String>,
) -> Result<(String, String), String> {
    let mut note = find(store, id)?;
    for _ in 0..2 {
        if note.deleted_at.is_some() {
            return Err(format!("note {id} is in the Trash; restore_note brings it back first"));
        }
        let (title, body) = edit(&note)?;
        if title == note.title && body == note.body {
            return Ok((title, body));
        }
        match store.save_text(id, &title, &body, note.revision).map_err(db)? {
            SaveOutcome::Saved { .. } => return Ok((title, body)),
            SaveOutcome::Conflict { theirs } => note = theirs,
            SaveOutcome::Gone => return Err(format!("note {id} was deleted")),
        }
    }
    Err(format!("note {id} keeps changing; nothing was written, try again"))
}

pub fn update_note(library: &Library, params: UpdateNoteParams) -> Result<String, String> {
    let store = &library.store;
    let id = params.id;
    let note = find(store, id)?;
    if note.deleted_at.is_some() {
        return Err(format!("note {id} is in the Trash; restore_note brings it back first"));
    }
    // Everything that can be refused is checked before anything is written.
    let title = match params.title.as_deref().map(str::trim) {
        Some("") => return Err("`title` must not be empty".into()),
        title => title.map(str::to_string),
    };
    if params.body.is_some() && params.revision.is_none() {
        return Err("replacing the body needs `revision`: read the note with get_note first and pass its revision".into());
    }
    let notebooks = store.list_notebooks().map_err(db)?;
    // Empty values mean "keep", as omitting them does ("Inbox" is how to say the Inbox).
    let notebook = params.notebook.as_deref().map(str::trim).filter(|path| !path.is_empty());
    let notebook_id = notebook.map(|path| resolve(&notebooks, path)).transpose()?;
    let tags = match &params.tags {
        _ if params.clear_tags => Some(Vec::new()),
        Some(names) if names.iter().any(|name| !name.trim().is_empty()) => Some(names.clone()),
        _ => None,
    };
    let status_id = match params.status.as_deref() {
        Some(name) => Some(status_match::resolve(&store.list_statuses().map_err(db)?, name, library.language)?),
        None => None,
    };
    let nothing_to_change = title.is_none()
        && params.body.is_none()
        && notebook_id.is_none()
        && tags.is_none()
        && status_id.is_none()
        && params.pinned.is_none();
    if nothing_to_change {
        return Err("nothing to change: give at least one of title, body, notebook, tags, status, pinned".into());
    }

    let mut changed = Vec::new();
    let after = |error: String| {
        format!("note {id}: {error} (the changes before it were saved; check the note with get_note)")
    };
    let mut final_title = note.title.clone();
    if let (Some(body), Some(revision)) = (&params.body, params.revision) {
        // A whole new body was written from what the model read: refused if the note changed since.
        let title = title.clone().unwrap_or_else(|| note.title.clone());
        let unchanged = note.revision == revision && title == note.title && *body == note.body;
        if !unchanged {
            match store.save_text(id, &title, body, revision).map_err(db)? {
                SaveOutcome::Saved { .. } => {}
                SaveOutcome::Conflict { theirs } => {
                    return Err(format!(
                        "note {id} changed since revision {revision} (now {}); nothing was written. Read it again \
                         with get_note and redo the edit on the new text",
                        theirs.revision
                    ));
                }
                SaveOutcome::Gone => return Err(format!("note {id} was deleted")),
            }
        }
        final_title = title;
    } else if let Some(title) = &title {
        final_title = rewrite_text(store, id, |note| Ok((title.clone(), note.body.clone())))?.0;
    }
    if title.is_some() || params.body.is_some() {
        changed.extend(title.as_ref().map(|_| "title".to_string()));
        changed.extend(params.body.as_ref().map(|_| "body".to_string()));
    }
    if let Some(names) = &tags {
        let wanted = tag_ids(store, names).map_err(after)?;
        // As stored now: the app may have tagged the note meanwhile.
        let current = find(store, id).map_err(after)?.tag_ids;
        for tag in current.iter().filter(|tag| !wanted.contains(tag)) {
            store.remove_tag(id, *tag).map_err(|error| after(db(error)))?;
        }
        for tag in wanted.iter().filter(|tag| !current.contains(tag)) {
            store.add_tag(id, *tag).map_err(|error| after(db(error)))?;
        }
        changed.push("tags".into());
    }
    if let Some(status) = status_id {
        store.set_status(id, status).map_err(|error| after(db(error)))?;
        changed.push("status".into());
    }
    if let Some(pinned) = params.pinned {
        store.set_pinned(id, pinned).map_err(|error| after(db(error)))?;
        changed.push(if pinned { "pinned" } else { "unpinned" }.into());
    }
    if let Some(notebook) = notebook_id {
        store.set_notebook(id, notebook).map_err(|error| after(db(error)))?;
        changed.push(format!("moved to {}", location(&notebooks, notebook)));
    }
    Ok(format!("Updated note {id} \"{final_title}\": {}.", changed.join(", ")))
}

pub fn replace_in_note(library: &Library, params: ReplaceInNoteParams) -> Result<String, String> {
    let (id, old, new) = (params.id, params.old_text.as_str(), params.new_text.as_str());
    if old.is_empty() {
        return Err("`old_text` must not be empty".into());
    }
    let mut replaced = 0;
    let (title, _) = rewrite_text(&library.store, id, |note| {
        replaced = note.body.matches(old).count();
        if replaced == 0 {
            return Err(format!("`old_text` is not in note {id}; re-read it with get_note and copy the text exactly"));
        }
        if replaced > 1 && !params.replace_all {
            return Err(format!(
                "`old_text` appears {replaced} times in note {id}; include more of the text around it, \
                 or set replace_all"
            ));
        }
        let body = if params.replace_all { note.body.replace(old, new) } else { note.body.replacen(old, new, 1) };
        Ok((note.title.clone(), body))
    })?;
    let times = if replaced == 1 { "1 place".to_string() } else { format!("{replaced} places") };
    Ok(format!("Replaced the text in {times} in note {id} \"{title}\"."))
}

pub fn delete_note(library: &Library, params: NoteIdParams) -> Result<String, String> {
    let note = find(&library.store, params.id)?;
    if !library.store.trash(note.id).map_err(db)? {
        return Ok(format!("Note {} \"{}\" is already in the Trash.", note.id, note.title));
    }
    Ok(format!("Moved note {} \"{}\" to the Trash (restore_note brings it back).", note.id, note.title))
}

pub fn restore_note(library: &Library, params: NoteIdParams) -> Result<String, String> {
    let store = &library.store;
    let note = find(store, params.id)?;
    if !store.restore(note.id).map_err(db)? {
        return Ok(format!("Note {} \"{}\" is not in the Trash.", note.id, note.title));
    }
    let notebooks = store.list_notebooks().map_err(db)?;
    let place = location(&notebooks, note.notebook_id);
    Ok(format!("Restored note {} \"{}\" to {place}.", note.id, note.title))
}

#[cfg(test)]
#[path = "note_edit_ops_tests.rs"]
mod tests;
