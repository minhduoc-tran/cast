//! A note's Markdown as JSON for the preview. A code block comes with its colours and header, a
//! diagram as its source, a task with the UTF-16 offset of its `[ ]`.

use cast_notes::{
    Align, Block, CodeLanguage, InlineSpan, ListItem, code_block_info, code_tokens, note_link_target, parse_markdown,
};
use serde_json::{Value, json};

use crate::highlight_runs::token_index;
use crate::offsets::Offsets;

pub fn blocks(text: &str) -> Value {
    let offsets = Offsets::new(text);
    list(&parse_markdown(text), &offsets)
}

fn list(blocks: &[Block], offsets: &Offsets) -> Value {
    blocks.iter().map(|block| block_json(block, offsets)).collect()
}

fn block_json(block: &Block, offsets: &Offsets) -> Value {
    if let Some(source) = block.mermaid_source() {
        return json!({ "type": "diagram", "text": source });
    }
    match block {
        Block::Heading { level, spans } => json!({ "type": "heading", "level": level, "spans": spans_json(spans) }),
        Block::Paragraph(spans) => json!({ "type": "paragraph", "spans": spans_json(spans) }),
        Block::List { ordered, items } => {
            let items: Value = items.iter().map(|item| item_json(item, offsets)).collect();
            json!({ "type": "list", "start": ordered, "items": items })
        }
        Block::CodeBlock { info, text } => code_json(info.as_deref(), text.trim_end_matches('\n')),
        Block::Quote(blocks) => json!({ "type": "quote", "blocks": list(blocks, offsets) }),
        Block::Alert { kind, blocks } => {
            json!({ "type": "alert", "kind": *kind as usize, "blocks": list(blocks, offsets) })
        }
        Block::Table { aligns, header, rows } => {
            let cells = |row: &Vec<Vec<InlineSpan>>| row.iter().map(|cell| spans_json(cell)).collect::<Value>();
            let aligns: Vec<&str> = aligns.iter().map(|align| align_name(*align)).collect();
            let rows: Value = std::iter::once(header).chain(rows).map(cells).collect();
            json!({ "type": "table", "aligns": aligns, "rows": rows })
        }
        Block::Rule => json!({ "type": "rule" }),
    }
}

fn align_name(align: Align) -> &'static str {
    match align {
        Align::Center => "center",
        Align::Right => "right",
        Align::None | Align::Left => "left",
    }
}

fn item_json(item: &ListItem, offsets: &Offsets) -> Value {
    let task = item.task.map(|task| json!({ "checked": task.checked, "at": offsets.utf16(task.offset) }));
    json!({ "task": task, "blocks": list(&item.blocks, offsets) })
}

fn spans_json(spans: &[InlineSpan]) -> Value {
    spans
        .iter()
        .filter(|span| !span.text.is_empty() || span.style.image)
        .map(|span| {
            let style = &span.style;
            let flags = [style.bold, style.italic, style.strike, style.code, style.image];
            let style = flags.iter().enumerate().map(|(bit, on)| u8::from(*on) << bit).sum::<u8>();
            json!({
                "text": span.text,
                "style": style,
                "link": span.link,
                "note": span.link.as_deref().and_then(note_link_target),
            })
        })
        .collect()
}

fn code_json(info: Option<&str>, text: &str) -> Value {
    let read = info.map(code_block_info).unwrap_or_default();
    let language = match (read.framework, read.language) {
        (Some(framework), Some(language)) => Some(format!("{} · {}", framework.label(), language.label())),
        (Some(framework), None) => Some(framework.label().to_owned()),
        (None, Some(language)) => Some(language.label().to_owned()),
        (None, None) => read.unknown_language.clone(),
    };
    let offsets = Offsets::new(text);
    let tokens: Vec<_> = info
        .and_then(CodeLanguage::from_info)
        .map(|language| code_tokens(language, text))
        .unwrap_or_default()
        .iter()
        .map(|token| {
            let [at, len] = offsets.span(&token.range);
            [at, len, usize::from(token_index(token.kind))]
        })
        .collect();
    json!({
        "type": "code",
        "text": text,
        "tokens": tokens,
        "language": language,
        "title": read.title,
        "firstLine": read.start_line,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tasks_and_tokens_count_utf16_units() {
        let blocks = blocks("👋\n\n- [x] a\n\n```rust title=\"a.rs\" line=3\n\"đ👋\" 1\n```\n");
        assert_eq!(blocks[1]["items"][0]["task"], json!({ "checked": true, "at": 6 }));
        let code = &blocks[2];
        assert_eq!(code["tokens"], json!([[0, 5, 3], [6, 1, 4]]));
        assert_eq!((&code["title"], &code["firstLine"], &code["language"]), (&json!("a.rs"), &json!(3), &json!("Rust")));
    }

    #[test]
    fn links_tables_and_diagrams() {
        let blocks = blocks("[n](cast://note/7) **b**\n\n| a |\n| -: |\n| 1 |\n\n```mermaid\nflowchart LR\n```\n");
        assert_eq!(blocks[0]["spans"][0]["note"], 7);
        assert_eq!(blocks[0]["spans"][2]["style"], 1);
        assert_eq!((&blocks[1]["aligns"], blocks[1]["rows"].as_array().unwrap().len()), (&json!(["right"]), 2));
        assert_eq!(blocks[2], json!({ "type": "diagram", "text": "flowchart LR" }));
    }
}
