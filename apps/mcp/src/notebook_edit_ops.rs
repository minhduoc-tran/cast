//! The tools that change notebooks that exist: rename_notebook, move_notebook and delete_notebook. Deleting a
//! notebook removes it and every notebook inside it; their notes go to the Trash (restored, to the Inbox).

use cast_storage::StoredNotebook;

use crate::library_access::{Library, db};
use crate::notebook_paths::{INBOX, path_of, resolve, subtree_ids};
use crate::notebook_write_ops::MAX_NAME_CHARS;
use crate::params::{MoveNotebookParams, NotebookPathParams, RenameNotebookParams};

/// The notebook `path` names; the Inbox is refused (it is not a notebook).
fn existing(notebooks: &[StoredNotebook], path: &str) -> Result<i64, String> {
    resolve(notebooks, path)?.ok_or_else(|| format!("\"{INBOX}\" is not a notebook; name one like \"Work/Projects\""))
}

/// Whether `parent` already holds a notebook called `name` other than `except` (case-insensitive).
fn has_namesake(notebooks: &[StoredNotebook], parent: Option<i64>, name: &str, except: i64) -> bool {
    let name = name.to_lowercase();
    notebooks.iter().any(|n| n.parent_id == parent && n.id != except && n.name.trim().to_lowercase() == name)
}

fn path(notebooks: &[StoredNotebook], id: i64) -> String {
    path_of(notebooks, id).unwrap_or_default()
}

pub fn rename_notebook(library: &Library, params: RenameNotebookParams) -> Result<String, String> {
    let store = &library.store;
    let notebooks = store.list_notebooks().map_err(db)?;
    let id = existing(&notebooks, &params.path)?;
    let name = params.new_name.trim();
    if name.is_empty() || name.contains('/') {
        return Err("`new_name` must be one name, not empty and without \"/\" (move_notebook changes the parent)".into());
    }
    if name.chars().count() > MAX_NAME_CHARS {
        return Err(format!("notebook names are at most {MAX_NAME_CHARS} characters"));
    }
    let notebook = notebooks.iter().find(|n| n.id == id).ok_or("the notebook vanished")?;
    if notebook.parent_id.is_none() && name.eq_ignore_ascii_case(INBOX) {
        return Err(format!("\"{INBOX}\" is where notes without a notebook live; pick another name"));
    }
    if has_namesake(&notebooks, notebook.parent_id, name, id) {
        return Err(format!("a notebook called \"{name}\" is already there"));
    }
    let before = path(&notebooks, id);
    if !store.rename_notebook(id, name).map_err(db)? {
        return Err("the notebook was deleted meanwhile; nothing was renamed".into());
    }
    let after = path(&store.list_notebooks().map_err(db)?, id);
    Ok(format!("Renamed notebook \"{before}\" to \"{after}\"."))
}

pub fn move_notebook(library: &Library, params: MoveNotebookParams) -> Result<String, String> {
    let store = &library.store;
    let notebooks = store.list_notebooks().map_err(db)?;
    let id = existing(&notebooks, &params.path)?;
    let parent = match params.parent.as_deref() {
        Some(path) => resolve(&notebooks, path)?,
        None => None,
    };
    let notebook = notebooks.iter().find(|n| n.id == id).ok_or("the notebook vanished")?;
    if notebook.parent_id == parent {
        return Ok(format!("Notebook \"{}\" is already there; nothing was moved.", path(&notebooks, id)));
    }
    if parent.is_some_and(|parent| subtree_ids(&notebooks, id).contains(&parent)) {
        return Err("a notebook can't go inside itself or a notebook inside it".into());
    }
    if parent.is_none() && notebook.name.trim().eq_ignore_ascii_case(INBOX) {
        return Err(format!("a notebook called \"{INBOX}\" can't go to the top: that is where the Inbox is"));
    }
    if has_namesake(&notebooks, parent, &notebook.name, id) {
        return Err(format!("the new place already has a notebook called \"{}\"", notebook.name));
    }
    let before = path(&notebooks, id);
    if !store.move_notebook(id, parent).map_err(db)? {
        return Err("the notebook could not be moved there (it changed meanwhile); try again".into());
    }
    let after = path(&store.list_notebooks().map_err(db)?, id);
    Ok(format!("Moved notebook \"{before}\" to \"{after}\"."))
}

pub fn delete_notebook(library: &Library, params: NotebookPathParams) -> Result<String, String> {
    let store = &library.store;
    let notebooks = store.list_notebooks().map_err(db)?;
    let id = existing(&notebooks, &params.path)?;
    let inside = subtree_ids(&notebooks, id).len() - 1;
    let name = path(&notebooks, id);
    let trashed = store.delete_notebook(id).map_err(db)?;
    let inside = match inside {
        0 => String::new(),
        1 => " and the notebook inside it".into(),
        count => format!(" and the {count} notebooks inside it"),
    };
    Ok(format!(
        "Deleted notebook \"{name}\"{inside}; {trashed} note(s) went to the Trash (restore_note puts one back, \
         in the Inbox)."
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use cast_config::Language;
    use cast_storage::NoteStore;

    fn library() -> Library {
        let library = Library { store: NoteStore::open_in_memory().unwrap(), language: Language::En };
        let work = library.store.create_notebook("Work", None).unwrap();
        library.store.create_notebook("Projects", Some(work.id)).unwrap();
        library.store.create_notebook("Home", None).unwrap();
        library
    }

    fn rename(path: &str, new_name: &str) -> RenameNotebookParams {
        RenameNotebookParams { path: path.into(), new_name: new_name.into() }
    }

    fn move_to(path: &str, parent: Option<&str>) -> MoveNotebookParams {
        MoveNotebookParams { path: path.into(), parent: parent.map(Into::into) }
    }

    #[test]
    fn renames_and_refuses_bad_names() {
        let library = library();
        let text = rename_notebook(&library, rename("work/projects", " Plans ")).unwrap();
        assert_eq!(text, "Renamed notebook \"Work/Projects\" to \"Work/Plans\".");
        assert!(rename_notebook(&library, rename("Home", "WORK")).unwrap_err().contains("already there"));
        assert!(rename_notebook(&library, rename("Home", "a/b")).is_err());
        assert!(rename_notebook(&library, rename("Home", "inbox")).is_err());
        assert!(rename_notebook(&library, rename("Inbox", "x")).is_err());
        // Its own name in another case is fine.
        assert!(rename_notebook(&library, rename("Home", "HOME")).is_ok());
    }

    #[test]
    fn moves_under_another_and_back_to_the_top() {
        let library = library();
        let text = move_notebook(&library, move_to("Home", Some("Work/Projects"))).unwrap();
        assert_eq!(text, "Moved notebook \"Home\" to \"Work/Projects/Home\".");
        let text = move_notebook(&library, move_to("Work/Projects/Home", None)).unwrap();
        assert_eq!(text, "Moved notebook \"Work/Projects/Home\" to \"Home\".");
        assert!(move_notebook(&library, move_to("Home", Some(""))).unwrap().contains("already there"));
        assert!(move_notebook(&library, move_to("Work", Some("Work/Projects"))).unwrap_err().contains("itself"));
        library.store.create_notebook("Home", Some(1)).unwrap();
        assert!(move_notebook(&library, move_to("Home", Some("Work"))).unwrap_err().contains("already has"));
        library.store.create_notebook("Inbox", Some(1)).unwrap();
        assert!(move_notebook(&library, move_to("Work/Inbox", None)).unwrap_err().contains("Inbox"));
    }

    #[test]
    fn delete_trashes_the_notes_of_the_whole_subtree() {
        let library = library();
        library.store.create(Some(1)).unwrap();
        library.store.create(Some(2)).unwrap();
        library.store.create(Some(3)).unwrap();
        let text = delete_notebook(&library, NotebookPathParams { path: "work".into() }).unwrap();
        assert!(text.contains("\"Work\" and the notebook inside it; 2 note(s)"), "{text}");
        let names: Vec<String> = library.store.list_notebooks().unwrap().into_iter().map(|n| n.name).collect();
        assert_eq!(names, ["Home"]);
        assert!(delete_notebook(&library, NotebookPathParams { path: "Inbox".into() }).is_err());
        assert!(delete_notebook(&library, NotebookPathParams { path: "Nope".into() }).is_err());
    }
}
