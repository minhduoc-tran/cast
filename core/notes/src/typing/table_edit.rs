//! A Markdown table's rows and columns: which cells a selection is in, adding, deleting, aligning.

use std::ops::Range;

use super::{TextEdit, is_valid, line_start};
use crate::Align;
use crate::code_syntax::block_at;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TableEdit {
    RowAbove,
    RowBelow,
    ColumnBefore,
    ColumnAfter,
    DeleteRow,
    DeleteColumn,
    /// Aligned that way already: back to none.
    Align(Align),
}

/// A line of a table.
#[derive(Debug, Clone)]
pub(super) struct Row {
    /// Where the line starts and ends in the text.
    line: Range<usize>,
    /// What is between its pipes, spaces and all.
    pub cells: Vec<Range<usize>>,
    /// Bytes of indent and `>`s.
    prefix: usize,
}

/// The heading row, the line of dashes, then the rest.
#[derive(Debug, Clone)]
pub(super) struct Table {
    rows: Vec<Row>,
}

/// `line`, which starts at `start`, as a row; `None` without a pipe.
fn row(line: &str, start: usize) -> Option<Row> {
    let prefix = line.bytes().take_while(|byte| matches!(byte, b' ' | b'\t' | b'>')).count();
    let end = line.trim_end().len();
    let mut pipes = Vec::new();
    let mut is_escaped = false;
    for (at, byte) in line.bytes().enumerate().take(end).skip(prefix) {
        if byte == b'|' && !is_escaped {
            pipes.push(at);
        }
        is_escaped = byte == b'\\' && !is_escaped;
    }
    let first = *pipes.first()?;
    let mut edges = Vec::with_capacity(pipes.len() + 2);
    if first != prefix {
        edges.push(prefix);
    }
    edges.extend(pipes.iter().map(|at| at + 1));
    // Each cell runs to the pipe before the next one.
    let mut cells: Vec<_> = edges.windows(2).map(|pair| pair[0]..pair[1] - 1).collect();
    let last = *edges.last()?;
    if last < end || cells.is_empty() {
        cells.push(last.min(end)..end);
    }
    let cells = cells.into_iter().map(|cell| start + cell.start..start + cell.end).collect();
    Some(Row { line: start..start + line.len(), cells, prefix })
}

/// The alignment a cell of the line of dashes gives, if it is one.
fn alignment(cell: &str) -> Option<Align> {
    let cell = cell.trim();
    let dashes = cell.trim_start_matches(':').trim_end_matches(':');
    let colons = cell.len() - dashes.len();
    if dashes.is_empty() || colons > 2 || !dashes.bytes().all(|byte| byte == b'-') {
        return None;
    }
    Some(match (cell.starts_with(':'), cell.ends_with(':')) {
        (true, true) => Align::Center,
        (true, false) => Align::Left,
        (false, true) => Align::Right,
        (false, false) => Align::None,
    })
}

/// The table the line at `at` is part of. Code is not looked out for.
pub(super) fn table_at(text: &str, at: usize) -> Option<Table> {
    let own = line_start(text, at);
    let line_at = |start: usize| {
        let end = text[start..].find('\n').map_or(text.len(), |newline| start + newline);
        row(&text[start..end], start)
    };
    let mut rows = vec![line_at(own)?];
    let mut start = own;
    while start > 0 {
        start = line_start(text, start - 1);
        let Some(above) = line_at(start) else { break };
        rows.push(above);
    }
    rows.reverse();
    let mut end = rows.last()?.line.end;
    while end < text.len() {
        let Some(below) = line_at(end + 1) else { break };
        end = below.line.end;
        rows.push(below);
    }
    let dashes = (1..rows.len()).find(|&index| {
        rows[index].cells.len() == rows[index - 1].cells.len()
            && rows[index].cells.iter().all(|cell| alignment(&text[cell.clone()]).is_some())
    })?;
    rows.drain(..dashes - 1);
    (rows[0].line.start <= own).then_some(Table { rows })
}

/// The cells of the line at `at` that hold words: none of the line of dashes. `None` outside a table.
pub(super) fn word_cells(text: &str, at: usize) -> Option<Vec<Range<usize>>> {
    let table = table_at(text, at)?;
    let index = table.row_of(at);
    Some(if index == 1 { Vec::new() } else { table.rows[index].cells.clone() })
}

impl Table {
    fn row_of(&self, at: usize) -> usize {
        self.rows.iter().rposition(|row| row.line.start <= at).unwrap_or(0)
    }

    fn column_of(&self, row: usize, at: usize) -> usize {
        self.rows[row].cells.iter().rposition(|cell| cell.start <= at).unwrap_or(0).min(self.width() - 1)
    }

    fn width(&self) -> usize {
        self.rows[0].cells.len()
    }

    fn align_of(&self, text: &str, column: usize) -> Align {
        self.rows[1].cells.get(column).and_then(|cell| alignment(&text[cell.clone()])).unwrap_or(Align::None)
    }
}

/// What can be done to the table the selection is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TableState {
    /// Where the table starts.
    pub start: usize,
    /// Not the heading row, nor the line under it.
    pub is_body: bool,
    pub columns: usize,
    pub align: Align,
}

/// `None`: the selection does not start in a table.
pub fn table_state(text: &str, selection: Range<usize>) -> Option<TableState> {
    if !is_valid(text, &selection) {
        return None;
    }
    let table = table_at(text, selection.start)?;
    if block_at(text, selection.start).is_some() {
        return None;
    }
    let row = table.row_of(selection.start);
    let column = table.column_of(row, selection.start);
    Some(TableState { start: table.rows[0].line.start, is_body: row > 1, columns: table.width(), align: table.align_of(text, column) })
}

/// Changes the table the selection starts in; `None` when it cannot: outside one, above its heading,
/// its last column.
pub fn edit_table(text: &str, selection: Range<usize>, edit: TableEdit) -> Option<TextEdit> {
    let state = table_state(text, selection.clone())?;
    let table = table_at(text, selection.start)?;
    let row = table.row_of(selection.start);
    let column = table.column_of(row, selection.start);
    match edit {
        TableEdit::RowAbove | TableEdit::RowBelow => {
            if edit == TableEdit::RowAbove && !state.is_body {
                return None;
            }
            // Under the heading is under its dashes.
            let after = if edit == TableEdit::RowAbove { row - 1 } else { row.max(1) };
            let prefix = prefix_of(text, &table.rows[after]);
            let at = table.rows[after].line.end;
            let caret = at + 1 + prefix.len() + 2 + 3 * column;
            Some(TextEdit::caret(at..at, format!("\n{prefix}|{}", "  |".repeat(table.width())), caret))
        }
        TableEdit::DeleteRow => {
            if !state.is_body {
                return None;
            }
            let last = table.row_of(selection.end.max(selection.start + 1) - 1).max(row);
            let range = table.rows[row - 1].line.end..table.rows[last].line.end;
            // The caret goes to the same column of the row now there, or of the one above.
            let (to, shift) = match table.rows.get(last + 1) {
                Some(next) => (next, range.len()),
                None => (&table.rows[if row == 2 { 0 } else { row - 1 }], 0),
            };
            let cell = to.cells.get(column).or(to.cells.last())?;
            Some(TextEdit::caret(range, "", words(text, cell).start - shift))
        }
        TableEdit::ColumnBefore | TableEdit::ColumnAfter => {
            let at = column + usize::from(edit == TableEdit::ColumnAfter);
            Some(rewrite(text, &table, row, at, |index, cells| {
                while cells.len() < at {
                    cells.push("  ".to_owned());
                }
                cells.insert(at, if index == 1 { " --- " } else { "  " }.to_owned());
            }))
        }
        TableEdit::DeleteColumn => {
            if state.columns < 2 {
                return None;
            }
            Some(rewrite(text, &table, row, column.min(state.columns - 2), |_, cells| {
                if column < cells.len() {
                    cells.remove(column);
                }
            }))
        }
        TableEdit::Align(align) => {
            let align = if align == state.align { Align::None } else { align };
            let cell = table.rows[1].cells.get(column)?.clone();
            let colons = match align {
                Align::None => 0,
                Align::Left | Align::Right => 1,
                Align::Center => 2,
            };
            let dashes = "-".repeat(text[cell.clone()].trim().len().max(3) - colons);
            let new = match align {
                Align::None => format!(" {dashes} "),
                Align::Left => format!(" :{dashes} "),
                Align::Right => format!(" {dashes}: "),
                Align::Center => format!(" :{dashes}: "),
            };
            let moved = |at: usize| if at >= cell.end { at + new.len() - cell.len() } else { at };
            Some(TextEdit { selection: moved(selection.start)..moved(selection.end), range: cell.clone(), text: new })
        }
    }
}

/// The indent and `>`s a line beside `row` starts with.
fn prefix_of<'a>(text: &'a str, row: &Row) -> &'a str {
    &text[row.line.start..row.line.start + row.prefix]
}

/// `cell` without the spaces around its words; one space in when it has none.
fn words(text: &str, cell: &Range<usize>) -> Range<usize> {
    let part = &text[cell.clone()];
    if part.trim().is_empty() {
        let at = cell.start + part.len().min(1);
        return at..at;
    }
    let start = cell.start + part.len() - part.trim_start().len();
    start..start + part.trim().len()
}

/// Every row with its cells changed by `edit`, the caret in `column` of `row`.
fn rewrite(text: &str, table: &Table, row: usize, column: usize, edit: impl Fn(usize, &mut Vec<String>)) -> TextEdit {
    let range = table.rows[0].line.start..table.rows[table.rows.len() - 1].line.end;
    let (mut new, mut caret) = (String::new(), 0);
    // The line of dashes is no place for a caret.
    let row = if row == 1 { 0 } else { row };
    for (index, old) in table.rows.iter().enumerate() {
        if index > 0 {
            new.push('\n');
        }
        let mut cells: Vec<String> = old.cells.iter().map(|cell| {
            let cell = &text[cell.clone()];
            // Without outer pipes the words may stand right at the line's ends.
            let (before, after) = (!cell.starts_with([' ', '\t']), !cell.ends_with([' ', '\t']));
            format!("{}{cell}{}", if before { " " } else { "" }, if after { " " } else { "" })
        }).collect();
        edit(index, &mut cells);
        new.push_str(prefix_of(text, old));
        new.push('|');
        for (at, cell) in cells.iter().enumerate() {
            if index == row && at <= column {
                caret = range.start + new.len() + words(cell, &(0..cell.len())).start;
            }
            new.push_str(cell);
            new.push('|');
        }
    }
    TextEdit::caret(range, new, caret)
}

#[cfg(test)]
#[path = "table_edit_tests.rs"]
mod tests;
