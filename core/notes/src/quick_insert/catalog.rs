//! The entries of the "/" menu and how a typed query ranks them.

/// Most entries the menu shows.
const MAX_MATCHES: usize = 8;

/// Something the "/" menu can insert.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuickInsert {
    Heading1,
    Heading2,
    Heading3,
    Bullet,
    Numbered,
    Todo,
    Code,
    Quote,
    Divider,
    Table,
    Mermaid,
    Link,
    Date,
}

impl QuickInsert {
    /// Every entry, in menu order.
    pub const ALL: [QuickInsert; 13] = [
        Self::Heading1,
        Self::Heading2,
        Self::Heading3,
        Self::Bullet,
        Self::Numbered,
        Self::Todo,
        Self::Code,
        Self::Quote,
        Self::Divider,
        Self::Table,
        Self::Mermaid,
        Self::Link,
        Self::Date,
    ];

    /// What the user can type to find this entry; the first is the main one.
    pub fn keywords(self) -> &'static [&'static str] {
        match self {
            Self::Heading1 => &["h1", "heading1", "title"],
            Self::Heading2 => &["h2", "heading2"],
            Self::Heading3 => &["h3", "heading3"],
            Self::Bullet => &["bullet", "list", "ul"],
            Self::Numbered => &["numbered", "ol"],
            Self::Todo => &["todo", "checklist", "task"],
            Self::Code => &["code", "codeblock"],
            Self::Quote => &["quote", "blockquote"],
            Self::Divider => &["divider", "hr", "line"],
            Self::Table => &["table"],
            Self::Mermaid => &["mermaid", "flow", "diagram", "flowchart"],
            Self::Link => &["link", "url"],
            Self::Date => &["date", "today"],
        }
    }

    /// How well `query` (lowercase) fits: lower is better, `None` is no match.
    /// Prefix of the main keyword, prefix of another, inside one, letters in order.
    fn rank(self, query: &str) -> Option<u8> {
        let keywords = self.keywords();
        if keywords[0].starts_with(query) {
            return Some(0);
        }
        let best = |rank: u8, fits: &dyn Fn(&str) -> bool| keywords.iter().any(|word| fits(word)).then_some(rank);
        best(1, &|word| word.starts_with(query))
            .or_else(|| best(2, &|word| word.contains(query)))
            .or_else(|| best(3, &|word| is_subsequence(query, word)))
    }
}

fn is_subsequence(query: &str, word: &str) -> bool {
    let mut letters = word.chars();
    query.chars().all(|wanted| letters.any(|letter| letter == wanted))
}

/// The entries `query` fits, best first, at most eight. An empty query gives
/// the first eight in menu order.
pub fn matching(query: &str) -> Vec<QuickInsert> {
    let query = query.to_lowercase();
    let mut ranked: Vec<(u8, QuickInsert)> =
        QuickInsert::ALL.into_iter().filter_map(|entry| entry.rank(&query).map(|rank| (rank, entry))).collect();
    // Stable: equal ranks stay in menu order.
    ranked.sort_by_key(|(rank, _)| *rank);
    ranked.into_iter().map(|(_, entry)| entry).take(MAX_MATCHES).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_query_lists_the_first_eight() {
        let all = matching("");
        assert_eq!(all.len(), 8);
        assert_eq!(all[..3], [QuickInsert::Heading1, QuickInsert::Heading2, QuickInsert::Heading3]);
    }

    #[test]
    fn h_finds_the_headings_first() {
        let found = matching("h");
        assert_eq!(found[..3], [QuickInsert::Heading1, QuickInsert::Heading2, QuickInsert::Heading3]);
        assert_eq!(found[3], QuickInsert::Divider);
    }

    #[test]
    fn exact_and_prefix_keywords() {
        assert_eq!(matching("h2"), [QuickInsert::Heading2]);
        assert_eq!(matching("TODO"), [QuickInsert::Todo]);
        assert_eq!(matching("check"), [QuickInsert::Todo]);
        assert_eq!(matching("tab"), [QuickInsert::Table]);
        assert_eq!(matching("num"), [QuickInsert::Numbered]);
    }

    #[test]
    fn mermaid_is_found_by_its_aliases() {
        assert_eq!(matching("mermaid"), [QuickInsert::Mermaid]);
        assert_eq!(matching("flow"), [QuickInsert::Mermaid]);
        assert_eq!(matching("diag"), [QuickInsert::Mermaid]);
    }

    #[test]
    fn letters_in_order_still_match() {
        assert_eq!(matching("chk"), [QuickInsert::Todo]);
        assert_eq!(matching("dvd"), [QuickInsert::Divider]);
    }

    #[test]
    fn a_main_keyword_prefix_beats_an_alias() {
        // "t": todo, table (main keywords) before title/task/today (aliases).
        let found = matching("t");
        assert_eq!(found[..2], [QuickInsert::Todo, QuickInsert::Table]);
        assert!(found.contains(&QuickInsert::Heading1));
    }

    #[test]
    fn an_unknown_query_finds_nothing() {
        assert!(matching("zzz").is_empty());
        assert!(matching("h1x").is_empty());
    }

    #[test]
    fn every_entry_is_reachable_by_its_main_keyword() {
        for entry in QuickInsert::ALL {
            assert_eq!(matching(entry.keywords()[0])[0], entry);
        }
    }
}
