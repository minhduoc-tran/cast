//! The arguments of each tool. Doc comments become the JSON-schema descriptions the model reads.

use schemars::JsonSchema;
use serde::Deserialize;

#[derive(Debug, Deserialize, JsonSchema)]
pub struct CreateNoteParams {
    /// Note title, one line, plain text (no leading `#`).
    pub title: String,
    /// Note body in Markdown (may be empty if the title says it all). A ```mermaid fenced block renders
    /// as a diagram in the app.
    #[serde(default)]
    pub body: String,
    /// Notebook path such as "Work/Projects" (case-insensitive). Omit for the Inbox.
    /// An unknown path is an error that lists the existing notebooks (use list_notebooks).
    pub notebook: Option<String>,
    /// Tag names to attach; tags that do not exist yet are created.
    #[serde(default)]
    pub tags: Vec<String>,
    /// Status name: Active, On Hold, Completed, Dropped (English or Vietnamese), a custom status, or "none".
    pub status: Option<String>,
    /// Pin the note to the top of its list. Default false.
    #[serde(default)]
    pub pinned: bool,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct CreateNotebookParams {
    /// Notebook path such as "Work" or "Work/Projects" (a notebook inside another). Every missing notebook along
    /// the path is created; existing ones (matched case-insensitively) are kept.
    pub path: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct AppendToNoteParams {
    /// Id of the note, as returned by create_note or search_notes.
    pub id: i64,
    /// Markdown to add at the end of the note, after a blank line.
    pub text: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct SearchNotesParams {
    /// Words to look for in titles and bodies, case-insensitive; every word must appear.
    /// Empty or omitted: the most recently edited notes.
    pub query: Option<String>,
    /// Only notes in this notebook path (and the notebooks below it). "Inbox" for the Inbox.
    pub notebook: Option<String>,
    /// Only notes with this tag name.
    pub tag: Option<String>,
    /// Only notes with this status name (same names as create_note).
    pub status: Option<String>,
    /// Most notes to return. Default 20, at most 100.
    pub limit: Option<usize>,
    /// Also search the Trash. Default false.
    #[serde(default)]
    pub include_trash: bool,
}


#[derive(Debug, Deserialize, JsonSchema)]
pub struct UpdateNoteParams {
    /// Id of the note, as returned by create_note or search_notes.
    pub id: i64,
    /// New title, one line, plain text. Omit to keep it.
    pub title: Option<String>,
    /// New Markdown body: replaces the whole text. Needs `revision`. Omit to keep it. For a small change prefer
    /// replace_in_note, which can't drop text by accident.
    pub body: Option<String>,
    /// The `revision` get_note showed. Required with `body`: if the note changed since (the user typed in it),
    /// nothing is written and you re-read it.
    pub revision: Option<i64>,
    /// Move the note to this notebook path ("Work/Projects"); "Inbox" for the Inbox. Omit (or "") to keep it.
    pub notebook: Option<String>,
    /// The note's tags from now on (missing ones are created). Omit (or []) to keep them; see clear_tags.
    pub tags: Option<Vec<String>>,
    /// Remove every tag. Default false.
    #[serde(default)]
    pub clear_tags: bool,
    /// New status name (as in create_note), or "none" to clear it. Omit to keep it.
    pub status: Option<String>,
    /// Pin (true) or unpin (false). Omit to keep it.
    pub pinned: Option<bool>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ReplaceInNoteParams {
    /// Id of the note, as returned by create_note or search_notes.
    pub id: i64,
    /// Exact text to find in the body (copy it from get_note, including spaces and line breaks).
    pub old_text: String,
    /// What it becomes; empty deletes it.
    #[serde(default)]
    pub new_text: String,
    /// Replace every occurrence. Default false: `old_text` must then appear exactly once.
    #[serde(default)]
    pub replace_all: bool,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct NoteIdParams {
    /// Id of the note, as returned by create_note or search_notes.
    pub id: i64,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct RenameNotebookParams {
    /// Path of the notebook to rename, such as "Work/Projects".
    pub path: String,
    /// Its new name: one name, not a path (no "/").
    pub new_name: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct MoveNotebookParams {
    /// Path of the notebook to move, such as "Work/Projects". Its notes and notebooks move with it.
    pub path: String,
    /// Path of the notebook to put it in. Omit (or "") to move it to the top level.
    pub parent: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct NotebookPathParams {
    /// Notebook path such as "Work/Projects".
    pub path: String,
}
