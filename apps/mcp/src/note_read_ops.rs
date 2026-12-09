//! The tools that only read: search_notes, get_note and the three lists.

use std::collections::HashMap;

use cast_storage::StoredNote;

use crate::library_access::Library;
use crate::note_format::{iso_local, matches_query, snippet};
use crate::notebook_paths::{INBOX, all_paths, location, resolve, subtree_ids};
use crate::params::{GetNoteParams, SearchNotesParams};
use crate::status_match;

const DEFAULT_LIMIT: usize = 20;
const MAX_LIMIT: usize = 100;

fn db(error: impl std::fmt::Display) -> String {
    format!("database error: {error}")
}

/// "notebook: …, tags: …, status: …, updated: …" for one note.
fn describe(library: &Library, note: &StoredNote) -> Result<String, String> {
    let store = &library.store;
    let notebooks = store.list_notebooks().map_err(db)?;
    let tags = store.list_tags().map_err(db)?;
    let statuses = store.list_statuses().map_err(db)?;
    let tag_names: Vec<&str> =
        note.tag_ids.iter().filter_map(|id| tags.iter().find(|t| t.id == *id)).map(|t| t.name.as_str()).collect();
    Ok(format!(
        "notebook: {} | tags: {} | status: {} | updated: {}{}{}",
        location(&notebooks, note.notebook_id),
        if tag_names.is_empty() { "-".to_string() } else { tag_names.join(", ") },
        status_match::name_of(&statuses, note.status, library.language),
        iso_local(note.updated_at),
        if note.pinned { " | pinned" } else { "" },
        if note.deleted_at.is_some() { " | IN TRASH" } else { "" },
    ))
}

pub fn get_note(library: &Library, params: GetNoteParams) -> Result<String, String> {
    let note = library.store.get(params.id).map_err(db)?.ok_or_else(|| format!("no note {}", params.id))?;
    Ok(format!("# {}\nid: {} | {}\n\n{}", note.title, note.id, describe(library, &note)?, note.body))
}

pub fn search_notes(library: &Library, params: SearchNotesParams) -> Result<String, String> {
    let store = &library.store;
    let notebooks = store.list_notebooks().map_err(db)?;
    let tags = store.list_tags().map_err(db)?;
    let statuses = store.list_statuses().map_err(db)?;

    // Notebook filter: `Some(None)` is the Inbox, `Some(Some(ids))` a notebook and what is below it.
    let notebook_filter = match params.notebook.as_deref().map(str::trim).filter(|path| !path.is_empty()) {
        Some(path) => Some(resolve(&notebooks, path)?.map(|id| subtree_ids(&notebooks, id))),
        None => None,
    };
    let tag_filter = match params.tag.as_deref().map(str::trim).filter(|name| !name.is_empty()) {
        Some(name) => Some(
            tags.iter().find(|tag| tag.name.to_lowercase() == name.to_lowercase()).map(|tag| tag.id).ok_or_else(
                || {
                    let names: Vec<&str> = tags.iter().map(|tag| tag.name.as_str()).collect();
                    format!("No tag \"{name}\". Tags: {}", names.join(", "))
                },
            )?,
        ),
        None => None,
    };
    let status_filter = match params.status.as_deref().map(str::trim).filter(|name| !name.is_empty()) {
        Some(name) => Some(status_match::resolve(&statuses, name, library.language)?),
        None => None,
    };
    let query = params.query.as_deref().unwrap_or("").trim();
    let limit = params.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);

    let mut notes = store.list().map_err(db)?;
    notes.sort_by(|a, b| b.updated_at.cmp(&a.updated_at).then(b.id.cmp(&a.id)));
    let found: Vec<&StoredNote> = notes
        .iter()
        .filter(|note| params.include_trash || note.deleted_at.is_none())
        .filter(|note| match &notebook_filter {
            None => true,
            Some(None) => note.notebook_id.is_none_or(|id| !notebooks.iter().any(|n| n.id == id)),
            Some(Some(ids)) => note.notebook_id.is_some_and(|id| ids.contains(&id)),
        })
        .filter(|note| tag_filter.is_none_or(|tag| note.tag_ids.contains(&tag)))
        .filter(|note| status_filter.is_none_or(|status| note.status == status))
        .filter(|note| matches_query(&note.title, &note.body, query))
        .collect();

    if found.is_empty() {
        return Ok("No notes found.".to_string());
    }
    let mut out = format!("{} note(s) found, showing {}:\n", found.len(), found.len().min(limit));
    for note in found.into_iter().take(limit) {
        let title = if note.title.trim().is_empty() { "(untitled)" } else { note.title.as_str() };
        out.push_str(&format!("\n#{} {title}\n  {}\n", note.id, describe(library, note)?));
        let text = snippet(&note.body, query);
        if !text.is_empty() {
            out.push_str(&format!("  {text}\n"));
        }
    }
    Ok(out)
}

pub fn list_notebooks(library: &Library) -> Result<String, String> {
    let notebooks = library.store.list_notebooks().map_err(db)?;
    let notes = library.store.list().map_err(db)?;
    let mut counts: HashMap<Option<i64>, usize> = HashMap::new();
    for note in notes.iter().filter(|note| note.deleted_at.is_none()) {
        let known = note.notebook_id.filter(|id| notebooks.iter().any(|n| n.id == *id));
        *counts.entry(known).or_default() += 1;
    }
    let mut out = format!("{INBOX} (default): {} notes\n", counts.get(&None).copied().unwrap_or(0));
    for (id, path) in all_paths(&notebooks) {
        out.push_str(&format!("{path}: {} notes\n", counts.get(&Some(id)).copied().unwrap_or(0)));
    }
    out.push_str("(counts are the notes directly in each notebook, Trash excluded)");
    Ok(out)
}

pub fn list_tags(library: &Library) -> Result<String, String> {
    let tags = library.store.list_tags().map_err(db)?;
    if tags.is_empty() {
        return Ok("No tags yet.".to_string());
    }
    let notes = library.store.list().map_err(db)?;
    let lines: Vec<String> = tags
        .iter()
        .map(|tag| {
            let count = notes.iter().filter(|n| n.deleted_at.is_none() && n.tag_ids.contains(&tag.id)).count();
            format!("{}: {count} notes", tag.name)
        })
        .collect();
    Ok(lines.join("\n"))
}

pub fn list_statuses(library: &Library) -> Result<String, String> {
    let statuses = library.store.list_statuses().map_err(db)?;
    let lines: Vec<String> = statuses
        .iter()
        .map(|status| {
            let name = status_match::display_name(status, library.language);
            if status.builtin { name } else { format!("{name} (custom)") }
        })
        .collect();
    Ok(format!("{}\n(\"none\" clears the status)", lines.join("\n")))
}

#[cfg(test)]
#[path = "note_read_ops_tests.rs"]
mod tests;
