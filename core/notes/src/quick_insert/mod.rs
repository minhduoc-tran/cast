//! The "/" menu: find the token being typed, filter the catalog, expand the
//! chosen entry into text.

mod catalog;
mod snippet;
mod token;

pub use catalog::{QuickInsert, matching};
pub use snippet::{Expansion, ExpansionContext, expand};
pub use token::{Token, find_token};
