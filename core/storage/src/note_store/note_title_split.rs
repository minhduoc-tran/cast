//! Moving a v1/v2 note's first line out of its body into the title.

use std::borrow::Cow;

/// Splits an old-style body into `(title, rest)`: the title is the first line with real text
/// (not a code fence or what it holds, a rule or a table divider), without its `#` heading
/// marks and any quote, list or task marker. `rest` is the body without that line and the blank
/// lines right after it, otherwise untouched, so no code fence is ever cut in half. A body with
/// no such line has no title and stays as it is.
pub(super) fn split_title(body: &str) -> (String, Cow<'_, str>) {
    let mut offset = 0;
    let mut fence: Option<(char, usize)> = None;
    for line in body.split_inclusive('\n') {
        let start = offset;
        offset += line.len();
        let text = line.trim();
        if let Some((mark, len)) = fence {
            if closes_fence(text, mark, len) {
                fence = None;
            }
            continue;
        }
        if let Some(opening) = fence_opening(text) {
            fence = Some(opening);
            continue;
        }
        if text.is_empty() || is_rule(text) || is_table_divider(text) {
            continue;
        }
        let title = strip_markers(text);
        let before = &body[..start];
        let mut after = &body[offset..];
        while let Some(blank) = after.split_inclusive('\n').next().filter(|line| line.trim().is_empty()) {
            after = &after[blank.len()..];
        }
        let rest = if before.trim().is_empty() { Cow::Borrowed(after) } else { Cow::Owned(format!("{before}{after}")) };
        return (title.to_string(), rest);
    }
    (String::new(), Cow::Borrowed(body))
}

/// The fence character and length of an opening ```` ``` ```` / `~~~` line.
fn fence_opening(text: &str) -> Option<(char, usize)> {
    let mark = text.chars().next().filter(|c| matches!(c, '`' | '~'))?;
    let len = text.chars().take_while(|&c| c == mark).count();
    (len >= 3).then_some((mark, len))
}

fn closes_fence(text: &str, mark: char, len: usize) -> bool {
    text.chars().all(|c| c == mark) && text.chars().count() >= len
}

/// `---`, `***` or `___` (three or more, spaces allowed between).
fn is_rule(text: &str) -> bool {
    let mut marks = text.chars().filter(|c| !c.is_whitespace());
    let Some(first) = marks.next().filter(|c| matches!(c, '-' | '*' | '_')) else { return false };
    let mut count = 1;
    for mark in marks {
        if mark != first {
            return false;
        }
        count += 1;
    }
    count >= 3
}

/// `| --- | :-: |`: only bars, dashes, colons and spaces, with a bar and a dash.
fn is_table_divider(text: &str) -> bool {
    text.contains('|') && text.contains('-') && text.chars().all(|c| matches!(c, '|' | '-' | ':' | ' ' | '\t'))
}

/// Quote, list and task markers, then `^#{1,6}\s+`, off the front, each only if something follows.
fn strip_markers(line: &str) -> &str {
    let mut line = line;
    loop {
        let next = strip_quote(line).or_else(|| strip_list_marker(line)).or_else(|| strip_task_box(line));
        match next {
            Some(next) => line = next,
            None => return strip_heading_marks(line),
        }
    }
}

/// What follows `marker` and spaces, if there is something.
fn after_marker<'a>(line: &'a str, marker: &str) -> Option<&'a str> {
    let rest = line.strip_prefix(marker)?;
    let trimmed = rest.trim_start();
    (trimmed.len() < rest.len() && !trimmed.is_empty()).then_some(trimmed)
}

fn strip_quote(line: &str) -> Option<&str> {
    line.strip_prefix('>').map(str::trim_start).filter(|rest| !rest.is_empty())
}

fn strip_list_marker(line: &str) -> Option<&str> {
    let digits = line.bytes().take_while(u8::is_ascii_digit).count();
    let len = if digits > 0 && matches!(line.as_bytes().get(digits), Some(b'.' | b')')) { digits + 1 } else { 1 };
    if digits == 0 && !line.starts_with(['-', '*', '+']) {
        return None;
    }
    after_marker(line, &line[..len])
}

fn strip_task_box(line: &str) -> Option<&str> {
    ["[ ]", "[x]", "[X]"].iter().find_map(|marker| after_marker(line, marker))
}

/// `^#{1,6}\s+` off the front, as long as something follows it.
fn strip_heading_marks(line: &str) -> &str {
    let marks = line.len() - line.trim_start_matches('#').len();
    let after = &line[marks..];
    if (1..=6).contains(&marks) && after.starts_with(char::is_whitespace) { after.trim_start() } else { line }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `(title, rest)` as plain strings.
    fn split(body: &str) -> (String, String) {
        let (title, rest) = split_title(body);
        (title, rest.into_owned())
    }

    fn pair(title: &str, rest: &str) -> (String, String) {
        (title.to_string(), rest.to_string())
    }

    #[test]
    fn the_first_line_becomes_the_title() {
        assert_eq!(split("Đi chợ\ntrứng, sữa"), pair("Đi chợ", "trứng, sữa"));
        assert_eq!(split("# Đi chợ\n\ntrứng"), pair("Đi chợ", "trứng"));
        assert_eq!(split("  \n\n  ### 🛒 Mua  \nx\n\ny"), pair("🛒 Mua", "x\n\ny"));
    }

    #[test]
    fn crlf_and_whitespace_only_lines_are_skipped_after_the_title() {
        assert_eq!(split("Title\r\n\r\n  \t\r\nbody\r\nmore\r\n"), pair("Title", "body\r\nmore\r\n"));
    }

    #[test]
    fn only_a_title_leaves_an_empty_body() {
        assert_eq!(split("Chỉ tiêu đề"), pair("Chỉ tiêu đề", ""));
        assert_eq!(split("Title\n\n \n"), pair("Title", ""));
    }

    #[test]
    fn a_body_without_text_has_no_title_and_is_kept() {
        assert_eq!(split(""), pair("", ""));
        assert_eq!(split(" \n\t\r\n"), pair("", " \n\t\r\n"));
    }

    #[test]
    fn only_real_heading_marks_are_stripped() {
        assert_eq!(split("#hashtag\nx").0, "#hashtag");
        assert_eq!(split("####### seven\nx").0, "####### seven");
        assert_eq!(split("###### six\nx").0, "six");
        assert_eq!(split("#\nreal").0, "#");
    }

    #[test]
    fn a_code_fence_and_what_it_holds_are_never_the_title() {
        let body = "```rust\nlet x = 1;\n```\nSau code\nthêm";
        assert_eq!(split(body), pair("Sau code", "```rust\nlet x = 1;\n```\nthêm"));
        assert_eq!(split("~~~\n# not a title\n~~~\n\nTiêu đề"), pair("Tiêu đề", "~~~\n# not a title\n~~~\n\n"));
        // An unclosed fence swallows the rest: no title, body untouched, fence still as it was.
        assert_eq!(split("```\nabc\ndef"), pair("", "```\nabc\ndef"));
        // A longer fence is not closed by a shorter one.
        assert_eq!(split("````\n```\nx\n````\nTitle"), pair("Title", "````\n```\nx\n````\n"));
    }

    #[test]
    fn rules_and_table_dividers_are_skipped() {
        assert_eq!(split("---\nTitle\nx"), pair("Title", "---\nx"));
        assert_eq!(split("* * *\n___\nGhi chú"), pair("Ghi chú", "* * *\n___\n"));
        assert_eq!(split("|a|b|\n|---|:-:|\n"), pair("|a|b|", "|---|:-:|\n"));
        assert_eq!(split("---|---\nTên"), pair("Tên", "---|---\n"));
        // Not a rule: bold text.
        assert_eq!(split("**đậm** chữ\n").0, "**đậm** chữ");
    }

    #[test]
    fn list_task_and_quote_markers_come_off_the_title() {
        assert_eq!(split("- Mua sữa\nx").0, "Mua sữa");
        assert_eq!(split("* Mua sữa").0, "Mua sữa");
        assert_eq!(split("12. Mua sữa").0, "Mua sữa");
        assert_eq!(split("3) Mua sữa").0, "Mua sữa");
        assert_eq!(split("- [ ] Gọi điện").0, "Gọi điện");
        assert_eq!(split("- [x] Xong việc").0, "Xong việc");
        assert_eq!(split("> Trích dẫn\nx").0, "Trích dẫn");
        assert_eq!(split("> - [ ] Lồng nhau").0, "Lồng nhau");
        assert_eq!(split("- # Đề mục").0, "Đề mục");
        // Nothing after the marker, or no space: kept as is.
        assert_eq!(split("-").0, "-");
        assert_eq!(split("-1 độ").0, "-1 độ");
        assert_eq!(split("1.5 kg").0, "1.5 kg");
        assert_eq!(split("- [ ]").0, "[ ]");
    }
}
