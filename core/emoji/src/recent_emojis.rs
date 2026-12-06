//! The emojis picked lately, newest first (memory only, like the clipboard
//! history): shown as the first section of the picker.

/// One row of the picker grid.
const MAX_RECENT: usize = 10;

#[derive(Debug, Default)]
pub struct RecentEmojis {
    emojis: Vec<&'static str>,
}

impl RecentEmojis {
    /// Moves `emoji` to the front, dropping the oldest past the limit.
    pub fn record(&mut self, emoji: &'static str) {
        self.emojis.retain(|recent| *recent != emoji);
        self.emojis.insert(0, emoji);
        self.emojis.truncate(MAX_RECENT);
    }

    pub fn iter(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.emojis.iter().copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn newest_first_without_duplicates_and_capped() {
        let mut recent = RecentEmojis::default();
        for emoji in ["😀", "🎉", "😀"] {
            recent.record(emoji);
        }
        assert_eq!(recent.iter().collect::<Vec<_>>(), ["😀", "🎉"]);
        for _ in 0..MAX_RECENT {
            recent.record("🔥");
            recent.record("✅");
        }
        assert!(recent.iter().count() <= MAX_RECENT);
    }
}
