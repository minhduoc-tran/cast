//! The mouse wheel or trackpad over a result list: the rows on screen scroll a row at a time, and the
//! selection is carried along when it would leave them (the list only ever shows rows around it).

use std::rc::Rc;

use gpui::{App, ScrollWheelEvent, Window};

/// Called with each wheel or trackpad scroll over the list's rows.
pub type OnListScroll = Rc<dyn Fn(&ScrollWheelEvent, &mut Window, &mut App)>;

/// Scrolling not yet worth a whole row (a trackpad sends a few pixels at a time).
#[derive(Debug, Default)]
pub struct WheelRows {
    pending: f32,
}

impl WheelRows {
    /// Adds `pixels` scrolled towards the end of the list (negative: towards the start) and returns
    /// the whole rows to move.
    pub fn add(&mut self, pixels: f32, row_pitch: f32) -> isize {
        if row_pitch <= 0. || !pixels.is_finite() {
            return 0;
        }
        // A change of direction starts over rather than first paying back what was left.
        if self.pending * pixels < 0. {
            self.pending = 0.;
        }
        self.pending += pixels / row_pitch;
        let rows = self.pending.trunc();
        self.pending -= rows;
        rows as isize
    }

    /// Forgets the part row left (at an end of the list, so turning back moves at once).
    pub fn reset(&mut self) {
        self.pending = 0.;
    }
}

/// The first row on screen and the selection after scrolling `rows` (negative: up), or `None` when
/// the list is already at that end or fits on screen.
pub fn scroll_list_window(
    offset: usize,
    selected: usize,
    len: usize,
    visible_rows: usize,
    rows: isize,
) -> Option<(usize, usize)> {
    if visible_rows == 0 || len <= visible_rows {
        return None;
    }
    let last_offset = len - visible_rows;
    let new_offset = offset.saturating_add_signed(rows).min(last_offset);
    if new_offset == offset {
        return None;
    }
    let new_selected = selected.clamp(new_offset, new_offset + visible_rows - 1);
    Some((new_offset, new_selected))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pixels_add_up_to_whole_rows() {
        let mut wheel = WheelRows::default();
        assert_eq!(wheel.add(10., 40.), 0);
        assert_eq!(wheel.add(10., 40.), 0);
        assert_eq!(wheel.add(25., 40.), 1);
        assert_eq!(wheel.add(-50., 40.), -1);
        assert_eq!(wheel.add(120., 40.), 3);
        assert_eq!(wheel.add(1., 0.), 0);
    }

    #[test]
    fn turning_back_starts_over() {
        let mut wheel = WheelRows::default();
        assert_eq!(wheel.add(30., 40.), 0);
        assert_eq!(wheel.add(-40., 40.), -1);
    }

    #[test]
    fn scrolling_carries_the_selection_along() {
        // 20 rows, 9 on screen, row 0 selected: two rows down drags it to the new first row.
        assert_eq!(scroll_list_window(0, 0, 20, 9, 2), Some((2, 2)));
        // A selection still on screen stays.
        assert_eq!(scroll_list_window(0, 5, 20, 9, 2), Some((2, 5)));
        // Up: a selection below the window comes up to its last row.
        assert_eq!(scroll_list_window(5, 13, 20, 9, -3), Some((2, 10)));
    }

    #[test]
    fn stops_at_the_ends() {
        assert_eq!(scroll_list_window(0, 0, 20, 9, -1), None);
        assert_eq!(scroll_list_window(11, 15, 20, 9, 1), None);
        assert_eq!(scroll_list_window(9, 15, 20, 9, 5), Some((11, 15)));
        assert_eq!(scroll_list_window(2, 4, 20, 9, -5), Some((0, 4)));
        // Everything fits: nothing to scroll.
        assert_eq!(scroll_list_window(0, 0, 5, 9, 1), None);
    }
}
