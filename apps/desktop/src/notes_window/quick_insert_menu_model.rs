//! What the caret's menu lists and what choosing a row writes: an insert from the catalog for a
//! "/word", a note to link to for a "[[title", a language for a "```" being typed, an attribute
//! (`title=""`, `line=`) after the fence's language, or a word that finishes the one being typed in a code block.

use std::ops::Range;

use cast_notes::{
    Completion, ExpansionContext, FenceAttribute, FenceChoice, QuickInsert, Token, code_completions, expand,
    fence_attribute_choices, fence_choices, fence_insertion, find_code_word, find_fence_attribute_token, find_fence_token,
    find_note_link_token, find_token, matching, note_link,
};

/// A row of the menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum MenuEntry {
    Insert(QuickInsert),
    /// A note a `[[` link can point at.
    Note { id: i64, title: String },
    /// A language or framework for the fence being typed.
    Fence(FenceChoice),
    /// An attribute after the fence's language.
    FenceAttribute(FenceAttribute),
    /// A word that finishes the code being typed.
    Completion(Completion),
}

impl MenuEntry {
    /// The heading the row sits under: a catalog section (0-2), 3 for notes, 4 for languages, 5 for
    /// frameworks; none for completions and fence attributes.
    pub fn heading(&self) -> Option<usize> {
        match self {
            Self::Insert(entry) => Some(entry.section() as usize),
            Self::Note { .. } => Some(3),
            Self::Fence(FenceChoice::Framework(_)) => Some(5),
            Self::Fence(_) => Some(4),
            Self::Completion(_) | Self::FenceAttribute(_) => None,
        }
    }
}

/// What opened the menu, which tells how to find its token again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum MenuSource {
    Slash,
    NoteLink,
    Fence,
    FenceAttribute,
    CodeWord,
}

impl MenuSource {
    /// The token of this kind the caret at `caret` ends, if any.
    pub fn token_at(self, text: &str, caret: usize) -> Option<Token> {
        match self {
            Self::Slash => find_token(text, caret),
            Self::NoteLink => find_note_link_token(text, caret),
            Self::Fence => find_fence_token(text, caret),
            Self::FenceAttribute => find_fence_attribute_token(text, caret),
            Self::CodeWord => find_code_word(text, caret).map(|word| word.token),
        }
    }
}

/// The entries shown for the token under the caret.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct QuickInsertMenu {
    pub source: MenuSource,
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
    let (source, token, entries): (MenuSource, Token, Vec<MenuEntry>) = if let Some(word) = find_code_word(text, caret)
    {
        let entries = code_completions(text, &word).into_iter().map(MenuEntry::Completion).collect();
        (MenuSource::CodeWord, word.token, entries)
    } else if let Some(token) = find_fence_token(text, caret) {
        let entries = fence_choices(&token.query).into_iter().map(MenuEntry::Fence).collect();
        (MenuSource::Fence, token, entries)
    } else if let Some(token) = find_fence_attribute_token(text, caret) {
        let entries = fence_attribute_choices(text, &token).into_iter().map(MenuEntry::FenceAttribute).collect();
        (MenuSource::FenceAttribute, token, entries)
    } else if let Some(token) = find_token(text, caret) {
        let entries = matching(&token.query).into_iter().map(MenuEntry::Insert).collect();
        (MenuSource::Slash, token, entries)
    } else {
        let token = find_note_link_token(text, caret)?;
        let entries = notes(&token.query).into_iter().map(|(id, title)| MenuEntry::Note { id, title }).collect();
        (MenuSource::NoteLink, token, entries)
    };
    if entries.is_empty() {
        return None;
    }
    let highlight = before.filter(|menu| menu.entries == entries).map_or(0, |menu| menu.highlight);
    Some(QuickInsertMenu { source, token, entries, highlight })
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
        MenuEntry::Fence(choice) => return fence_insertion(text, token, *choice),
        MenuEntry::FenceAttribute(attribute) => {
            let (template, caret) = attribute.template();
            (template.to_owned(), caret)
        }
        MenuEntry::Completion(completion) => (completion.word.clone(), completion.word.len()),
    };
    (token.range.clone(), text, token.range.start + caret)
}

/// The child of the menu's list that row `index` is: rows come after the heading of their group.
pub(super) fn row_child_index(entries: &[MenuEntry], index: usize) -> usize {
    let headings = (0..=index.min(entries.len().saturating_sub(1))).filter(|&row| starts_group(entries, row)).count();
    index + headings
}

/// Whether row `index` is the first under a heading (scrolling to it shows the heading too).
pub(super) fn starts_group(entries: &[MenuEntry], index: usize) -> bool {
    let heading = entries.get(index).and_then(MenuEntry::heading);
    heading.is_some() && (index == 0 || entries.get(index - 1).and_then(MenuEntry::heading) != heading)
}

#[cfg(test)]
#[path = "quick_insert_menu_model_tests.rs"]
mod tests;
