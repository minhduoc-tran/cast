//! The emoji picker's data: every emoji the system font can draw, grouped
//! like the system picker, searchable by English and Vietnamese keywords
//! (Unicode CLDR annotations), plus the recently used ones. Drawing the grid
//! and pasting are the shell's job.

mod cldr_keywords;
mod emoji_catalog;
mod recent_emojis;

pub use emoji_catalog::{EmojiCatalog, EmojiEntry};
pub use emojis::Group as EmojiGroup;
pub use recent_emojis::RecentEmojis;
