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
pub struct GetNoteParams {
    /// Id of the note, as returned by create_note or search_notes.
    pub id: i64,
}
