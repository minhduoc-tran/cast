//! Text the model reads: timestamps, search matching and snippets.

use chrono::{DateTime, Local};

/// "2026-12-09T20:54:00+07:00" (local time) for a unix timestamp in seconds.
pub fn iso_local(secs: i64) -> String {
    DateTime::from_timestamp(secs, 0)
        .map_or_else(|| secs.to_string(), |time| time.with_timezone(&Local).format("%Y-%m-%dT%H:%M:%S%:z").to_string())
}

/// Lower-cased, char by char so positions line up with the original text.
fn fold(text: &str) -> Vec<char> {
    text.chars().map(|c| c.to_lowercase().next().unwrap_or(c)).collect()
}

fn find(haystack: &[char], needle: &[char]) -> Option<usize> {
    if needle.is_empty() {
        return Some(0);
    }
    haystack.windows(needle.len()).position(|window| window == needle)
}

/// Whether every whitespace-separated word of `query` is in `title` or `body` (case-insensitive).
pub fn matches_query(title: &str, body: &str, query: &str) -> bool {
    let text = fold(&format!("{title}\n{body}"));
    query.split_whitespace().all(|word| find(&text, &fold(word)).is_some())
}

const SNIPPET_CHARS: usize = 160;
const SNIPPET_LEAD: usize = 40;

/// About 160 characters of `body` on one line: around the first match of a query word, else the start.
pub fn snippet(body: &str, query: &str) -> String {
    let chars: Vec<char> = body.chars().collect();
    let folded = fold(body);
    let first_hit = query.split_whitespace().filter_map(|word| find(&folded, &fold(word))).min();
    let begin = first_hit.map_or(0, |hit| hit.saturating_sub(SNIPPET_LEAD));
    let end = (begin + SNIPPET_CHARS).min(chars.len());
    let window: String = chars[begin..end].iter().collect();
    let flat = window.split_whitespace().collect::<Vec<_>>().join(" ");
    match (begin > 0, end < chars.len()) {
        (true, true) => format!("…{flat}…"),
        (true, false) => format!("…{flat}"),
        (false, true) => format!("{flat}…"),
        (false, false) => flat,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_word_must_match_title_or_body_ignoring_case() {
        assert!(matches_query("Mua sữa", "Cần ĐI chợ", "đi SỮA"));
        assert!(!matches_query("Mua sữa", "Cần đi chợ", "sữa bánh"));
        assert!(matches_query("x", "y", "  "));
    }

    #[test]
    fn short_bodies_are_whole_and_flat() {
        assert_eq!(snippet("# Hi\n\nthere  you", ""), "# Hi there you");
        assert_eq!(snippet("", "q"), "");
    }

    #[test]
    fn long_bodies_are_cut_around_the_match() {
        let body = format!("{} needle {}", "a".repeat(300), "b".repeat(300));
        let text = snippet(&body, "NEEDLE");
        assert!(text.starts_with('…') && text.ends_with('…') && text.contains("needle"), "{text}");
        assert!(text.chars().count() <= SNIPPET_CHARS + 2);
        let start = snippet(&body, "");
        assert!(!start.starts_with('…') && start.ends_with('…'));
    }

    #[test]
    fn timestamps_are_iso_with_offset() {
        let text = iso_local(0);
        assert!(text.contains('T') && (text.ends_with(":00") || text.contains('+') || text.contains('-')), "{text}");
    }
}
