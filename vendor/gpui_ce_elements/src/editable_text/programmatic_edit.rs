// Modified for cast: new file. Pure caret math for `EditableTextState::edit_range`.

use std::{ops::Range, rc::Rc};

/// An edit to make instead of typing: replace `range` with `text`, then select `selection` (UTF-8 bytes of
/// the new text; a caret when empty).
pub struct TypedEdit {
    pub range: Range<usize>,
    pub text: String,
    pub selection: Range<usize>,
}

/// See `EditableTextState::set_typing_rule`.
pub type TypingRule = Rc<dyn Fn(&str, Range<usize>, &str) -> Option<TypedEdit>>;

/// Where byte `index` lands after `replaced` is swapped for `new_len` bytes. Indices at or before the edit start stay;
/// indices at or after its end shift by the length change; indices inside move to the end of the new text.
pub(super) fn shift_index(index: usize, replaced: &Range<usize>, new_len: usize) -> usize {
    if index <= replaced.start {
        index
    } else if index >= replaced.end {
        index - (replaced.end - replaced.start) + new_len
    } else {
        replaced.start + new_len
    }
}

#[cfg(test)]
mod tests {
    use super::shift_index;

    #[test]
    fn before_and_at_start_stay() {
        assert_eq!(shift_index(0, &(3..5), 10), 0);
        assert_eq!(shift_index(3, &(3..5), 10), 3);
    }

    #[test]
    fn after_shifts_by_length_change() {
        assert_eq!(shift_index(5, &(3..5), 10), 13);
        assert_eq!(shift_index(9, &(3..5), 0), 7);
        assert_eq!(shift_index(4, &(4..4), 3), 4);
        assert_eq!(shift_index(7, &(4..4), 3), 10);
    }

    #[test]
    fn inside_moves_to_end_of_new_text() {
        assert_eq!(shift_index(4, &(3..6), 2), 5);
        assert_eq!(shift_index(4, &(3..6), 0), 3);
    }
}
