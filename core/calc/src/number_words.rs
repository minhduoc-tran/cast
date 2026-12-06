//! An answer read out in words, like Raycast shows under it: `220000` is
//! "Two hundred twenty thousand" or "Hai trăm hai mươi nghìn". Works from
//! the answer's raw text, so the words say exactly the digits shown;
//! decimals are read digit by digit ("three point one four").

use crate::{number_words_english, number_words_vietnamese};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WordsLanguage {
    En,
    Vi,
}

/// `raw` is [`crate::Calculation::raw`]. `None` for scientific notation
/// (`1.2e30`): no one reads those out.
pub fn number_words(raw: &str, language: WordsLanguage) -> Option<String> {
    let (negative, unsigned) = raw.strip_prefix('-').map_or((false, raw), |rest| (true, rest));
    let (integer, fraction) = unsigned.split_once('.').unwrap_or((unsigned, ""));
    let all_digits = |text: &str| text.chars().all(|c| c.is_ascii_digit());
    if integer.is_empty() || !all_digits(integer) || !all_digits(fraction) {
        return None;
    }
    let integer: u64 = integer.parse().ok()?;
    let digits = fraction.bytes().map(|digit| usize::from(digit - b'0'));
    let (sign, mut words, point, digit_names) = match language {
        WordsLanguage::En => {
            ("minus", number_words_english::integer(integer), "point", number_words_english::DIGITS)
        }
        WordsLanguage::Vi => {
            ("âm", number_words_vietnamese::integer(integer), "phẩy", number_words_vietnamese::DIGITS)
        }
    };
    if !fraction.is_empty() {
        words.push(' ');
        words.push_str(point);
        digits.for_each(|digit| {
            words.push(' ');
            words.push_str(digit_names[digit]);
        });
    }
    if negative {
        words = format!("{sign} {words}");
    }
    Some(capitalize(&words))
}

fn capitalize(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or_else(String::new, |first| first.to_uppercase().chain(chars).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn en(raw: &str) -> String {
        number_words(raw, WordsLanguage::En).unwrap()
    }

    fn vi(raw: &str) -> String {
        number_words(raw, WordsLanguage::Vi).unwrap()
    }

    #[test]
    fn english() {
        assert_eq!(en("0"), "Zero");
        assert_eq!(en("4"), "Four");
        assert_eq!(en("21"), "Twenty-one");
        assert_eq!(en("105"), "One hundred five");
        assert_eq!(en("220000"), "Two hundred twenty thousand");
        assert_eq!(en("1234567"), "One million two hundred thirty-four thousand five hundred sixty-seven");
        assert_eq!(en("1000000000000"), "One trillion");
        assert_eq!(en("-3.14"), "Minus three point one four");
    }

    #[test]
    fn vietnamese() {
        assert_eq!(vi("0"), "Không");
        assert_eq!(vi("10"), "Mười");
        assert_eq!(vi("15"), "Mười lăm");
        assert_eq!(vi("21"), "Hai mươi mốt");
        assert_eq!(vi("25"), "Hai mươi lăm");
        assert_eq!(vi("105"), "Một trăm linh năm");
        assert_eq!(vi("110"), "Một trăm mười");
        assert_eq!(vi("220000"), "Hai trăm hai mươi nghìn");
        assert_eq!(vi("1005000"), "Một triệu không trăm linh năm nghìn");
        assert_eq!(vi("2050000"), "Hai triệu không trăm năm mươi nghìn");
        assert_eq!(vi("1000000000000"), "Một nghìn tỷ");
        assert_eq!(vi("-1.5"), "Âm một phẩy năm");
    }

    #[test]
    fn scientific_has_no_words() {
        assert_eq!(number_words("1.2676506002e30", WordsLanguage::En), None);
    }
}
