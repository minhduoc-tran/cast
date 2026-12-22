//! The MCP server: one thin handler per tool, each opening the library fresh for its call.

use rmcp::{
    ErrorData, ServerHandler,
    handler::server::wrapper::Parameters,
    model::{CallToolResult, ContentBlock},
    tool, tool_handler, tool_router,
};

use crate::library_access::{self, Library};
use crate::params::{
    AppendToNoteParams, CreateNoteParams, CreateNotebookParams, MoveNotebookParams, NoteIdParams, NotebookPathParams,
    RenameNotebookParams, ReplaceInNoteParams, SearchNotesParams, UpdateNoteParams,
};
use crate::{note_edit_ops, note_read_ops, note_write_ops, notebook_edit_ops, notebook_write_ops};

#[derive(Clone, Default)]
pub struct NotesServer;

/// Runs `work` on a freshly opened library; failures become tool errors the model can read.
fn run(work: impl FnOnce(&Library) -> Result<String, String>) -> Result<CallToolResult, ErrorData> {
    let outcome = library_access::open().and_then(|library| work(&library));
    Ok(match outcome {
        Ok(text) => CallToolResult::success(vec![ContentBlock::text(text)]),
        Err(message) => CallToolResult::error(vec![ContentBlock::text(message)]),
    })
}

#[tool_router]
impl NotesServer {
    #[tool(description = "Create a note in the user's cast Notes. Use it whenever the user says to note/save/remember \
        something (\"note this\", \"ghi chú lại\"). `body` is Markdown (a ```mermaid fenced block renders as a \
        diagram in the app; a code block can name its file and first line: ```php title=\"src/Order.php\" line=12). Goes to the Inbox unless `notebook` \
        (a path like \"Work/Projects\") is given; tags that do not exist are created. Returns the new note id.")]
    async fn create_note(&self, Parameters(p): Parameters<CreateNoteParams>) -> Result<CallToolResult, ErrorData> {
        run(|library| note_write_ops::create_note(library, p))
    }

    #[tool(description = "Add Markdown text to the end of an existing note (after a blank line). \
        Does not change the title; fails if the note is in the Trash or gone.")]
    async fn append_to_note(
        &self,
        Parameters(p): Parameters<AppendToNoteParams>,
    ) -> Result<CallToolResult, ErrorData> {
        run(|library| note_write_ops::append_to_note(library, p))
    }

    #[tool(description = "Change an existing note: any of its title, whole Markdown body, notebook, tags (the \
        list given replaces the old one), status and pin. Only the fields given change. Replacing the body needs the \
        `revision` from get_note, and is refused if the note changed since; for a small edit of the text prefer \
        replace_in_note. Fails if the note is in the Trash.")]
    async fn update_note(&self, Parameters(p): Parameters<UpdateNoteParams>) -> Result<CallToolResult, ErrorData> {
        run(|library| note_edit_ops::update_note(library, p))
    }

    #[tool(description = "Edit part of a note's Markdown body: replaces `old_text` (copied exactly from get_note) \
        with `new_text`; empty `new_text` deletes it. `old_text` must appear once, unless replace_all is set.")]
    async fn replace_in_note(
        &self,
        Parameters(p): Parameters<ReplaceInNoteParams>,
    ) -> Result<CallToolResult, ErrorData> {
        run(|library| note_edit_ops::replace_in_note(library, p))
    }

    #[tool(description = "Delete a note: it moves to the Trash, where the user (or restore_note) can bring it \
        back. Only when the user asks for it.")]
    async fn delete_note(&self, Parameters(p): Parameters<NoteIdParams>) -> Result<CallToolResult, ErrorData> {
        run(|library| note_edit_ops::delete_note(library, p))
    }

    #[tool(description = "Take a note out of the Trash, back into its notebook (the Inbox if that is gone). \
        search_notes with include_trash finds trashed notes.")]
    async fn restore_note(&self, Parameters(p): Parameters<NoteIdParams>) -> Result<CallToolResult, ErrorData> {
        run(|library| note_edit_ops::restore_note(library, p))
    }

    #[tool(description = "Search the user's notes (most recently edited first). `query` words are matched \
        case-insensitively in title and Markdown body; omit it to list recent notes. Optional filters: notebook \
        path, tag, status. Returns id, title, notebook, tags, status, update time and a snippet; \
        use get_note for the full text.")]
    async fn search_notes(&self, Parameters(p): Parameters<SearchNotesParams>) -> Result<CallToolResult, ErrorData> {
        run(|library| note_read_ops::search_notes(library, p))
    }

    #[tool(description = "Read one note by id: title, revision, metadata and the full Markdown body.")]
    async fn get_note(&self, Parameters(p): Parameters<NoteIdParams>) -> Result<CallToolResult, ErrorData> {
        run(|library| note_read_ops::get_note(library, p))
    }

    #[tool(description = "List the notebooks as paths (\"Work/Projects\") with how many notes each holds. \
        The Inbox is the default place for new notes.")]
    async fn list_notebooks(&self) -> Result<CallToolResult, ErrorData> {
        run(note_read_ops::list_notebooks)
    }

    #[tool(description = "Create a notebook in the user's cast Notes. `path` is \"Work\" or \"Work/Projects\" (a \
        notebook inside another); every missing notebook along it is created, existing ones are kept. Use it when \
        the user asks for a new notebook, or before create_note when they want a note in a notebook that does not \
        exist yet (create_note refuses unknown notebooks).")]
    async fn create_notebook(
        &self,
        Parameters(p): Parameters<CreateNotebookParams>,
    ) -> Result<CallToolResult, ErrorData> {
        run(|library| notebook_write_ops::create_notebook(library, p))
    }

    #[tool(description = "Rename a notebook: `path` (\"Work/Projects\") gets `new_name` (one name, no \"/\"); \
        it keeps its place, notes and notebooks.")]
    async fn rename_notebook(
        &self,
        Parameters(p): Parameters<RenameNotebookParams>,
    ) -> Result<CallToolResult, ErrorData> {
        run(|library| notebook_edit_ops::rename_notebook(library, p))
    }

    #[tool(description = "Move a notebook, with its notes and notebooks, into another one (`parent`, a path) or \
        to the top level (`parent` omitted).")]
    async fn move_notebook(&self, Parameters(p): Parameters<MoveNotebookParams>) -> Result<CallToolResult, ErrorData> {
        run(|library| notebook_edit_ops::move_notebook(library, p))
    }

    #[tool(description = "Delete a notebook and every notebook inside it. Their notes are not lost: they go to the \
        Trash (restored, to the Inbox), but the notebooks themselves can't be brought back. Only when the user asks \
        for it.")]
    async fn delete_notebook(
        &self,
        Parameters(p): Parameters<NotebookPathParams>,
    ) -> Result<CallToolResult, ErrorData> {
        run(|library| notebook_edit_ops::delete_notebook(library, p))
    }

    #[tool(description = "List the tags with how many notes use each.")]
    async fn list_tags(&self) -> Result<CallToolResult, ErrorData> {
        run(note_read_ops::list_tags)
    }

    #[tool(description = "List the statuses a note can have (names accepted by create_note and search_notes).")]
    async fn list_statuses(&self) -> Result<CallToolResult, ErrorData> {
        run(note_read_ops::list_statuses)
    }
}

#[tool_handler(
    name = "cast-notes",
    instructions = "Read and write the user's cast Notes (a Markdown notebook app). \
        When the user asks you to note, save or remember something (\"note this\", \"ghi chú lại\"), \
        call create_note. Unless the user names a notebook, leave `notebook` out so it goes to the Inbox. \
        Write the note in the user's language. Bodies are Markdown; a ```mermaid code block \
        (flowchart, sequenceDiagram…) renders as a diagram in the app. Use search_notes and get_note to find and \
        re-read notes. To change a note: append_to_note adds to its end, replace_in_note edits part of its text, \
        update_note changes its title, body, notebook, tags, status or pin. delete_note moves a note to the Trash \
        (restore_note brings it back); delete only when the user asks. Notebooks: create_notebook, rename_notebook, \
        move_notebook, delete_notebook (its notes go to the Trash). An open Notes window shows the changes within a second or two."
)]
impl ServerHandler for NotesServer {}
