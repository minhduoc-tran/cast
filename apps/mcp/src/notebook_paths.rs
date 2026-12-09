//! Notebooks are a tree; the tools talk about them as "Parent/Child" paths. `None` is the Inbox.

use cast_storage::StoredNotebook;

/// The Inbox is not a notebook row: notes without a notebook live there.
pub const INBOX: &str = "Inbox";

/// "Work/Projects" for a notebook, `None` (the Inbox) for a notebook id that does not exist.
pub fn path_of(notebooks: &[StoredNotebook], id: i64) -> Option<String> {
    let mut names = Vec::new();
    let mut current = notebooks.iter().find(|notebook| notebook.id == id)?;
    loop {
        names.push(current.name.as_str());
        match current.parent_id {
            None => break,
            Some(parent) if names.len() <= notebooks.len() => current = notebooks.iter().find(|n| n.id == parent)?,
            Some(_) => return None, // a cycle: never happens, but never loops either
        }
    }
    names.reverse();
    Some(names.join("/"))
}

/// Where a note lives, as shown to the model.
pub fn location(notebooks: &[StoredNotebook], notebook_id: Option<i64>) -> String {
    notebook_id.and_then(|id| path_of(notebooks, id)).unwrap_or_else(|| INBOX.to_string())
}

/// Every notebook path, sorted, with its id.
pub fn all_paths(notebooks: &[StoredNotebook]) -> Vec<(i64, String)> {
    let mut paths: Vec<_> = notebooks.iter().filter_map(|n| Some((n.id, path_of(notebooks, n.id)?))).collect();
    paths.sort_by_key(|(_, path)| path.to_lowercase());
    paths
}

/// The notebook id a path names (`None`: the Inbox), matching each segment case-insensitively.
/// Errors with the list of existing notebooks.
pub fn resolve(notebooks: &[StoredNotebook], path: &str) -> Result<Option<i64>, String> {
    let segments: Vec<&str> = path.split('/').map(str::trim).filter(|segment| !segment.is_empty()).collect();
    let mut parent: Option<i64> = None;
    for segment in &segments {
        let found = notebooks
            .iter()
            .find(|n| n.parent_id == parent && n.name.trim().to_lowercase() == segment.to_lowercase());
        match found {
            Some(notebook) => parent = Some(notebook.id),
            None if segments.len() == 1 && segment.eq_ignore_ascii_case(INBOX) => return Ok(None),
            None => return Err(unknown_notebook(notebooks, path)),
        }
    }
    if segments.is_empty() { Ok(None) } else { Ok(parent) }
}

/// `id` and every notebook below it.
pub fn subtree_ids(notebooks: &[StoredNotebook], id: i64) -> Vec<i64> {
    let mut ids = vec![id];
    let mut next = 0;
    while next < ids.len() {
        let parent = ids[next];
        next += 1;
        let children: Vec<i64> =
            notebooks.iter().filter(|n| n.parent_id == Some(parent) && !ids.contains(&n.id)).map(|n| n.id).collect();
        ids.extend(children);
    }
    ids
}

fn unknown_notebook(notebooks: &[StoredNotebook], path: &str) -> String {
    let existing: Vec<String> = all_paths(notebooks).into_iter().map(|(_, path)| path).collect();
    format!(
        "No notebook \"{path}\". Existing notebooks: {}. Omit `notebook` (or use \"{INBOX}\") for the Inbox.",
        if existing.is_empty() { "(none)".to_string() } else { existing.join(", ") }
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use cast_storage::NoteStore;

    fn tree() -> (Vec<StoredNotebook>, i64, i64) {
        let store = NoteStore::open_in_memory().unwrap();
        let work = store.create_notebook("Work", None).unwrap();
        let projects = store.create_notebook("Projects", Some(work.id)).unwrap();
        store.create_notebook("Home", None).unwrap();
        (store.list_notebooks().unwrap(), work.id, projects.id)
    }

    #[test]
    fn resolves_nested_paths_ignoring_case_and_spaces() {
        let (notebooks, work, projects) = tree();
        assert_eq!(resolve(&notebooks, "Work/Projects"), Ok(Some(projects)));
        assert_eq!(resolve(&notebooks, " work / PROJECTS/ "), Ok(Some(projects)));
        assert_eq!(resolve(&notebooks, "work"), Ok(Some(work)));
    }

    #[test]
    fn inbox_is_no_notebook() {
        let (notebooks, ..) = tree();
        assert_eq!(resolve(&notebooks, ""), Ok(None));
        assert_eq!(resolve(&notebooks, "inbox"), Ok(None));
    }

    #[test]
    fn an_unknown_path_lists_the_notebooks() {
        let (notebooks, ..) = tree();
        let error = resolve(&notebooks, "Work/Nope").unwrap_err();
        assert!(error.contains("Home, Work, Work/Projects"), "{error}");
        // A child is only found under its own parent.
        assert!(resolve(&notebooks, "Projects").is_err());
    }

    #[test]
    fn paths_and_subtrees() {
        let (notebooks, work, projects) = tree();
        assert_eq!(path_of(&notebooks, projects).as_deref(), Some("Work/Projects"));
        assert_eq!(location(&notebooks, None), "Inbox");
        assert_eq!(location(&notebooks, Some(9999)), "Inbox");
        assert_eq!(subtree_ids(&notebooks, work), vec![work, projects]);
    }
}
