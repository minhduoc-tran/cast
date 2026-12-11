//! The tool that adds notebooks: create_notebook. A path ("Work/Projects/2026") makes every notebook along it that
//! is missing, like `mkdir -p`; the ones that exist (matched case-insensitively, as everywhere) are kept.

use crate::library_access::Library;
use crate::notebook_paths::{INBOX, path_of};
use crate::params::CreateNotebookParams;

/// Longest notebook name accepted: a name, not a sentence.
const MAX_NAME_CHARS: usize = 100;

fn db(error: impl std::fmt::Display) -> String {
    format!("database error: {error}")
}

pub fn create_notebook(library: &Library, params: CreateNotebookParams) -> Result<String, String> {
    let store = &library.store;
    let segments: Vec<&str> = params.path.split('/').map(str::trim).filter(|segment| !segment.is_empty()).collect();
    // Everything that can be refused is checked before anything is created.
    let Some(first) = segments.first() else {
        return Err("`path` must name a notebook, like \"Work\" or \"Work/Projects\"".into());
    };
    if first.eq_ignore_ascii_case(INBOX) {
        return Err(format!("\"{INBOX}\" is where notes without a notebook live; it can't be a notebook or hold one"));
    }
    if let Some(long) = segments.iter().find(|segment| segment.chars().count() > MAX_NAME_CHARS) {
        return Err(format!("notebook names are at most {MAX_NAME_CHARS} characters: \"{long}\""));
    }

    let mut notebooks = store.list_notebooks().map_err(db)?;
    let mut parent: Option<i64> = None;
    let mut created = 0;
    for segment in &segments {
        let existing = notebooks
            .iter()
            .find(|notebook| notebook.parent_id == parent && notebook.name.trim().to_lowercase() == segment.to_lowercase());
        let id = match existing {
            Some(notebook) => notebook.id,
            None => {
                let notebook = store.create_notebook(segment, parent).map_err(db)?;
                created += 1;
                notebooks.push(notebook.clone());
                notebook.id
            }
        };
        parent = Some(id);
    }
    let path = parent.and_then(|id| path_of(&notebooks, id)).unwrap_or_else(|| params.path.trim().to_string());
    Ok(match created {
        0 => format!("Notebook \"{path}\" already exists; nothing was created."),
        1 => format!("Created notebook \"{path}\"."),
        count => format!("Created notebook \"{path}\" ({count} notebooks along the path were new)."),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use cast_config::Language;
    use cast_storage::NoteStore;

    fn library() -> Library {
        Library { store: NoteStore::open_in_memory().unwrap(), language: Language::En }
    }

    fn create(library: &Library, path: &str) -> Result<String, String> {
        create_notebook(library, CreateNotebookParams { path: path.into() })
    }

    #[test]
    fn creates_every_missing_notebook_along_the_path() {
        let library = library();
        let text = create(&library, " Work / Projects ").unwrap();
        assert!(text.contains("\"Work/Projects\" (2 notebooks"), "{text}");
        let text = create(&library, "work/projects/2026").unwrap();
        assert_eq!(text, "Created notebook \"Work/Projects/2026\".");
        assert_eq!(library.store.list_notebooks().unwrap().len(), 3);
    }

    #[test]
    fn an_existing_notebook_is_kept() {
        let library = library();
        create(&library, "Home").unwrap();
        assert!(create(&library, "HOME").unwrap().contains("already exists"));
        assert_eq!(library.store.list_notebooks().unwrap().len(), 1);
    }

    #[test]
    fn refuses_before_creating_anything() {
        let library = library();
        assert!(create(&library, " / ").is_err());
        assert!(create(&library, "inbox/Ideas").unwrap_err().contains("Inbox"));
        assert!(create(&library, &format!("Work/{}", "x".repeat(101))).is_err());
        assert!(library.store.list_notebooks().unwrap().is_empty());
    }
}
