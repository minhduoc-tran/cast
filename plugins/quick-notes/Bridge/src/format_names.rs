//! The names the app's format bar calls formats by, and which of them the selection has.

use std::ops::Range;

use cast_notes::{
    Align, InlineFormat, LineFormat, TableEdit, has_line_format, table_state, toggle_format, toggle_line_format,
};
use serde_json::{Value, json};

use crate::offsets::Offsets;

const INLINE: [(&str, InlineFormat); 4] = [
    ("bold", InlineFormat::Bold),
    ("italic", InlineFormat::Italic),
    ("strike", InlineFormat::Strike),
    ("code", InlineFormat::Code),
];

const LINES: [(&str, LineFormat); 7] = [
    ("heading1", LineFormat::Heading(1)),
    ("heading2", LineFormat::Heading(2)),
    ("heading3", LineFormat::Heading(3)),
    ("bullet", LineFormat::Bullet),
    ("numbered", LineFormat::Numbered),
    ("todo", LineFormat::Todo),
    ("quote", LineFormat::Quote),
];

const TABLE: [(&str, TableEdit); 9] = [
    ("rowAbove", TableEdit::RowAbove),
    ("rowBelow", TableEdit::RowBelow),
    ("columnBefore", TableEdit::ColumnBefore),
    ("columnAfter", TableEdit::ColumnAfter),
    ("deleteRow", TableEdit::DeleteRow),
    ("deleteColumn", TableEdit::DeleteColumn),
    ("left", TableEdit::Align(Align::Left)),
    ("center", TableEdit::Align(Align::Center)),
    ("right", TableEdit::Align(Align::Right)),
];

fn named<T: Copy>(names: &[(&str, T)], name: &str) -> Option<T> {
    names.iter().find(|(own, _)| *own == name).map(|(_, format)| *format)
}

pub fn format_named(name: &str) -> Option<InlineFormat> {
    named(&INLINE, name)
}

pub fn line_named(name: &str) -> Option<LineFormat> {
    named(&LINES, name)
}

pub fn table_named(name: &str) -> Option<TableEdit> {
    named(&TABLE, name)
}

/// `{"on": [names the selection has], "table": {"at", "body", "columns"} | null}`, or `null` where nothing
/// can be formatted: in code.
pub fn format_state(text: &str, offsets: &Offsets, sel: Range<usize>) -> Value {
    let table = table_state(text, sel.clone());
    let takes_lines = table.is_none() && toggle_line_format(text, sel.clone(), LineFormat::Quote).is_some();
    let mut on = Vec::new();
    let mut takes_marks = false;
    for (name, format) in INLINE {
        if let Some(edit) = toggle_format(text, sel.clone(), format) {
            takes_marks = true;
            // Taking marks off leaves less.
            if edit.text.len() < edit.range.len() {
                on.push(name);
            }
        }
    }
    if table.is_none() && !takes_lines && !takes_marks {
        return Value::Null;
    }
    match &table {
        Some(table) => on.extend(TABLE.iter().filter(|(_, edit)| *edit == TableEdit::Align(table.align)).map(|(name, _)| *name)),
        None => on.extend(LINES.iter().filter(|(_, format)| has_line_format(text, sel.clone(), *format)).map(|(name, _)| *name)),
    }
    json!({ "on": on, "table": table.map(|table| json!({ "at": offsets.utf16(table.start), "body": table.is_body, "columns": table.columns })) })
}
