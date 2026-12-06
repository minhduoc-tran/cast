//! The launcher's calculator: typing `2+2` or `200k * 15%` in the search bar
//! shows the answer as the first result.
//!
//! [`eval_query`] is the one entry point. It first decides whether the query
//! was *meant* as arithmetic (see `math_intent`): a date, a version, an IP,
//! `1920x1080` or an app name with digits stays a search. Then it evaluates,
//! and answers only when the result is a real, finite number. It never shows
//! an error: a half-typed `2 +` just has no answer yet.

mod expression_parser;
mod expression_tokens;
mod math_intent;
mod number_format;
mod number_words;
mod number_words_english;
mod number_words_vietnamese;

pub use number_format::{format_display, format_raw};
pub use number_words::{WordsLanguage, number_words};

/// Longer than this is prose, not arithmetic (and bounds the parser's depth).
const MAX_QUERY_LEN: usize = 200;

#[derive(Debug, Clone, PartialEq)]
pub struct Calculation {
    /// The query as typed, without the `=` or `?` people tack on.
    pub expression: String,
    /// Grouped for reading: `1,000,000.5`.
    pub display: String,
    /// What gets pasted: bare, `1000000.5`, and typed back it gives the same.
    pub raw: String,
    pub value: f64,
}

/// The answer to `query`, or `None` when it isn't arithmetic or has no
/// answer (`1/0`, `sqrt(-1)`, unbalanced brackets). Cheap enough to run on
/// every keystroke.
pub fn eval_query(query: &str) -> Option<Calculation> {
    let expression = query.trim().trim_end_matches(['=', '?', ' ', '\t']).trim_end();
    if expression.is_empty() || expression.len() > MAX_QUERY_LEN {
        return None;
    }
    let tokens = expression_tokens::tokenize(expression).ok()?;
    if !math_intent::looks_like_math(expression, &tokens) {
        return None;
    }
    let value = expression_parser::evaluate(&tokens)?;
    Some(Calculation {
        expression: expression.to_owned(),
        display: format_display(value),
        raw: format_raw(value),
        value,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shown(query: &str) -> String {
        eval_query(query).map(|calc| calc.display).unwrap_or_else(|| "—".into())
    }

    #[test]
    fn arithmetic_and_precedence() {
        assert_eq!(shown("2+2"), "4");
        assert_eq!(shown("2 + 3 * 4"), "14");
        assert_eq!(shown("(2 + 3) * 4"), "20");
        assert_eq!(shown("10 / 4"), "2.5");
        assert_eq!(shown("2^10"), "1,024");
        assert_eq!(shown("2^3^2"), "512");
        assert_eq!(shown("-2^2"), "-4");
        assert_eq!(shown("2^-1"), "0.5");
        assert_eq!(shown("7 - -3"), "10");
    }

    #[test]
    fn other_operator_spellings() {
        assert_eq!(shown("3 × 4"), "12");
        assert_eq!(shown("3 x 4"), "12");
        assert_eq!(shown("12 ÷ 4"), "3");
        assert_eq!(shown("12 : 4"), "3");
        assert_eq!(shown("2 ** 3"), "8");
        assert_eq!(shown("9 − 4"), "5");
        assert_eq!(shown("17 mod 5"), "2");
    }

    #[test]
    fn percent_like_a_shop_calculator() {
        assert_eq!(shown("50%"), "0.5");
        assert_eq!(shown("200 * 15%"), "30");
        assert_eq!(shown("200 + 10%"), "220");
        assert_eq!(shown("200 - 25%"), "150");
        assert_eq!(shown("17 % 5"), "2");
        // A percent then more terms.
        assert_eq!(shown("200 * 15% + 5"), "35");
        assert_eq!(shown("200 + 10% - 5"), "215");
        assert_eq!(shown("50% + 10"), "10.5");
    }

    #[test]
    fn functions_and_constants() {
        assert_eq!(shown("sqrt(16)"), "4");
        assert_eq!(shown("sqrt 16 + 1"), "5");
        assert_eq!(shown("√9"), "3");
        assert_eq!(shown("2pi"), "6.2831853072");
        assert_eq!(shown("2π"), "6.2831853072");
        assert_eq!(shown("2(3 + 4)"), "14");
        assert_eq!(shown("ln(e)"), "1");
        assert_eq!(shown("log(1000)"), "3");
        assert_eq!(shown("abs(-3) + round(2.5)"), "6");
        assert_eq!(shown("5!"), "120");
        assert_eq!(shown("sin(pi/2)"), "1");
        assert_eq!(shown("1/2pi"), "0.1591549431");
        assert_eq!(shown("-2pi"), "-6.2831853072");
    }

    #[test]
    fn modulo_takes_the_sign_of_the_divisor() {
        assert_eq!(shown("7 mod -3"), "-2");
        assert_eq!(shown("-7 mod 3"), "2");
    }

    #[test]
    fn unspaced_sums_with_decimals() {
        for (query, answer) in [("1-0.5", "0.5"), ("1.5-0.5", "1"), ("10/2.5", "4"), ("3.14/2", "1.57")] {
            assert_eq!(shown(query), answer, "{query}");
        }
    }

    #[test]
    fn number_spellings() {
        assert_eq!(shown("1,500 + 1"), "1,501");
        assert_eq!(shown("1,5 * 2"), "3");
        assert_eq!(shown("1e6 / 4"), "250,000");
        assert_eq!(shown(".5 + .25"), "0.75");
        assert_eq!(shown("2k * 3"), "6,000");
    }

    #[test]
    fn trailing_equals_or_question_mark() {
        assert_eq!(shown("2+2="), "4");
        assert_eq!(shown("2+2 = ?"), "4");
        assert_eq!(eval_query("2+2 =").unwrap().expression, "2+2");
    }

    #[test]
    fn float_noise_is_hidden() {
        assert_eq!(shown("0.1 + 0.2"), "0.3");
        assert_eq!(shown("1.1 * 3"), "3.3");
        assert_eq!(shown("0.1 + 0.2 - 0.3"), "0");
        assert_eq!(shown("10 - 9.99 - 0.01"), "0");
        assert_eq!(shown("1234567.89 * 100"), "123,456,789");
    }

    #[test]
    fn raw_is_paste_safe() {
        let calc = eval_query("1000 * 1000.5").unwrap();
        assert_eq!((calc.display.as_str(), calc.raw.as_str()), ("1,000,500", "1000500"));
        assert_eq!(eval_query(&format!("{} + 0", calc.raw)).unwrap().raw, calc.raw);
    }

    #[test]
    fn no_answer_is_no_result() {
        for query in
            ["1/0", "sqrt(-4)", "(-1)!", "2 +", "(2 + 3", "2 3", "sin", "0/0", "1/1e309", "1/10^400", "tan(pi/2)"]
        {
            assert!(eval_query(query).is_none(), "{query} has no answer");
        }
    }

    /// Searches that merely contain digits stay searches.
    #[test]
    fn searches_are_not_math() {
        for query in [
            "42", "-5", "pi", "e", "20-05-2026", "2026-08-04", "1.2.3", "192.168.1.1", "1920x1080", "16:9",
            "10:30", "~/Documents/2", "/usr/2", "part-1", "1password", "2048", "hello", "look 2", "mp3", "k",
            "", "2026/08/04", "+84-90-123-4567", "Round 2", "log 2", "1e", "2 e",
        ] {
            assert!(eval_query(query).is_none(), "{query:?} should stay a search");
        }
    }

    #[test]
    fn deep_nesting_stays_within_the_length_cap() {
        let nested = |depth: usize| format!("{}1+1{}", "(".repeat(depth), ")".repeat(depth));
        assert_eq!(eval_query(&nested(98)).unwrap().display, "2");
        assert!(eval_query(&nested(150)).is_none());
        assert!(eval_query(&format!("{}1", "-".repeat(199))).is_some());
    }
}
