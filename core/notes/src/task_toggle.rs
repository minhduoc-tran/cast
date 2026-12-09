//! Flipping a task's checkbox in the note text.

use std::ops::Range;

/// The edit that flips the checkbox at `marker_offset` (a [`crate::TaskMarker`]
/// offset): the range to replace and its new text. `None` if the body no
/// longer has a `[ ]`, `[x]` or `[X]` there (the note changed since parsing).
pub fn toggle_task(body: &str, marker_offset: usize) -> Option<(Range<usize>, &'static str)> {
    let end = marker_offset.checked_add(3)?;
    let replacement = match body.get(marker_offset..end)? {
        "[ ]" => "[x]",
        "[x]" | "[X]" => "[ ]",
        _ => return None,
    };
    Some((marker_offset..end, replacement))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unchecked_becomes_checked_and_back() {
        assert_eq!(toggle_task("- [ ] a", 2), Some((2..5, "[x]")));
        assert_eq!(toggle_task("- [x] a", 2), Some((2..5, "[ ]")));
        assert_eq!(toggle_task("- [X] a", 2), Some((2..5, "[ ]")));
    }

    #[test]
    fn a_wrong_offset_is_refused() {
        assert_eq!(toggle_task("- [ ] a", 1), None);
        assert_eq!(toggle_task("- [ ] a", 100), None);
        assert_eq!(toggle_task("- [ ", 2), None);
        // Inside a multibyte char: no panic.
        assert_eq!(toggle_task("Đi", 1), None);
        assert_eq!(toggle_task("x", usize::MAX), None);
    }

    #[test]
    fn applying_the_edit_twice_restores_the_text() {
        let mut body = String::from("Đi chợ\n- [ ] sữa\n");
        let offset = body.find('[').unwrap();
        for _ in 0..2 {
            let (range, text) = toggle_task(&body, offset).unwrap();
            body.replace_range(range, text);
        }
        assert_eq!(body, "Đi chợ\n- [ ] sữa\n");
    }
}
