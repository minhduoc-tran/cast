use super::TableEdit::*;
use super::*;

const TABLE: &str = "chữ\n\n| Việc | Ai |\n| --- | :-: |\n| ăn | tôi |\n| ngủ | bạn |\n\nhết";

/// Edits with `word` selected; the new text with the caret as `^`.
fn run(text: &str, word: &str, edit: TableEdit) -> Option<String> {
    let start = text.find(word).unwrap();
    let edit = edit_table(text, start..start + word.len(), edit)?;
    let mut new = text.to_owned();
    new.replace_range(edit.range, &edit.text);
    new.insert(edit.selection.end, '^');
    Some(new)
}

fn body(text: &str) -> String {
    text.trim_start_matches("chữ\n\n").trim_end_matches("\n\nhết").to_owned()
}

#[test]
fn rows_are_added_beside_the_caret_and_deleted() {
    assert_eq!(body(&run(TABLE, "tôi", RowBelow).unwrap()), "| Việc | Ai |\n| --- | :-: |\n| ăn | tôi |\n|  | ^ |\n| ngủ | bạn |");
    assert_eq!(body(&run(TABLE, "ăn", RowAbove).unwrap()), "| Việc | Ai |\n| --- | :-: |\n| ^ |  |\n| ăn | tôi |\n| ngủ | bạn |");
    assert_eq!(body(&run(TABLE, "Việc", RowBelow).unwrap()), "| Việc | Ai |\n| --- | :-: |\n| ^ |  |\n| ăn | tôi |\n| ngủ | bạn |");
    assert_eq!(run(TABLE, "Việc", RowAbove), None);
    assert_eq!(body(&run(TABLE, "tôi", DeleteRow).unwrap()), "| Việc | Ai |\n| --- | :-: |\n| ngủ | ^bạn |");
    assert_eq!(body(&run(TABLE, "bạn", DeleteRow).unwrap()), "| Việc | Ai |\n| --- | :-: |\n| ăn | ^tôi |");
    assert_eq!(body(&run(TABLE, "ăn | tôi |\n| ngủ", DeleteRow).unwrap()), "| ^Việc | Ai |\n| --- | :-: |");
    assert_eq!(run(TABLE, "Ai", DeleteRow), None);
}

#[test]
fn columns_are_added_and_deleted_in_every_row() {
    assert_eq!(body(&run(TABLE, "ăn", ColumnAfter).unwrap()), "| Việc |  | Ai |\n| --- | --- | :-: |\n| ăn | ^ | tôi |\n| ngủ |  | bạn |");
    assert_eq!(body(&run(TABLE, "Việc", ColumnBefore).unwrap()), "| ^ | Việc | Ai |\n| --- | --- | :-: |\n|  | ăn | tôi |\n|  | ngủ | bạn |");
    assert_eq!(body(&run(TABLE, "bạn", DeleteColumn).unwrap()), "| Việc |\n| --- |\n| ăn |\n| ^ngủ |");
    assert_eq!(run("| a |\n| --- |\n| b |", "b", DeleteColumn), None);
}

#[test]
fn tables_without_outer_pipes_short_rows_and_quotes_work_too() {
    assert_eq!(run("> a | b\n> --- | ---\n> c", "b", ColumnAfter).unwrap(), "> | a | b | ^ |\n> | --- | --- | --- |\n> c");
    assert_eq!(run("a | b\n--- | ---\nx |", "x", ColumnAfter).unwrap(), "| a |  | b |\n| --- | --- | --- |\n| x | ^ |");
    assert_eq!(run("a \\| b | c\n--- | ---", "c", DeleteColumn).unwrap(), "| ^a \\| b |\n| --- |");
}

#[test]
fn a_column_is_aligned_and_back() {
    let aligned = run(TABLE, "ăn", Align(crate::Align::Right)).unwrap();
    assert!(aligned.contains("| --: | :-: |\n| ăn^ |"), "{aligned}");
    assert!(run(TABLE, "tôi", Align(crate::Align::Center)).unwrap().contains("| --- | --- |"));
    assert!(run(TABLE, "tôi", Align(crate::Align::Left)).unwrap().contains("| --- | :-- |"));
}

#[test]
fn only_a_table_is_one() {
    assert_eq!(table_state("a | b\nc | d", 0..1), None);
    assert_eq!(table_state("```\n| a |\n| --- |\n```", 6..7), None);
    assert_eq!(table_state(TABLE, 0..1), None);
    let at = TABLE.find("tôi").unwrap();
    assert_eq!(table_state(TABLE, at..at), Some(TableState { start: 7, is_body: true, columns: 2, align: crate::Align::Center }));
}
