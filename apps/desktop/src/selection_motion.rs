//! Presentation of keyboard selection. The logical index and scroll offset
//! change immediately, even when a second key interrupts the slide.
use std::time::{Duration, Instant};

const SLIDE: Duration = Duration::from_millis(120);

#[derive(Default)]
pub struct SelectionMotion {
    slide: Option<Slide>,
}

struct Slide {
    started: Instant,
    index: usize,
    offset: usize,
    from: f32,
}

#[derive(Clone, Copy)]
pub struct SelectionFrame {
    pub index: usize,
    /// Position in visible rows, including the fractional part during a slide.
    pub row: f32,
    pub opacity: f32,
    pub detail_opacity: f32,
}

impl SelectionMotion {
    pub fn reset(&mut self) {
        self.slide = None;
    }

    pub fn move_to(&mut self, old: usize, old_offset: usize, index: usize, offset: usize, now: Instant) {
        // When the list scrolls, the selection stays at the edge. Wrapping
        // also uses a short fade instead of travelling across unrelated rows.
        let target = index.saturating_sub(offset) as f32;
        let from = if old.abs_diff(index) == 1 && old_offset == offset {
            self.sample(old, offset, now).0.row
        } else {
            target
        };
        self.slide = Some(Slide {
            started: now,
            index,
            offset,
            from,
        });
    }

    pub fn sample(&self, index: usize, offset: usize, now: Instant) -> (SelectionFrame, bool) {
        let row = index.saturating_sub(offset) as f32;
        let settled = SelectionFrame {
            index,
            row,
            opacity: 1.,
            detail_opacity: 1.,
        };
        let Some(slide) = &self.slide else {
            return (settled, false);
        };
        let elapsed = now.saturating_duration_since(slide.started);
        if slide.index != index || slide.offset != offset || elapsed >= SLIDE {
            return (settled, false);
        }
        let remaining = (1. - elapsed.as_secs_f32() / SLIDE.as_secs_f32()).powi(3);
        let distance = (slide.from - row).clamp(-1.5, 1.5);
        (
            SelectionFrame {
                index,
                row: row + distance * remaining,
                opacity: if distance == 0. { 1. - 0.45 * remaining } else { 1. },
                detail_opacity: 1. - 0.2 * remaining,
            },
            true,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn index_changes_immediately_but_highlight_glides() {
        let mut motion = SelectionMotion::default();
        let now = Instant::now();
        motion.move_to(4, 2, 5, 2, now);
        let (start, active) = motion.sample(5, 2, now);
        assert!(active);
        assert_eq!(start.index, 5);
        assert_eq!(start.row, 2.);
        let mid = motion.sample(5, 2, now + SLIDE / 2).0;
        assert!(mid.row > 2. && mid.row < 3.);
        let (end, active) = motion.sample(5, 2, now + SLIDE);
        assert!(!active);
        assert_eq!(end.row, 3.);
        assert_eq!(end.detail_opacity, 1.);
    }

    #[test]
    fn reversing_mid_slide_starts_at_the_current_position() {
        let mut motion = SelectionMotion::default();
        let now = Instant::now();
        motion.move_to(1, 0, 2, 0, now);
        let interrupted = now + SLIDE / 3;
        let row = motion.sample(2, 0, interrupted).0.row;
        motion.move_to(2, 0, 1, 0, interrupted);
        assert_eq!(motion.sample(1, 0, interrupted).0.row, row);
        assert!(motion.sample(1, 0, interrupted + SLIDE / 2).0.row < row);
    }

    #[test]
    fn held_key_never_leaves_the_highlight_far_behind() {
        let mut motion = SelectionMotion::default();
        let mut now = Instant::now();
        for index in 1..9 {
            motion.move_to(index - 1, 0, index, 0, now);
            let row = motion.sample(index, 0, now).0.row;
            assert!((index as f32 - row).abs() <= 1.5);
            now += Duration::from_millis(10);
        }
    }

    #[test]
    fn scrolling_and_wrapping_fade_in_place() {
        let mut motion = SelectionMotion::default();
        let now = Instant::now();
        for (old, old_offset, index, offset) in [(8, 0, 9, 1), (9, 1, 0, 0), (0, 0, 9, 1), (2, 2, 1, 1)] {
            motion.move_to(old, old_offset, index, offset, now);
            let frame = motion.sample(index, offset, now).0;
            assert_eq!(frame.row, (index - offset) as f32);
            assert!(frame.opacity < 1.);
        }
    }

    #[test]
    fn query_and_scroll_changes_cancel_motion() {
        let mut motion = SelectionMotion::default();
        let now = Instant::now();
        motion.move_to(1, 0, 2, 0, now);
        assert!(!motion.sample(0, 0, now).1);
        assert!(!motion.sample(2, 1, now).1);
        motion.reset();
        assert!(!motion.sample(2, 0, now).1);
    }
}
