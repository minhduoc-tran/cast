//! The scanners of markup, style sheets, data and diff blocks (programming languages are in
//! `code_tokenizer`).

use super::code_tokenizer::{Tokens, char_len, line_end, next_visible, number_end, previous_visible, string_end};
use super::CodeTokenKind as K;
use super::{CodeLanguage, code_tokens};

fn is_name(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b':' | b'.') || byte >= 0x80
}

fn name_len(bytes: &[u8], at: usize) -> usize {
    bytes[at.min(bytes.len())..].iter().take_while(|&&byte| is_name(byte)).count()
}

/// HTML and XML: comments, tag names, attribute names and values, entities.
pub(super) fn scan_markup(code: &str, out: &mut Tokens) {
    let bytes = code.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let rest = &code[i..];
        if rest.starts_with("<!--") {
            let end = rest.find("-->").map_or(code.len(), |at| i + at + 3);
            out.push(i..end, K::Comment);
            i = end;
        } else if bytes[i] == b'<' && bytes.get(i + 1).is_some_and(|b| b.is_ascii_alphabetic() || b"/!?".contains(b)) {
            let closing = bytes[i + 1] == b'/';
            let name = i + 1 + usize::from(b"/!?".contains(&bytes[i + 1]));
            let mut j = name + name_len(bytes, name);
            out.push(name..j, K::Tag);
            let embedded = match code[name..j].to_ascii_lowercase().as_str() {
                _ if closing => None,
                "script" => Some(CodeLanguage::TypeScript),
                "style" => Some(CodeLanguage::Css),
                _ => None,
            };
            // Attributes up to the tag's end.
            while j < bytes.len() && bytes[j] != b'>' && bytes[j] != b'<' {
                match bytes[j] {
                    b'"' | b'\'' => {
                        let end = string_end(bytes, j, bytes[j], true);
                        out.push(j..end, K::String);
                        j = end;
                    }
                    byte if is_name(byte) => {
                        let end = j + name_len(bytes, j);
                        out.push(j..end, K::Property);
                        j = end;
                    }
                    byte => j += char_len(byte),
                }
            }
            i = j.max(i + 1);
            // A <script> or <style> body (Vue, Svelte, HTML) is code of its own.
            if let Some(language) = embedded.filter(|_| bytes.get(j) == Some(&b'>')) {
                let body = j + 1;
                let close_tag = if language == CodeLanguage::Css { "</style" } else { "</script" };
                let end = code[body..].to_ascii_lowercase().find(close_tag).map_or(code.len(), |at| body + at);
                for token in code_tokens(language, &code[body..end]) {
                    out.push(body + token.range.start..body + token.range.end, token.kind);
                }
                i = end;
            }
        } else if bytes[i] == b'&' {
            let end = rest.bytes().take(12).position(|byte| byte == b';').map(|at| i + at + 1);
            match end.filter(|end| bytes[i + 1..end - 1].iter().all(|b| b.is_ascii_alphanumeric() || *b == b'#')) {
                Some(end) => {
                    out.push(i..end, K::Constant);
                    i = end;
                }
                None => i += 1,
            }
        } else {
            i += char_len(bytes[i]);
        }
    }
}

/// CSS, SCSS and Less: selectors outside braces, properties and values inside them.
pub(super) fn scan_css(code: &str, out: &mut Tokens) {
    let bytes = code.as_bytes();
    let (mut i, mut depth) = (0, 0usize);
    while i < bytes.len() {
        let byte = bytes[i];
        let rest = &code[i..];
        if let Some(comment) = rest.strip_prefix("/*") {
            let end = comment.find("*/").map_or(code.len(), |at| i + 2 + at + 2);
            out.push(i..end, K::Comment);
            i = end;
            continue;
        }
        // SCSS line comments, not the `//` of a URL.
        if rest.starts_with("//") && (i == 0 || bytes[i - 1].is_ascii_whitespace()) {
            let end = line_end(code, i);
            out.push(i..end, K::Comment);
            i = end;
            continue;
        }
        // Selectors and properties: `a:hover` and `div.note` are two words each.
        let word = |at: usize| {
            at + bytes[at.min(bytes.len())..]
                .iter()
                .take_while(|&&b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_' || b >= 0x80)
                .count()
        };
        let token = match byte {
            b'"' | b'\'' => Some((string_end(bytes, i, byte, false), K::String)),
            b'{' => {
                depth += 1;
                None
            }
            b'}' => {
                depth = depth.saturating_sub(1);
                None
            }
            b'@' | b'$' => Some((word(i + 1), if byte == b'@' { K::Keyword } else { K::Property })),
            b'!' if rest[1..].starts_with("important") => Some((i + 10, K::Keyword)),
            b'#' if depth > 0 => Some((word(i + 1), K::Number)),
            b'.' | b'#' if depth == 0 && bytes.get(i + 1).is_some_and(|b| b.is_ascii_alphabetic() || *b == b'-') => {
                Some((word(i + 1), K::Type))
            }
            b':' if depth == 0 && bytes.get(i + 1).is_some_and(|b| b.is_ascii_alphabetic() || *b == b':') => {
                let start = i + 1 + usize::from(bytes[i + 1] == b':');
                Some((word(start), K::Keyword))
            }
            b'0'..=b'9' => {
                let end = number_end(bytes, i);
                Some((end + usize::from(bytes.get(end) == Some(&b'%')), K::Number))
            }
            b'-' | b'.' if bytes.get(i + 1).is_some_and(u8::is_ascii_digit) => Some((number_end(bytes, i + 1), K::Number)),
            byte if byte.is_ascii_alphabetic() || byte == b'-' || byte == b'_' => {
                let end = word(i);
                let kind = if depth == 0 {
                    Some(K::Tag)
                } else if next_visible(bytes, end) == Some(b'(') {
                    Some(K::Function)
                } else if next_visible(bytes, end) == Some(b':')
                    && matches!(previous_visible(bytes, i), None | Some(b'{' | b';' | b'\n'))
                {
                    Some(K::Property)
                } else {
                    None
                };
                match kind {
                    Some(kind) => Some((end, kind)),
                    None => {
                        i = end;
                        continue;
                    }
                }
            }
            _ => None,
        };
        match token {
            Some((end, kind)) => {
                let end = end.clamp(i + 1, code.len());
                out.push(i..end, kind);
                i = end;
            }
            None => i += char_len(byte),
        }
    }
}

/// JSON: keys, strings, numbers, `true`, `false` and `null` (and comments, for JSONC).
pub(super) fn scan_json(code: &str, out: &mut Tokens) {
    let bytes = code.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let byte = bytes[i];
        let rest = &code[i..];
        let (end, kind) = if rest.starts_with("//") {
            (line_end(code, i), Some(K::Comment))
        } else if let Some(comment) = rest.strip_prefix("/*") {
            (comment.find("*/").map_or(code.len(), |at| i + 2 + at + 2), Some(K::Comment))
        } else if byte == b'"' {
            let end = string_end(bytes, i, b'"', false);
            (end, Some(if next_visible(bytes, end) == Some(b':') { K::Property } else { K::String }))
        } else if byte.is_ascii_digit() || (byte == b'-' && bytes.get(i + 1).is_some_and(u8::is_ascii_digit)) {
            (number_end(bytes, i + 1), Some(K::Number))
        } else if byte.is_ascii_alphabetic() {
            let end = i + bytes[i..].iter().take_while(|b| b.is_ascii_alphanumeric()).count();
            (end, matches!(&code[i..end], "true" | "false" | "null").then_some(K::Constant))
        } else {
            (i + char_len(byte), None)
        };
        if let Some(kind) = kind {
            out.push(i..end, kind);
        }
        i = end;
    }
}

/// A scalar after a YAML key or list dash, or a TOML / INI value: from `at` to the line's `end`, then a
/// trailing comment (opened by a byte of `comment` after a space).
fn scan_value(code: &str, at: usize, end: usize, comment: &[u8], out: &mut Tokens) {
    let bytes = code.as_bytes();
    let at = at + bytes[at..end].iter().take_while(|b| **b == b' ' || **b == b'\t').count();
    if at >= end {
        return;
    }
    let comment_from = |from: usize| (from..end).find(|&j| comment.contains(&bytes[j]) && (j == at || bytes[j - 1] == b' '));
    let value_end = if matches!(bytes[at], b'"' | b'\'') {
        let string_end = string_end(bytes, at, bytes[at], false).min(end);
        out.push(at..string_end, K::String);
        string_end
    } else {
        let comment_at = comment_from(at).unwrap_or(end);
        let value = code[at..comment_at].trim_end();
        let lower = value.to_ascii_lowercase();
        let kind = match bytes[at] {
            _ if value.is_empty() => None,
            b'&' | b'*' => Some(K::Type),
            b'|' | b'>' if value.len() <= 2 => Some(K::Keyword),
            b'[' | b'{' => None,
            _ if matches!(lower.as_str(), "true" | "false" | "null" | "yes" | "no" | "on" | "off" | "~") => {
                Some(K::Constant)
            }
            _ if value.parse::<f64>().is_ok() => Some(K::Number),
            _ => Some(K::String),
        };
        if let Some(kind) = kind {
            out.push(at..at + value.len(), kind);
        }
        comment_at
    };
    if let Some(comment_at) = comment_from(value_end) {
        out.push(comment_at..end, K::Comment);
    }
}

/// YAML: comments, keys, list dashes, and the scalars after them.
pub(super) fn scan_yaml(code: &str, out: &mut Tokens) {
    let bytes = code.as_bytes();
    let mut start = 0;
    while start < bytes.len() {
        let end = line_end(code, start);
        let mut at = start + bytes[start..end].iter().take_while(|b| **b == b' ').count();
        if bytes.get(at) == Some(&b'#') || code[at..end].starts_with("---") || code[at..end].starts_with("...") {
            out.push(at..end, K::Comment);
        } else {
            while code[at..end].starts_with("- ") {
                at += 2;
            }
            let key_end = code[at..end].find(": ").map(|colon| at + colon).or_else(|| {
                code[at..end].ends_with(':').then(|| end - 1)
            });
            let key_ok = key_end.is_some_and(|key_end| !matches!(bytes[at], b'"' | b'\'' | b'{' | b'[') || {
                bytes[key_end - 1] == bytes[at]
            });
            match key_end.filter(|_| key_ok) {
                Some(key_end) => {
                    out.push(at..key_end, K::Property);
                    scan_value(code, key_end + 1, end, b"#", out);
                }
                None => scan_value(code, at, end, b"#", out),
            }
        }
        start = end + 1;
    }
}

/// TOML, INI and .env: comments, `[section]` headers, keys and their values.
pub(super) fn scan_key_value(code: &str, out: &mut Tokens) {
    let bytes = code.as_bytes();
    let mut start = 0;
    while start < bytes.len() {
        let end = line_end(code, start);
        let mut at = start + bytes[start..end].iter().take_while(|b| b.is_ascii_whitespace()).count();
        match bytes.get(at) {
            Some(b'#' | b';') => out.push(at..end, K::Comment),
            Some(b'[') => out.push(at..at + code[at..end].find(']').map_or(end - at, |close| close + 1), K::Type),
            Some(_) if at < end => {
                if code[at..end].starts_with("export ") {
                    out.push(at..at + 6, K::Keyword);
                    at += 7;
                }
                if let Some(sign) = code[at..end].find(['=', ':']) {
                    out.push(at..at + code[at..at + sign].trim_end().len(), K::Property);
                    scan_value(code, at + sign + 1, end, b"#;", out);
                }
            }
            _ => {}
        }
        start = end + 1;
    }
}

/// Diffs: added and removed lines, file headers and hunk headers.
pub(super) fn scan_diff(code: &str, out: &mut Tokens) {
    let mut start = 0;
    while start < code.len() {
        let end = line_end(code, start);
        let line = &code[start..end];
        let kind = if line.starts_with("+++") || line.starts_with("---") || line.starts_with("diff ") {
            Some(K::Keyword)
        } else if line.starts_with("@@") {
            Some(K::Type)
        } else if line.starts_with('+') {
            Some(K::Inserted)
        } else if line.starts_with('-') {
            Some(K::Deleted)
        } else {
            None
        };
        if let Some(kind) = kind {
            out.push(start..end, kind);
        }
        start = end + 1;
    }
}
