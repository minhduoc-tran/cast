//! The MCP server: one thin handler per tool, each opening the library fresh for its call.

use rmcp::{
    ErrorData, ServerHandler,
    handler::server::wrapper::Parameters,
    model::{CallToolResult, ContentBlock},
    tool, tool_handler, tool_router,
};

use crate::library_access::{self, Library};
use crate::params::{AppendToNoteParams, CreateNoteParams, CreateNotebookParams, GetNoteParams, SearchNotesParams};
use crate::{note_read_ops, note_write_ops, notebook_write_ops};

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

    #[tool(description = "Search the user's notes (most recently edited first). `query` words are matched \
        case-insensitively in title and Markdown body; omit it to list recent notes. Optional filters: notebook \
        path, tag, status. Returns id, title, notebook, tags, status, update time and a snippet; \
        use get_note for the full text.")]
    async fn search_notes(&self, Parameters(p): Parameters<SearchNotesParams>) -> Result<CallToolResult, ErrorData> {
        run(|library| note_read_ops::search_notes(library, p))
    }

    #[tool(description = "Read one note by id: title, metadata and the full Markdown body.")]
    async fn get_note(&self, Parameters(p): Parameters<GetNoteParams>) -> Result<CallToolResult, ErrorData> {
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
        re-read notes, append_to_note to add to one that exists, create_notebook to make a notebook (\"Work/Projects\"). \
        You cannot delete or overwrite notes or notebooks."
)]
impl ServerHandler for NotesServer {}
