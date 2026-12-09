//! The notes the user opened, to walk back and forward through (⌘[ ⌘]) as
//! in a browser. Pure, so it is tested without a window.

/// The most notes kept behind the open one.
const LIMIT: usize = 100;

#[derive(Default)]
pub struct NoteHistory {
    back: Vec<i64>,
    forward: Vec<i64>,
    current: Option<i64>,
}

impl NoteHistory {
    pub fn can_go_back(&self) -> bool {
        !self.back.is_empty()
    }

    pub fn can_go_forward(&self) -> bool {
        !self.forward.is_empty()
    }

    /// The user opened `id`: what was open goes behind it, and what was
    /// ahead is forgotten.
    pub fn visit(&mut self, id: i64) {
        if self.current == Some(id) {
            return;
        }
        if let Some(previous) = self.current.replace(id) {
            self.back.push(previous);
            if self.back.len() > LIMIT {
                self.back.remove(0);
            }
        }
        self.forward.clear();
    }

    /// `id` opened by itself (a list that changed): it takes the place of
    /// the open note, nothing else moves.
    pub fn replace(&mut self, id: i64) {
        self.current = Some(id);
    }

    /// The note one step back that `alive` still finds, now open; the ones
    /// `alive` refuses are dropped.
    pub fn back(&mut self, alive: impl Fn(i64) -> bool) -> Option<i64> {
        step(&mut self.back, &mut self.forward, &mut self.current, alive)
    }

    /// The same, forward.
    pub fn forward(&mut self, alive: impl Fn(i64) -> bool) -> Option<i64> {
        step(&mut self.forward, &mut self.back, &mut self.current, alive)
    }

    /// `id` is gone (trashed, deleted): no step lands on it.
    pub fn forget(&mut self, id: i64) {
        self.back.retain(|&other| other != id);
        self.forward.retain(|&other| other != id);
        if self.current == Some(id) {
            self.current = None;
        }
    }
}

/// Pops `from` until a live note, which opens; what was open goes on `onto`.
fn step(
    from: &mut Vec<i64>,
    onto: &mut Vec<i64>,
    current: &mut Option<i64>,
    alive: impl Fn(i64) -> bool,
) -> Option<i64> {
    let landed = loop {
        let candidate = from.pop()?;
        if alive(candidate) {
            break candidate;
        }
    };
    if let Some(previous) = current.replace(landed) {
        onto.push(previous);
    }
    Some(landed)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all(_: i64) -> bool {
        true
    }

    fn visited(ids: &[i64]) -> NoteHistory {
        let mut history = NoteHistory::default();
        ids.iter().for_each(|&id| history.visit(id));
        history
    }

    #[test]
    fn back_and_forward_walk_the_visited_notes() {
        let mut history = visited(&[1, 2, 3]);
        assert!(history.can_go_back() && !history.can_go_forward());
        assert_eq!(history.back(all), Some(2));
        assert_eq!(history.back(all), Some(1));
        assert_eq!(history.back(all), None);
        assert_eq!(history.forward(all), Some(2));
        assert_eq!(history.forward(all), Some(3));
        assert_eq!(history.forward(all), None);
    }

    #[test]
    fn a_new_visit_cuts_off_what_was_ahead() {
        let mut history = visited(&[1, 2, 3]);
        history.back(all);
        history.visit(4);
        assert!(!history.can_go_forward());
        assert_eq!(history.back(all), Some(2));
        assert_eq!(history.back(all), Some(1));
    }

    #[test]
    fn opening_the_open_note_again_changes_nothing() {
        let history = visited(&[1, 1]);
        assert!(!history.can_go_back());
    }

    #[test]
    fn steps_skip_notes_that_are_gone() {
        let mut history = visited(&[1, 2, 3, 4]);
        assert_eq!(history.back(|id| id != 3 && id != 2), Some(1));
        assert!(!history.can_go_back());
        assert_eq!(history.forward(all), Some(4));
    }

    #[test]
    fn forgotten_notes_leave_both_stacks_and_the_open_slot() {
        let mut history = visited(&[1, 2, 3]);
        history.back(all);
        history.forget(1);
        history.forget(3);
        assert!(!history.can_go_back() && !history.can_go_forward());
        history.forget(2);
        history.visit(5);
        // Nothing was open to go behind it.
        assert!(!history.can_go_back());
    }

    #[test]
    fn replace_swaps_the_open_note_without_a_trace() {
        let mut history = visited(&[1, 2]);
        history.replace(7);
        assert_eq!(history.back(all), Some(1));
        assert_eq!(history.forward(all), Some(7));
    }

    #[test]
    fn only_the_last_hundred_stay() {
        let mut history = visited(&(0..150).collect::<Vec<_>>());
        let mut steps = 0;
        while history.back(all).is_some() {
            steps += 1;
        }
        assert_eq!(steps, LIMIT);
    }
}
