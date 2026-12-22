//! `cast-mcp`: an MCP server over stdio that lets AI chats (Claude Code, Codex CLI…) write to and
//! read the user's cast Notes. stdout carries the protocol; every log goes to stderr.

mod library_access;
mod note_edit_ops;
mod note_format;
mod note_read_ops;
mod note_write_ops;
mod notebook_edit_ops;
mod notebook_write_ops;
mod notebook_paths;
mod params;
mod server;
mod status_match;

use rmcp::{ServiceExt, transport::stdio};

#[tokio::main]
async fn main() {
    if let Err(error) = serve().await {
        eprintln!("cast-mcp: {error}");
        std::process::exit(1);
    }
}

async fn serve() -> Result<(), Box<dyn std::error::Error>> {
    let running = server::NotesServer.serve(stdio()).await?;
    running.waiting().await?;
    Ok(())
}
