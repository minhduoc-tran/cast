//! Finding words in the open note's text: any case; and any Vietnamese marks when the words are typed
//! without them ("tieng" finds "tiếng", "tiếng" finds only itself).

use std::ops::Range;

use cast_matching::fold;

fn lower(c: char, plain: bool) -> String {
    let lower: String = c.to_lowercase().collect();
    // `fold` also turns - and _ into spaces: only its marks are wanted.
    if plain && !c.is_ascii() { fold(&lower) } else { lower }
}

/// The byte ranges of `text` that read `query`, in order and apart.
pub(super) fn find_matches(text: &str, query: &str) -> Vec<Range<usize>> {
    let plain = query.is_ascii();
    let wanted: String = query.chars().map(|c| lower(c, false)).collect();
    if wanted.is_empty() {
        return Vec::new();
    }
    // The text folded, and where each folded byte comes from.
    let mut folded = String::with_capacity(text.len());
    let mut origins = Vec::with_capacity(text.len());
    for (at, c) in text.char_indices() {
        let piece = lower(c, plain);
        origins.extend(std::iter::repeat_n((at, at + c.len_utf8()), piece.len()));
        folded.push_str(&piece);
    }
    folded
        .match_indices(&wanted)
        .map(|(at, found)| origins[at].0..origins[at + found.len() - 1].1)
        .collect()
}

/// The match after (or before) `selection`, round the note's end.
pub(super) fn next_match(matches: &[Range<usize>], selection: &Range<usize>, back: bool) -> Option<usize> {
    let found = if back {
        matches.iter().rposition(|found| found.end <= selection.start)
    } else {
        let from = if matches.contains(selection) { selection.end } else { selection.start };
        matches.iter().position(|found| found.start >= from)
    };
    found.or(if back { matches.len().checked_sub(1) } else { (!matches.is_empty()).then_some(0) })
}

/// `text` from the first match to the last with each one replaced, and the range it stands for.
pub(super) fn replace_all(text: &str, matches: &[Range<usize>], with: &str) -> Option<(Range<usize>, String)> {
    let range = matches.first()?.start..matches.last()?.end;
    let mut new = String::new();
    let mut done = range.start;
    for found in matches {
        new.push_str(&text[done..found.start]);
        new.push_str(with);
        done = found.end;
    }
    Some((range, new))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found<'a>(text: &'a str, query: &str) -> Vec<&'a str> {
        find_matches(text, query).into_iter().map(|range| &text[range]).collect()
    }

    #[test]
    fn any_case_and_marks_only_when_typed() {
        assert_eq!(found("Tiếng Việt, tieng TIẾNG", "tieng"), ["Tiếng", "tieng", "TIẾNG"]);
        assert_eq!(found("Tiếng Việt, tieng TIẾNG", "tiếng"), ["Tiếng", "TIẾNG"]);
        assert_eq!(found("Đi đâu", "di"), ["Đi"]);
        assert_eq!(found("a-b a b a_b", "a-b"), ["a-b"]);
        assert!(found("abc", "").is_empty());
    }

    #[test]
    fn stepping_wraps_round() {
        let matches = [2..4, 6..8];
        assert_eq!(next_match(&matches, &(0..0), false), Some(0));
        assert_eq!(next_match(&matches, &(2..4), false), Some(1));
        assert_eq!(next_match(&matches, &(6..8), false), Some(0));
        assert_eq!(next_match(&matches, &(2..4), true), Some(1));
        assert_eq!(next_match(&matches, &(6..8), true), Some(0));
        assert_eq!(next_match(&[], &(0..0), false), None);
    }

    #[test]
    fn all_are_replaced_in_one_edit() {
        let text = "x một y một z";
        let (range, new) = replace_all(text, &find_matches(text, "một"), "hai").unwrap();
        assert_eq!((&text[range], new.as_str()), ("một y một", "hai y hai"));
        assert_eq!(replace_all(text, &[], "a"), None);
    }
}
