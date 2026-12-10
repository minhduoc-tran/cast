//! The "/" menu: find the token being typed, filter the catalog, expand the
//! chosen entry into text.

mod catalog;
mod snippet;
mod token;

pub use catalog::{QuickInsert, Section, matching};
pub use snippet::{Expansion, ExpansionContext, expand};
pub use token::{NOTE_LINK_PREFIX, Token, find_note_link_token, find_token, note_link, note_link_target};
