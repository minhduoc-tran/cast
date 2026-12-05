//! Scores how well a query matches a name. Higher is better; `None` = no match.
//!
//! Tiers, best first (case-insensitive):
//! exact > prefix > start of a later word > initials ("vsc" → Visual Studio Code)
//! > substring anywhere.

pub const SCORE_EXACT: u32 = 1000;
pub const SCORE_PREFIX: u32 = 800;
pub const SCORE_WORD_PREFIX: u32 = 600;
pub const SCORE_INITIALS: u32 = 500;
pub const SCORE_SUBSTRING: u32 = 300;

pub fn match_score(query: &str, name: &str) -> Option<u32> {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return None;
    }
    let name = name.to_lowercase();

    if name == query {
        Some(SCORE_EXACT)
    } else if name.starts_with(&query) {
        Some(SCORE_PREFIX)
    } else if words(&name).any(|word| word.starts_with(&query)) {
        Some(SCORE_WORD_PREFIX)
    } else if initials(&name).starts_with(&query) {
        Some(SCORE_INITIALS)
    } else if name.contains(&query) {
        Some(SCORE_SUBSTRING)
    } else {
        None
    }
}

/// Words split on spaces and common separators: "Visual Studio Code", "zoom.us".
fn words(name: &str) -> impl Iterator<Item = &str> {
    name.split([' ', '-', '_', '.']).filter(|word| !word.is_empty())
}

fn initials(name: &str) -> String {
    words(name).filter_map(|word| word.chars().next()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_or_blank_query_matches_nothing() {
        assert_eq!(match_score("", "Safari"), None);
        assert_eq!(match_score("   ", "Safari"), None);
    }

    #[test]
    fn exact_match_is_case_insensitive() {
        assert_eq!(match_score("SAFARI", "Safari"), Some(SCORE_EXACT));
    }

    #[test]
    fn prefix_beats_word_prefix() {
        assert_eq!(match_score("saf", "Safari"), Some(SCORE_PREFIX));
        assert_eq!(match_score("code", "Visual Studio Code"), Some(SCORE_WORD_PREFIX));
    }

    #[test]
    fn initials_match_multi_word_names() {
        assert_eq!(match_score("vsc", "Visual Studio Code"), Some(SCORE_INITIALS));
        assert_eq!(match_score("ss", "System Settings"), Some(SCORE_INITIALS));
    }

    #[test]
    fn substring_is_the_weakest_match() {
        assert_eq!(match_score("fari", "Safari"), Some(SCORE_SUBSTRING));
    }

    #[test]
    fn unrelated_query_does_not_match() {
        assert_eq!(match_score("xyz", "Safari"), None);
    }

    #[test]
    fn separators_split_words() {
        assert_eq!(match_score("us", "zoom.us"), Some(SCORE_WORD_PREFIX));
    }
}
