//! Clipboard history: what was copied (text or images), newest first, held
//! in memory for as long as cast runs. Watching the system pasteboard and
//! pasting are the shell's job; this crate only keeps and searches clips.

mod clip_entry;
mod clipboard_history;

pub use clip_entry::{ClipContent, ClipEntry, ClipId, ClipImage};
pub use clipboard_history::{ClipboardHistory, HistoryLimits, MAX_TEXT_BYTES};
