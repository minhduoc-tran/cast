//! What the "/" menu lists and what choosing a row writes: an insert from the catalog for a "/word",
//! or a note to link to for a "[[title".

use std::ops::Range;

use cast_notes::{ExpansionContext, QuickInsert, Token, expand, find_note_link_token, find_token, matching, note_link};

/// A row of the menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum MenuEntry {
    Insert(QuickInsert),
    /// A note a `[[` link can point at.
    Note { id: i64, title: String },
}

impl MenuEntry {
    /// Which heading the row sits under: a catalog section (0-2), or 3 for notes.
    pub fn heading(&self) -> usize {
        match self {
            Self::Insert(entry) => entry.section() as usize,
            Self::Note { .. } => 3,
        }
    }
}

/// The entries shown for the token under the caret.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct QuickInsertMenu {
    pub token: Token,
    pub entries: Vec<MenuEntry>,
    pub highlight: usize,
}

/// The menu for `caret` in `text`, keeping the highlight if the token and its matches did not change.
/// `notes` lists the notes whose title holds a query, best first.
pub(super) fn menu_at(
    text: &str,
    caret: usize,
    before: Option<&QuickInsertMenu>,
    notes: impl FnOnce(&str) -> Vec<(i64, String)>,
) -> Option<QuickInsertMenu> {
    let (token, entries): (Token, Vec<MenuEntry>) = if let Some(token) = find_token(text, caret) {
        let entries = matching(&token.query).into_iter().map(MenuEntry::Insert).collect();
        (token, entries)
    } else {
        let token = find_note_link_token(text, caret)?;
        let entries = notes(&token.query).into_iter().map(|(id, title)| MenuEntry::Note { id, title }).collect();
        (token, entries)
    };
    if entries.is_empty() {
        return None;
    }
    let highlight = before.filter(|menu| menu.entries == entries).map_or(0, |menu| menu.highlight);
    Some(QuickInsertMenu { token, entries, highlight })
}

/// What choosing `entry` for `token` does to `text`: the byte range to replace, the text, and where the
/// caret goes (a byte offset in the new text).
pub(super) fn insertion(text: &str, token: &Token, entry: &MenuEntry, today: &str) -> (Range<usize>, String, usize) {
    let (text, caret) = match entry {
        MenuEntry::Insert(entry) => {
            let context = ExpansionContext::after(&text[..token.range.start], today);
            let expansion = expand(*entry, &context);
            (expansion.text, expansion.caret)
        }
        MenuEntry::Note { id, title } => {
            let link = note_link(*id, title);
            let len = link.len();
            (link, len)
        }
    };
    (token.range.clone(), text, token.range.start + caret)
}

/// The child of the menu's list that row `index` is: rows come after the heading of their group.
pub(super) fn row_child_index(entries: &[MenuEntry], index: usize) -> usize {
    let headings = (0..=index.min(entries.len().saturating_sub(1)))
        .filter(|&row| row == 0 || entries[row].heading() != entries[row - 1].heading())
        .count();
    index + headings
}

/// Whether row `index` is the first under its heading (scrolling to it shows the heading too).
pub(super) fn starts_group(entries: &[MenuEntry], index: usize) -> bool {
    index == 0 || entries.get(index).map(MenuEntry::heading) != entries.get(index - 1).map(MenuEntry::heading)
}

#[cfg(test)]
#[path = "quick_insert_menu_model_tests.rs"]
mod tests;
