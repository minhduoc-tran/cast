//! All pickable emojis in the system picker's order, and searching them.

use cast_matching::fold;
use emojis::{Emoji, Group, UnicodeVersion};

use crate::cldr_keywords::{self, Keywords};

/// Newer emojis than this are left out: the system font draws them as empty
/// boxes. (Apple ships each Unicode emoji release about half a year later;
/// macOS 26.4 brought Unicode 17.)
const NEWEST_DRAWABLE: UnicodeVersion = UnicodeVersion::new(17, 0);

/// How well something matches, best first. Marks decide between Vietnamese
/// words that only differ by them: "tim" is a heart, "tím" is purple, and
/// both fold to "tim".
const EXACT: u8 = 0;
const EXACT_WITHOUT_MARKS: u8 = 1;
const PREFIX: u8 = 2;
const NO_MATCH: u8 = 3;

/// Sort key of a match, best first:
/// 1. the query is one of the emoji's names ("fire" → 🔥, ":joy:" → 😂);
/// 2. the worst-matching query word (whole word, then word start);
/// 3. its names hold every query word (🔥 "lửa" before 🚒 "xe cứu hoả");
/// 4. a keyword is the query, or starts with it.
type Rank = (u8, u8, u8, u8);

/// Lowercase phrases as words joined by single spaces, one per line, with
/// and without marks: "trái tim màu đỏ\ntrái tim" / "trai tim mau do\ntrai tim".
#[derive(Debug, Default)]
struct Phrases {
    marked: String,
    folded: String,
}

impl Phrases {
    fn new<'a>(phrases: impl Iterator<Item = &'a str>) -> Self {
        let lines: Vec<String> =
            phrases.map(|phrase| words(&phrase.to_lowercase()).join(" ")).filter(|line| !line.is_empty()).collect();
        let marked = lines.join("\n");
        Self { folded: fold(&marked), marked }
    }

    /// How `word` (and its folded form) matches a word of these phrases.
    fn word_match(&self, marked: &str, folded: &str) -> u8 {
        if has_word(&self.marked, marked, true) {
            EXACT
        } else if has_word(&self.folded, folded, true) {
            EXACT_WITHOUT_MARKS
        } else if has_word(&self.folded, folded, false) {
            PREFIX
        } else {
            NO_MATCH
        }
    }

    /// How a whole query phrase matches one of these phrases.
    fn phrase_match(&self, query: &QueryWords) -> u8 {
        let (marked, folded) = (query.marked.join(" "), query.folded.join(" "));
        if self.marked.lines().any(|line| line == marked) {
            EXACT
        } else if self.folded.lines().any(|line| line == folded) {
            EXACT_WITHOUT_MARKS
        } else if self.folded.lines().any(|line| line.starts_with(&folded)) {
            PREFIX
        } else {
            NO_MATCH
        }
    }
}

/// A query split into words, lowercase, with marks and folded.
struct QueryWords {
    marked: Vec<String>,
    folded: Vec<String>,
}

impl QueryWords {
    fn new(query: &str) -> Self {
        let marked = words(&query.to_lowercase());
        let folded = marked.iter().map(|word| fold(word)).collect();
        Self { marked, folded }
    }

    fn pairs(&self) -> impl Iterator<Item = (&str, &str)> {
        self.marked.iter().zip(&self.folded).map(|(marked, folded)| (marked.as_str(), folded.as_str()))
    }
}

#[derive(Debug)]
pub struct EmojiEntry {
    emoji: &'static Emoji,
    keywords: Keywords,
    /// Unicode and Vietnamese names and shortcodes.
    names: Phrases,
    /// The loose CLDR keywords, English and Vietnamese.
    tags: Phrases,
}

impl EmojiEntry {
    fn new(emoji: &'static Emoji, keywords: Keywords) -> Self {
        let names = Phrases::new(std::iter::once(emoji.name()).chain(keywords.vi_name()).chain(emoji.shortcodes()));
        let tags = Phrases::new(keywords.en.split('|').chain(keywords.vi.split('|')));
        Self { emoji, keywords, names, tags }
    }

    pub fn as_str(&self) -> &'static str {
        self.emoji.as_str()
    }

    /// Unicode's English name: "face with tears of joy".
    pub fn name(&self) -> &'static str {
        self.emoji.name()
    }

    /// The CLDR Vietnamese name, when there is one.
    pub fn vi_name(&self) -> Option<&'static str> {
        self.keywords.vi_name()
    }

    /// GitHub-style shortcode: "joy" (shown as ":joy:").
    pub fn shortcode(&self) -> Option<&'static str> {
        self.emoji.shortcode()
    }

    pub fn group(&self) -> Group {
        self.emoji.group()
    }

    /// `None` unless every query word starts a word of the names or tags.
    fn rank(&self, query: &QueryWords) -> Option<Rank> {
        let mut worst_word = EXACT;
        let mut worst_in_names = EXACT;
        for (marked, folded) in query.pairs() {
            let in_names = self.names.word_match(marked, folded);
            let word = in_names.min(self.tags.word_match(marked, folded));
            if word == NO_MATCH {
                return None;
            }
            worst_word = worst_word.max(word);
            worst_in_names = worst_in_names.max(in_names);
        }
        let is_name = self.names.phrase_match(query);
        let is_name = if is_name <= EXACT_WITHOUT_MARKS { is_name } else { NO_MATCH };
        Some((is_name, worst_word, worst_in_names, self.tags.phrase_match(query)))
    }
}

#[derive(Debug)]
pub struct EmojiCatalog {
    entries: Vec<EmojiEntry>,
}

impl EmojiCatalog {
    /// Builds the catalog (a few ms: ~1,900 emojis, folding their keywords).
    pub fn load() -> Self {
        let keywords = cldr_keywords::load();
        let entries = emojis::iter()
            .filter(|emoji| emoji.unicode_version() <= NEWEST_DRAWABLE)
            .map(|emoji| {
                let key = cldr_keywords::cldr_key(emoji.as_str());
                EmojiEntry::new(emoji, keywords.get(key.as_str()).copied().unwrap_or_default())
            })
            .collect();
        Self { entries }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn get(&self, index: usize) -> Option<&EmojiEntry> {
        self.entries.get(index)
    }

    /// The entry showing `emoji` (any skin tone or variation of it).
    pub fn find(&self, emoji: &str) -> Option<usize> {
        let emoji = emojis::get(emoji)?.as_str();
        self.entries.iter().position(|entry| entry.as_str() == emoji)
    }

    /// Indexes of the emojis with a word starting with each word of `query`
    /// (marks optional), best match first (see `Rank`), then in picker
    /// order. A pasted emoji ("❤️", "#️⃣") finds itself; a blank query
    /// matches nothing.
    pub fn search(&self, query: &str) -> Vec<usize> {
        let text = query;
        let query = QueryWords::new(text);
        if query.folded.is_empty() {
            return self.find(text.trim()).into_iter().collect();
        }
        let mut ranked: Vec<(Rank, usize)> =
            self.entries.iter().enumerate().filter_map(|(index, entry)| Some((entry.rank(&query)?, index))).collect();
        ranked.sort_unstable();
        ranked.into_iter().map(|(_, index)| index).collect()
    }
}

/// Words of `text` split on anything but letters, digits and combining
/// accents (some keyboards type "tím" as "ti" + U+0301 + "m").
fn words(text: &str) -> Vec<String> {
    let is_word_char = |c: char| c.is_alphanumeric() || ('\u{300}'..='\u{36f}').contains(&c);
    text.split(|c: char| !is_word_char(c)).filter(|word| !word.is_empty()).map(str::to_owned).collect()
}

/// Whether a word of `key` (words follow a space or newline) is `word`
/// (`whole`) or starts with it.
fn has_word(key: &str, word: &str, whole: bool) -> bool {
    let is_boundary = |byte: Option<&u8>| matches!(byte, None | Some(b' ' | b'\n'));
    key.match_indices(word).any(|(at, _)| {
        let starts = at == 0 || is_boundary(key.as_bytes().get(at - 1));
        starts && (!whole || is_boundary(key.as_bytes().get(at + word.len())))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn top(catalog: &EmojiCatalog, query: &str) -> &'static str {
        let first = catalog.search(query)[0];
        catalog.get(first).unwrap().as_str()
    }

    #[test]
    fn loads_every_group_in_picker_order() {
        let catalog = EmojiCatalog::load();
        assert!(catalog.len() > 1800, "{}", catalog.len());
        assert_eq!(catalog.get(0).unwrap().as_str(), "😀");
        assert_eq!(catalog.get(catalog.len() - 1).unwrap().group(), Group::Flags);
    }

    #[test]
    fn finds_by_english_name_keyword_and_shortcode() {
        let catalog = EmojiCatalog::load();
        assert_eq!(top(&catalog, "face with tears of joy"), "😂");
        assert_eq!(top(&catalog, ":joy:"), "😂");
        assert!(catalog.search("love").iter().any(|&index| catalog.get(index).unwrap().as_str() == "❤️"));
    }

    #[test]
    fn finds_by_vietnamese_with_or_without_marks() {
        let catalog = EmojiCatalog::load();
        assert_eq!(top(&catalog, "cờ việt nam"), "🇻🇳");
        assert_eq!(top(&catalog, "co viet nam"), "🇻🇳");
        let heart = catalog.find("❤️").unwrap();
        assert!(catalog.search("trái tim").contains(&heart));
        assert_eq!(catalog.get(heart).unwrap().vi_name(), Some("trái tim màu đỏ"));
    }

    #[test]
    fn words_match_at_word_starts_only() {
        let catalog = EmojiCatalog::load();
        // "art" is inside "heart" but starts no word of it.
        let heart = catalog.find("❤️").unwrap();
        assert!(!catalog.search("art").contains(&heart));
        assert!(catalog.search("   ").is_empty());
        assert!(catalog.search("zzzqqq").is_empty());
    }

    #[test]
    fn the_own_name_ranks_first() {
        let catalog = EmojiCatalog::load();
        // "fire" is 🔥's name; "fire engine", "firecracker"… only start with it.
        assert_eq!(top(&catalog, "fire"), "🔥");
    }

    #[test]
    fn marks_tell_heart_from_purple() {
        let catalog = EmojiCatalog::load();
        let heart = catalog.find("❤️").unwrap();
        let purple = catalog.find("💜").unwrap();
        let position = |query, index| catalog.search(query).iter().position(|&found| found == index).unwrap();
        let hyacinth = catalog.find("🪻").unwrap();
        // "tim" (heart) and "tím" (purple) fold the same; the marks decide.
        assert!(position("tim", heart) < position("tim", hyacinth));
        assert!(position("tím", purple) < position("tím", heart));
        // Whole words beat word starts: "time" (clocks) starts with "tim".
        let clock = catalog.find("⏰").unwrap();
        assert!(position("tim", heart) < position("tim", clock));
    }

    #[test]
    fn a_pasted_emoji_or_decomposed_marks_still_match() {
        let catalog = EmojiCatalog::load();
        assert_eq!(top(&catalog, "❤️"), "❤️");
        assert_eq!(top(&catalog, "#️⃣"), "#️⃣");
        let purple = catalog.find("💜").unwrap();
        assert!(catalog.search("ti\u{301}m").contains(&purple));
    }

    #[test]
    fn find_ignores_the_variation_selector() {
        let catalog = EmojiCatalog::load();
        assert_eq!(catalog.find("❤"), catalog.find("❤️"));
    }
}
