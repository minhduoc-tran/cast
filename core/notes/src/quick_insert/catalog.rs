//! The entries of the "/" menu, their sections, and how a typed query ranks them.

use crate::code_syntax::{CodeFramework, CodeLanguage};
use crate::markdown_blocks::AlertKind;

/// A group of entries under its own heading in the menu, in menu order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Section {
    Basic,
    Code,
    Alert,
}

/// Something the "/" menu can insert.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuickInsert {
    Heading1,
    Heading2,
    Heading3,
    Heading4,
    Bullet,
    Numbered,
    Todo,
    Quote,
    Divider,
    Table,
    Link,
    /// A link to another note: opens the note list (`[[`).
    NoteLink,
    Image,
    Bold,
    Italic,
    Strike,
    InlineCode,
    Date,
    Code,
    Mermaid,
    /// A fenced code block in that language.
    CodeIn(CodeLanguage),
    /// A code block for a framework: ```` ```py django ````.
    CodeFor(CodeFramework),
    /// A `> [!NOTE]` (and so on) alert.
    Alert(AlertKind),
}

impl QuickInsert {
    /// The entries that carry no language or alert kind, in menu order (UI names are listed in this order).
    pub const PLAIN: [QuickInsert; 20] = [
        Self::Heading1,
        Self::Heading2,
        Self::Heading3,
        Self::Heading4,
        Self::Bullet,
        Self::Numbered,
        Self::Todo,
        Self::Quote,
        Self::Divider,
        Self::Table,
        Self::Link,
        Self::NoteLink,
        Self::Image,
        Self::Bold,
        Self::Italic,
        Self::Strike,
        Self::InlineCode,
        Self::Date,
        Self::Code,
        Self::Mermaid,
    ];

    /// Every entry, in menu order: the plain ones, a code block per language and per framework, the
    /// alerts.
    pub fn all() -> impl Iterator<Item = QuickInsert> {
        Self::PLAIN
            .into_iter()
            .chain(CodeLanguage::ALL.map(Self::CodeIn))
            .chain(CodeFramework::ALL.map(Self::CodeFor))
            .chain(AlertKind::ALL.map(Self::Alert))
    }

    /// Its position in [`Self::PLAIN`] (`None` for a language or an alert).
    pub fn plain_index(self) -> Option<usize> {
        Self::PLAIN.iter().position(|entry| *entry == self)
    }

    pub fn section(self) -> Section {
        match self {
            Self::Code | Self::Mermaid | Self::CodeIn(_) | Self::CodeFor(_) => Section::Code,
            Self::Alert(_) => Section::Alert,
            _ => Section::Basic,
        }
    }

    /// Text that goes inside the line rather than on a line of its own.
    pub fn is_inline(self) -> bool {
        matches!(
            self,
            Self::Link
                | Self::NoteLink
                | Self::Image
                | Self::Bold
                | Self::Italic
                | Self::Strike
                | Self::InlineCode
                | Self::Date
        )
    }

    /// What the user can type to find this entry; the first is the main one.
    pub fn keywords(self) -> &'static [&'static str] {
        match self {
            Self::Heading1 => &["h1", "heading1", "title"],
            Self::Heading2 => &["h2", "heading2"],
            Self::Heading3 => &["h3", "heading3"],
            Self::Heading4 => &["h4", "heading4"],
            Self::Bullet => &["bullet", "list", "ul"],
            Self::Numbered => &["numbered", "ol"],
            Self::Todo => &["todo", "checklist", "task"],
            Self::Quote => &["quote", "blockquote"],
            Self::Divider => &["hr", "divider", "rule", "horizontal", "line"],
            Self::Table => &["table"],
            Self::Link => &["link", "url"],
            Self::NoteLink => &["notelink", "wikilink", "backlink"],
            Self::Image => &["image", "img", "picture"],
            Self::Bold => &["bold", "strong"],
            Self::Italic => &["italic", "em"],
            Self::Strike => &["strike", "strikethrough", "del"],
            Self::InlineCode => &["inlinecode", "inline", "code"],
            Self::Date => &["date", "today"],
            Self::Code => &["code", "codeblock", "fence"],
            Self::Mermaid => &["mermaid", "flow", "diagram", "flowchart"],
            Self::CodeIn(language) => language.aliases(),
            Self::CodeFor(framework) => framework.aliases(),
            Self::Alert(AlertKind::Note) => &["note", "alert", "info", "callout"],
            Self::Alert(AlertKind::Tip) => &["tip", "alert", "hint", "callout"],
            Self::Alert(AlertKind::Important) => &["important", "alert", "callout"],
            Self::Alert(AlertKind::Warning) => &["warning", "alert", "warn", "callout"],
            Self::Alert(AlertKind::Caution) => &["caution", "alert", "danger", "callout"],
        }
    }

    /// How well `query` (lowercase) fits: lower is better, `None` is no match.
    /// The main keyword itself, a prefix of it, prefix of another, inside one, letters in order.
    fn rank(self, query: &str) -> Option<u8> {
        let keywords = self.keywords();
        if keywords[0] == query {
            return Some(0);
        }
        if keywords[0].starts_with(query) {
            return Some(1);
        }
        let best = |rank: u8, fits: &dyn Fn(&str) -> bool| keywords.iter().any(|word| fits(word)).then_some(rank);
        // Every language also answers to "code".
        let code_block = matches!(self, Self::CodeIn(_) | Self::CodeFor(_)) && "code".starts_with(query);
        best(2, &|word| word.starts_with(query))
            .or(code_block.then_some(2))
            .or_else(|| best(3, &|word| word.contains(query)))
            .or_else(|| best(4, &|word| is_subsequence(query, word)))
    }
}

fn is_subsequence(query: &str, word: &str) -> bool {
    let mut letters = word.chars();
    query.chars().all(|wanted| letters.any(|letter| letter == wanted))
}

/// The entries `query` fits, grouped by section: the section with the best match comes first (ties in
/// menu order), and inside a section the best matches first, then menu order. An empty query lists all.
pub fn matching(query: &str) -> Vec<QuickInsert> {
    let query = query.to_lowercase();
    let ranked: Vec<(u8, QuickInsert)> =
        QuickInsert::all().filter_map(|entry| entry.rank(&query).map(|rank| (rank, entry))).collect();
    let section_best = |section: Section| {
        ranked.iter().filter(|(_, entry)| entry.section() == section).map(|(rank, _)| *rank).min().unwrap_or(u8::MAX)
    };
    let mut keyed: Vec<((u8, Section, u8), QuickInsert)> = ranked
        .iter()
        .map(|&(rank, entry)| ((section_best(entry.section()), entry.section(), rank), entry))
        .collect();
    // Stable: equal keys stay in menu order.
    keyed.sort_by_key(|(key, _)| *key);
    keyed.into_iter().map(|(_, entry)| entry).collect()
}

#[cfg(test)]
#[path = "catalog_tests.rs"]
mod tests;
