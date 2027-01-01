//! The menu under the caret: "/" entries, languages after a fence, words in a code block, notes
//! after `[[`. `menu` lists it, `menuPick` writes an entry of it. Both work it out from the text and
//! caret again, so there is nothing to keep in step.

use std::ops::Range;

use cast_notes::{
    Completion, CompletionKind, DiagramStarter, ExpansionContext, FenceAttribute, FenceChoice, QuickInsert, TextEdit, Token,
    code_completions, diagram_insertion, expand, fence_attribute_choices, fence_choices, fence_insertion, find_code_word, find_diagram_token,
    find_fence_attribute_token, find_fence_token, find_note_link_token, find_token, matching, note_link,
};
use serde_json::{Value, json};

use crate::offsets::Offsets;
use crate::text_calls::edit_json;
use crate::{Answer, number, string};

enum Entry {
    Insert(QuickInsert),
    Fence(FenceChoice),
    Diagram(DiagramStarter),
    Attribute(FenceAttribute),
    Completion(Completion),
}

struct Menu {
    source: &'static str,
    token: Token,
    entries: Vec<Entry>,
}

/// A fence line is a `/`-free word too, so the narrowest reading comes first.
fn menu_at(text: &str, caret: usize) -> Option<Menu> {
    if let Some(word) = find_code_word(text, caret) {
        let entries = code_completions(text, &word).into_iter().map(Entry::Completion).collect();
        return Some(Menu { source: "word", token: word.token, entries });
    }
    if let Some(token) = find_diagram_token(text, caret) {
        let entries = DiagramStarter::matching(&token.query).into_iter().map(Entry::Diagram).collect();
        return Some(Menu { source: "diagram", token, entries });
    }
    if let Some(token) = find_fence_token(text, caret) {
        let entries = fence_choices(&token.query).into_iter().map(Entry::Fence).collect();
        return Some(Menu { source: "fence", token, entries });
    }
    if let Some(token) = find_fence_attribute_token(text, caret) {
        let entries = fence_attribute_choices(text, &token).into_iter().map(Entry::Attribute).collect();
        return Some(Menu { source: "attribute", token, entries });
    }
    if let Some(token) = find_token(text, caret) {
        let entries = matching(&token.query).into_iter().map(Entry::Insert).collect();
        return Some(Menu { source: "slash", token, entries });
    }
    let token = find_note_link_token(text, caret)?;
    Some(Menu { source: "note", token, entries: Vec::new() })
}

/// What a row shows. `plain`, `alert`, `attribute` and `kind` index the app's own lists of names and
/// icons; `section` heads the rows that share it.
fn row(entry: &Entry) -> Value {
    match entry {
        Entry::Insert(entry) => {
            let (name, alert) = match *entry {
                QuickInsert::CodeIn(language) => (Some(language.label()), None),
                QuickInsert::CodeFor(framework) => (Some(framework.label()), None),
                QuickInsert::Alert(kind) => (None, Some(kind as usize)),
                _ => (None, None),
            };
            let hint = format!("/{}", entry.keywords()[0]);
            json!({ "name": name, "alert": alert, "plain": entry.plain_index(), "hint": hint, "section": entry.section() as usize })
        }
        Entry::Fence(FenceChoice::Plain) => json!({ "hint": "```", "section": 4 }),
        Entry::Fence(FenceChoice::Language(language)) => {
            json!({ "name": language.label(), "hint": language.tag(), "section": 4 })
        }
        Entry::Fence(FenceChoice::Framework(framework)) => {
            json!({ "name": framework.label(), "hint": framework.info(), "section": 5 })
        }
        Entry::Diagram(starter) | Entry::Fence(FenceChoice::Diagram(starter)) => {
            json!({ "diagram": *starter as usize, "hint": starter.keyword(), "section": 6 })
        }
        Entry::Attribute(attribute) => json!({ "name": attribute.template().0, "attribute": *attribute as usize }),
        Entry::Completion(completion) => {
            let (kind, hint) = match completion.kind {
                CompletionKind::Keyword => (0, None),
                CompletionKind::Type => (1, None),
                CompletionKind::Constant => (2, None),
                CompletionKind::Builtin => (3, None),
                CompletionKind::Name => (4, None),
                CompletionKind::Framework(framework) => (5, Some(framework.label())),
            };
            json!({ "name": completion.word, "kind": kind, "hint": hint })
        }
    }
}

/// `{"text", "caret"}` → `{"source", "at", "query", "rows"}` or `null`. The app lists the notes for
/// the source `note` itself.
pub fn menu(request: &Value) -> Answer {
    let text = string(request, "text")?;
    let offsets = Offsets::new(text);
    let menu = menu_at(text, offsets.byte(number(request, "caret")? as usize));
    let Some(menu) = menu.filter(|menu| menu.source == "note" || !menu.entries.is_empty()) else {
        return Ok(Value::Null);
    };
    let rows: Vec<_> = menu.entries.iter().map(row).collect();
    let at = offsets.utf16(menu.token.range.start);
    Ok(json!({ "source": menu.source, "at": at, "query": menu.token.query, "rows": rows }))
}

/// `{"text", "caret", "index", "today"}`, or `"note": {"id", "title"}` for `index` → an edit as in
/// `text_calls`, or `null` when there is no such entry any more.
pub fn pick(request: &Value) -> Answer {
    let text = string(request, "text")?;
    let offsets = Offsets::new(text);
    let Some(menu) = menu_at(text, offsets.byte(number(request, "caret")? as usize)) else {
        return Ok(Value::Null);
    };
    let (range, written, caret) = if menu.source == "note" {
        let link = note_link(number(&request["note"], "id")?, string(&request["note"], "title")?);
        let len = link.len();
        (menu.token.range.clone(), link, menu.token.range.start + len)
    } else {
        let index = number(request, "index")? as usize;
        let Some(entry) = menu.entries.get(index) else { return Ok(Value::Null) };
        insertion(text, &menu.token, entry, string(request, "today")?)
    };
    Ok(edit_json(text, &offsets, &TextEdit { range, text: written, selection: caret..caret }))
}

/// The text to replace, what to write there, and the caret after it.
fn insertion(text: &str, token: &Token, entry: &Entry, today: &str) -> (Range<usize>, String, usize) {
    let (written, caret) = match entry {
        Entry::Insert(entry) => {
            let expansion = expand(*entry, &ExpansionContext::after(&text[..token.range.start], today));
            (expansion.text, expansion.caret)
        }
        Entry::Diagram(starter) => return diagram_insertion(text, token, *starter),
        Entry::Fence(choice) => return fence_insertion(text, token, *choice),
        Entry::Attribute(attribute) => {
            let (template, caret) = attribute.template();
            (template.to_owned(), caret)
        }
        Entry::Completion(completion) => (completion.word.clone(), completion.word.len()),
    };
    (token.range.clone(), written, token.range.start + caret)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn end(text: &str) -> usize {
        text.encode_utf16().count()
    }

    fn list(text: &str) -> Value {
        menu(&json!({ "text": text, "caret": end(text) })).unwrap()
    }

    fn picked(text: &str, index: usize) -> Value {
        pick(&json!({ "text": text, "caret": end(text), "index": index, "today": "2026-12-31" })).unwrap()
    }

    #[test]
    fn slash_lists_and_writes_an_entry() {
        let menu = list("👋 /h2");
        assert_eq!((&menu["source"], &menu["at"], &menu["rows"][0]["plain"]), (&json!("slash"), &json!(3), &json!(1)));
        let edit = picked("👋\n/h2", 0);
        assert_eq!((&edit["at"], &edit["len"], &edit["text"], &edit["sel"]), (&json!(3), &json!(3), &json!("## "), &json!([6, 0])));
        assert_eq!(picked("/date", 0)["text"], "2026-12-31");
    }

    #[test]
    fn a_mermaid_fence_offers_diagrams_that_draw() {
        let menu = list("```mermaid");
        assert_eq!((&menu["source"], menu["rows"].as_array().unwrap().len(), &menu["rows"][0]["diagram"]), (&json!("fence"), 8, &json!(0)));
        assert!(picked("```mermaid", 5)["text"].as_str().unwrap().starts_with("```mermaid\npie"));
        assert_eq!(list("```mermaid\n")["source"], "diagram");
        assert!(picked("```mermaid\nseq", 0)["text"].as_str().unwrap().starts_with("sequenceDiagram\n"));
        for starter in DiagramStarter::ALL {
            let source = starter.lines().join("\n");
            let drawn = crate::diagram_render::diagram(&json!({ "source": source, "dark": false, "line": 0 }));
            assert!(drawn.is_ok(), "{starter:?}: {drawn:?}");
        }
    }

    #[test]
    fn each_place_has_its_own_menu() {
        assert_eq!(list("```ru")["source"], "fence");
        assert_eq!(list("```rust\nlet a = 1;\nle")["source"], "word");
        assert_eq!(list("see [[plan")["query"], "plan");
        assert_eq!(list("plain"), Value::Null);
        assert_eq!(list("/zzzz"), Value::Null);
        let text = "see [[plan";
        let edit = pick(&json!({ "text": text, "caret": 10, "note": { "id": 3, "title": "Plan [A]" } })).unwrap();
        assert_eq!(edit["text"], "[Plan \\[A\\]](cast://note/3)");
    }
}
