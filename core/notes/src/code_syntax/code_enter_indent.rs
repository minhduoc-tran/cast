//! Enter inside a fenced code block keeps the line's indent, one level deeper after an opening
//! bracket (or a `:` in Python and YAML); between a bracket pair the closing one moves to its own line.

use super::code_grammar::grammar;
use super::fenced_code_blocks::block_at;
use super::CodeLanguage;
use crate::ListEdit;

/// The edit for Enter at byte `caret` in a code block's code, or `None` outside one.
pub fn continue_code_indent(text: &str, caret: usize) -> Option<ListEdit> {
    if !text.is_char_boundary(caret) {
        return None;
    }
    let block = block_at(text, caret)?;
    let unit = block.language.map_or(4, |language| grammar(language).indent);
    let line_start = text[..caret].rfind('\n').map_or(0, |newline| newline + 1);
    let before = &text[line_start..caret];
    let indent: String = before.chars().take_while(|c| *c == ' ' || *c == '\t').collect();
    let last = before.trim_end().chars().next_back();
    let colon_opens = matches!(block.language, Some(CodeLanguage::Python | CodeLanguage::Yaml));
    let opens = matches!(last, Some('{' | '[' | '(')) || (colon_opens && last == Some(':'));
    let deeper = if opens { format!("{indent}{}", " ".repeat(unit)) } else { indent.clone() };
    let closes = matches!((last, text[caret..].chars().next()), (Some('{'), Some('}')) | (Some('['), Some(']')) | (Some('('), Some(')')));
    let mut inserted = format!("\n{deeper}");
    let caret_after = caret + inserted.len();
    if closes {
        inserted.push_str(&format!("\n{indent}"));
    }
    if !opens && indent.is_empty() {
        return None; // a plain Enter does the same
    }
    Some(ListEdit { range: caret..caret, text: inserted, caret: caret_after })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn enter(marked: &str) -> Option<String> {
        let caret = marked.find('|').unwrap();
        let text = marked.replacen('|', "", 1);
        let edit = continue_code_indent(&text, caret)?;
        let mut new = text.clone();
        new.replace_range(edit.range, &edit.text);
        new.insert(edit.caret, '|');
        Some(new)
    }

    #[test]
    fn enter_keeps_and_deepens_the_indent_in_code() {
        assert_eq!(enter("```ts\n  let x|\n```").as_deref(), Some("```ts\n  let x\n  |\n```"));
        assert_eq!(enter("```ts\nif (a) {|}\n```").as_deref(), Some("```ts\nif (a) {\n  |\n}\n```"));
        assert_eq!(enter("```py\ndef f():|\n```").as_deref(), Some("```py\ndef f():\n    |\n```"));
        assert_eq!(enter("```\n\tx|\n```").as_deref(), Some("```\n\tx\n\t|\n```"));
    }

    #[test]
    fn plain_enter_outside_code_or_without_indent() {
        assert_eq!(enter("  text|"), None);
        assert_eq!(enter("```ts\nlet x|\n```"), None);
    }
}
