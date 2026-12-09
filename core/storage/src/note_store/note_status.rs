//! A note's progress marker, stored as a small integer.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NoteStatus {
    #[default]
    None = 0,
    Active = 1,
    OnHold = 2,
    Completed = 3,
    Dropped = 4,
}

impl NoteStatus {
    pub const ALL: [NoteStatus; 5] =
        [NoteStatus::None, NoteStatus::Active, NoteStatus::OnHold, NoteStatus::Completed, NoteStatus::Dropped];

    /// An unknown number (a newer cast's status) reads as `None`.
    pub fn from_i64(value: i64) -> Self {
        Self::ALL.into_iter().find(|status| *status as i64 == value).unwrap_or_default()
    }

    pub fn as_i64(self) -> i64 {
        self as i64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_and_unknown_is_none() {
        for status in NoteStatus::ALL {
            assert_eq!(NoteStatus::from_i64(status.as_i64()), status);
        }
        assert_eq!(NoteStatus::from_i64(99), NoteStatus::None);
        assert_eq!(NoteStatus::from_i64(-1), NoteStatus::None);
    }
}
