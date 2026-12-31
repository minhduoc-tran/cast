//! `>` that ends an opening tag brings the closing one: `<div>` → `<div></div>`.

use crate::code_syntax::{CodeLanguage, code_has_tags};

/// Elements HTML never closes.
const VOID: [&str; 14] = [
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source", "track", "wbr",
];

/// The closing tag to add when `>` is typed after `code`, if that ends an opening tag.
pub(super) fn close_tag(code: &str, language: CodeLanguage) -> Option<String> {
    let (tags, jsx) = code_has_tags(language);
    if !tags && !jsx {
        return None;
    }
    // Attributes may hold `<` or `>` in braces or quotes; the tag is the last `<` outside them.
    let (mut depth, mut quote, mut open) = (0i32, None, None);
    let tail = &code[code.rfind("\n\n").map_or(0, |blank| blank + 2)..];
    for (at, c) in tail.char_indices() {
        match (quote, c) {
            (Some(q), c) if c == q => quote = None,
            (Some(_), '\n') if open.is_none() => quote = None,
            (Some(_), _) => {}
            // An apostrophe in the text between tags is not a quote.
            (None, '"' | '\'') if open.is_some() => quote = Some(c),
            (None, '{') if open.is_some() => depth += 1,
            (None, '}') if open.is_some() => depth -= 1,
            (None, '<') if depth <= 0 => (open, depth) = (Some(at), 0),
            (None, '>') if depth <= 0 => open = None,
            _ => {}
        }
    }
    let open = open.filter(|_| quote.is_none() && depth == 0)?;
    let tag = &tail[open + 1..];
    let name: String = tag.chars().take_while(|c| c.is_alphanumeric() || matches!(c, '-' | '.' | ':' | '_')).collect();
    if !name.starts_with(|c: char| c.is_ascii_alphabetic()) || tag.ends_with(['/', '=', '-']) {
        return None;
    }
    if jsx {
        // `Array<string>` and `<T>` are types, not tags.
        let glued = tail[..open].ends_with(|c: char| c.is_alphanumeric() || c == '_' || c == '$');
        if glued || (name.len() == 1 && name.starts_with(|c: char| c.is_ascii_uppercase())) {
            return None;
        }
    }
    (!VOID.contains(&name.to_ascii_lowercase().as_str())).then(|| format!("</{name}>"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opening_tags_are_closed() {
        let html = |code| close_tag(code, CodeLanguage::Html);
        assert_eq!(html("<div").as_deref(), Some("</div>"));
        assert_eq!(html("<p>it's</p>\n<my-card class=\"a > b\"").as_deref(), Some("</my-card>"));
        assert_eq!(html("<br"), None);
        assert_eq!(html("<img /"), None);
        assert_eq!(html("</div"), None);
        assert_eq!(html("<div>a "), None);
    }

    #[test]
    fn jsx_tags_but_not_types_or_arrows() {
        let ts = |code| close_tag(code, CodeLanguage::TypeScript);
        assert_eq!(ts("return <Button onClick={() => go()}").as_deref(), Some("</Button>"));
        assert_eq!(ts("<Button onClick={() ="), None);
        assert_eq!(ts("useState<string"), None);
        assert_eq!(ts("const f = <T"), None);
        assert_eq!(ts("if (a "), None);
        assert_eq!(close_tag("a <b", CodeLanguage::Rust), None);
    }
}
