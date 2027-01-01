//! What a key does to a note's text. Each op takes the whole `text` and the selection `sel`
//! (`[location, length]`) and answers an edit, or `null` when the key is the text view's own:
//! `{"at": location, "len": length, "text": replacement, "sel": [location, length]}`.

use std::ops::Range;

use cast_notes::{
    TextEdit, backspace_edit, continue_code_indent, continue_list, duplicate_lines, edit_table, indent_lines,
    move_lines, open_code_line_below, paste_link, toggle_comment, toggle_format, toggle_line_format, toggle_task,
    toggle_tasks, typed_edit, wrap_link,
};
use serde_json::{Value, json};

use crate::diagram_node_shifts::{mermaid_block_start, node_shifts, with_node_shifts};
use crate::find_matches::{find_matches, replace_all};
use crate::format_names::{format_named, format_state, line_named, table_named};
use crate::offsets::Offsets;
use crate::{Answer, string};

/// `None`: not one of these ops.
pub fn call(op: &str, request: &Value) -> Option<Answer> {
    let edit: fn(&str, Range<usize>, &Value) -> Option<TextEdit> = match op {
        "typed" => |text, sel, request| {
            let mut letters = request["letter"].as_str()?.chars();
            let letter = letters.next().filter(|_| letters.next().is_none())?;
            typed_edit(text, sel, letter)
        },
        "backspace" => |text, sel, _| sel.is_empty().then(|| backspace_edit(text, sel.start)).flatten(),
        "enter" => |text, sel, _| {
            let edit = sel.is_empty().then(|| {
                continue_list(text, sel.start).or_else(|| continue_code_indent(text, sel.start))
            })??;
            Some(TextEdit { range: edit.range, text: edit.text, selection: edit.caret..edit.caret })
        },
        "tab" => |text, sel, request| indent_lines(text, sel, request["out"] == true),
        "format" => |text, sel, request| toggle_format(text, sel, format_named(request["format"].as_str()?)?),
        "line" => |text, sel, request| toggle_line_format(text, sel, line_named(request["format"].as_str()?)?),
        "table" => |text, sel, request| edit_table(text, sel, table_named(request["do"].as_str()?)?),
        "formatState" => return Some(string(request, "text").map(|text| {
            let offsets = Offsets::new(text);
            format_state(text, &offsets, offsets.byte_range(&request["sel"]))
        })),
        "link" => |text, sel, _| wrap_link(text, sel),
        "pasteLink" => |text, sel, request| paste_link(text, sel, request["clip"].as_str()?),
        "moveLines" => |text, sel, request| move_lines(text, sel, request["down"] == true),
        "duplicate" => |text, sel, _| duplicate_lines(text, sel),
        "comment" => |text, sel, _| toggle_comment(text, sel),
        "task" => |text, sel, _| open_code_line_below(text, sel.end).or_else(|| toggle_tasks(text, sel)),
        "toggleTask" => |text, sel, _| replacing(toggle_task(text, sel.start)?),
        "moveNode" => |text, _, request| move_node(text, request),
        "find" => return Some(string(request, "text").and_then(|text| {
            Ok(Offsets::new(text).spans(&find_matches(text, string(request, "query")?)))
        })),
        "replaceAll" => |text, _, request| {
            let matches = find_matches(text, request["query"].as_str()?);
            replacing(replace_all(text, &matches, request["with"].as_str()?)?)
        },
        _ => return None,
    };
    Some(string(request, "text").map(|text| {
        let offsets = Offsets::new(text);
        let sel = offsets.byte_range(&request["sel"]);
        edit(text, sel, request).map_or(Value::Null, |edit| edit_json(text, &offsets, &edit))
    }))
}

/// An edit that leaves the caret after what it wrote.
fn replacing((range, with): (Range<usize>, impl Into<String>)) -> Option<TextEdit> {
    let text = with.into();
    let caret = range.start + text.len();
    Some(TextEdit { range, text, selection: caret..caret })
}

/// Drags a diagram's node: its shift is kept in the block's `%% cast-layout` line.
fn move_node(text: &str, request: &Value) -> Option<TextEdit> {
    let source = request["source"].as_str()?;
    let start = mermaid_block_start(text, source)?;
    let mut shifts = node_shifts(source);
    let shift = shifts.entry(request["node"].as_str()?.to_owned()).or_insert((0., 0.));
    shift.0 += request["dx"].as_f64()? as f32;
    shift.1 += request["dy"].as_f64()? as f32;
    replacing((start..start + source.len(), with_node_shifts(source, &shifts)))
}

/// `edit`, whose selection counts in the text after it.
pub fn edit_json(text: &str, offsets: &Offsets, edit: &TextEdit) -> Value {
    let [at, len] = offsets.span(&edit.range);
    let mut after = text[..edit.range.start].to_owned();
    after.push_str(&edit.text);
    after.push_str(&text[edit.range.end..]);
    let selection = Offsets::new(&after).span(&edit.selection);
    json!({ "at": at, "len": len, "text": edit.text, "sel": selection })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(op: &str, mut request: Value) -> Value {
        if request["sel"].is_null() {
            request["sel"] = json!([request["text"].as_str().unwrap().encode_utf16().count(), 0]);
        }
        call(op, &request).unwrap().unwrap()
    }

    #[test]
    fn positions_count_utf16_units() {
        assert_eq!(run("typed", json!({ "text": "👋 đ", "letter": "(" })), json!({ "at": 4, "len": 0, "text": "()", "sel": [5, 0] }));
        let edit = run("enter", json!({ "text": "👋\n- đá" }));
        assert_eq!((edit["at"].clone(), edit["text"].clone(), edit["sel"].clone()), (json!(7), json!("\n- "), json!([10, 0])));
        assert_eq!(run("format", json!({ "text": "👋 đá", "sel": [3, 2], "format": "bold" }))["sel"], json!([5, 2]));
        assert_eq!(run("find", json!({ "text": "👋 Đá đá", "query": "da" })), json!([[3, 2], [6, 2]]));
    }

    #[test]
    fn the_format_bar_asks_what_the_selection_is_and_changes_it() {
        let text = "👋 **đá**\n\n| a | b |\n| --- | :-: |\n| c | d |";
        let state = run("formatState", json!({ "text": text, "sel": [5, 2] }));
        assert_eq!(state, json!({ "on": ["bold"], "table": null }));
        let at = text.encode_utf16().count() - 3;
        let state = run("formatState", json!({ "text": text, "sel": [at, 1] }));
        assert_eq!(state, json!({ "on": ["center"], "table": { "at": 11, "body": true, "columns": 2 } }));
        assert_eq!(run("formatState", json!({ "text": "```\na\n```", "sel": [4, 1] })), Value::Null);
        let edit = run("table", json!({ "text": text, "sel": [at, 1], "do": "rowBelow" }));
        assert_eq!((&edit["at"], &edit["text"]), (&json!(at + 3), &json!("\n|  |  |")));
        assert_eq!(run("line", json!({ "text": "a", "sel": [0, 1], "format": "heading2" }))["text"], json!("## a"));
    }

    #[test]
    fn a_key_with_nothing_to_do_answers_null() {
        assert_eq!(run("enter", json!({ "text": "plain" })), Value::Null);
        assert_eq!(run("backspace", json!({ "text": "ab", "sel": [0, 2] })), Value::Null);
        assert!(call("list", &json!({})).is_none());
    }

    #[test]
    fn dragging_a_node_twice_adds_up_in_the_layout_line() {
        let source = "flowchart LR\n    A --> B\n";
        let text = format!("đ\n```mermaid\n{source}```\n");
        let edit = run("moveNode", json!({ "text": text, "source": source, "node": "B", "dx": 10, "dy": -4 }));
        let moved = edit["text"].as_str().unwrap().to_owned();
        assert_eq!((&edit["at"], moved.as_str()), (&json!(13), "flowchart LR\n    A --> B\n%% cast-layout B=10,-4\n"));
        let text = text.replace(source, &moved);
        let edit = run("moveNode", json!({ "text": text, "source": moved, "node": "B", "dx": 1, "dy": 4 }));
        assert!(edit["text"].as_str().unwrap().ends_with("B=11,0\n"));
    }
}
