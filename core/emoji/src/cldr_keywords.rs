//! Search keywords per emoji from the Unicode CLDR annotations, English and
//! Vietnamese, generated into `data/cldr-keywords.tsv` by
//! `data/generate-cldr-keywords.py` and compiled into the binary.

use std::collections::HashMap;

const CLDR_KEYWORDS: &str = include_str!("../data/cldr-keywords.tsv");

/// One emoji's keywords, `|`-separated; the first is its spoken name.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Keywords {
    pub en: &'static str,
    pub vi: &'static str,
}

impl Keywords {
    /// The Vietnamese name, e.g. "mặt cười với nước mắt vui sướng".
    pub fn vi_name(&self) -> Option<&'static str> {
        self.vi.split('|').next().filter(|name| !name.is_empty())
    }
}

/// Keyed by the emoji without U+FE0F (CLDR leaves the variation selector out).
pub(crate) fn load() -> HashMap<&'static str, Keywords> {
    CLDR_KEYWORDS
        .lines()
        .filter_map(|line| {
            let mut fields = line.split('\t');
            let emoji = fields.next()?;
            Some((emoji, Keywords { en: fields.next().unwrap_or_default(), vi: fields.next().unwrap_or_default() }))
        })
        .collect()
}

/// `emoji` the way CLDR writes it.
pub(crate) fn cldr_key(emoji: &str) -> String {
    emoji.replace('\u{fe0f}', "")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn red_heart_has_both_languages() {
        let keywords = load();
        let heart = keywords[cldr_key("❤️").as_str()];
        assert!(heart.en.split('|').any(|word| word == "love"));
        assert_eq!(heart.vi_name(), Some("trái tim màu đỏ"));
    }
}
