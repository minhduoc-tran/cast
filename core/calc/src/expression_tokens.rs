//! Splits an expression into numbers, operators, brackets, constants and
//! function names. Anything else (an unknown word, a stray character) fails
//! the whole query: it was a search, not a sum.
//!
//! Spellings accepted besides the ASCII ones: `×` `·` `÷` `−` `√` `π`, `**`
//! for powers, and `x` / `:` for times / divide when they stand alone
//! between spaces (`3 x 4`, `12 : 4`), so `1920x1080` and `10:30` don't.
//! Numbers: `1,500` (thousands), `1,5` (decimal comma), `.5`, `1e6`, `200k`.

use std::f64::consts;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Token {
    Num(f64),
    Const(f64),
    Func(Func),
    /// One of `+ - * / ^`.
    Op(char),
    /// The word `mod`.
    Mod,
    /// `%`: percent after a number, or modulo between two (the parser decides).
    Percent,
    Factorial,
    LParen,
    RParen,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Func {
    Sqrt,
    Cbrt,
    Abs,
    Round,
    Floor,
    Ceil,
    Sin,
    Cos,
    Tan,
    Asin,
    Acos,
    Atan,
    /// Base 10.
    Log,
    Ln,
    Exp,
}

pub fn tokenize(expression: &str) -> Result<Vec<Token>, ()> {
    let chars: Vec<char> = expression.chars().collect();
    let mut tokens = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let next = chars.get(i + 1).copied();
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        if c.is_ascii_digit() || (c == '.' && next.is_some_and(|n| n.is_ascii_digit())) {
            let (value, end) = scan_number(&chars, i)?;
            tokens.push(Token::Num(value));
            i = end;
            continue;
        }
        if c.is_alphabetic() {
            let end = (i..chars.len()).find(|&j| !chars[j].is_alphabetic()).unwrap_or(chars.len());
            let word: String = chars[i..end].iter().collect::<String>().to_lowercase();
            tokens.push(word_token(&word, stands_alone(&chars, i, end))?);
            i = end;
            continue;
        }
        let token = match c {
            '+' => Token::Op('+'),
            '-' | '−' | '–' => Token::Op('-'),
            '*' if next == Some('*') => {
                i += 1;
                Token::Op('^')
            }
            '*' | '×' | '·' | '∙' => Token::Op('*'),
            '/' | '÷' => Token::Op('/'),
            ':' if stands_alone(&chars, i, i + 1) => Token::Op('/'),
            '^' => Token::Op('^'),
            '%' => Token::Percent,
            '!' => Token::Factorial,
            '(' | '[' => Token::LParen,
            ')' | ']' => Token::RParen,
            '√' => Token::Func(Func::Sqrt),
            _ => return Err(()),
        };
        tokens.push(token);
        i += 1;
    }
    Ok(tokens)
}

/// Spaces (or the ends) on both sides of `chars[start..end]`.
fn stands_alone(chars: &[char], start: usize, end: usize) -> bool {
    let before = start == 0 || chars[start - 1].is_whitespace();
    let after = chars.get(end).is_none_or(|c| c.is_whitespace());
    before && after
}

fn word_token(word: &str, stands_alone: bool) -> Result<Token, ()> {
    Ok(match word {
        "pi" | "π" => Token::Const(consts::PI),
        "e" => Token::Const(consts::E),
        "x" if stands_alone => Token::Op('*'),
        "mod" => Token::Mod,
        "sqrt" => Token::Func(Func::Sqrt),
        "cbrt" => Token::Func(Func::Cbrt),
        "abs" => Token::Func(Func::Abs),
        "round" => Token::Func(Func::Round),
        "floor" => Token::Func(Func::Floor),
        "ceil" => Token::Func(Func::Ceil),
        "sin" => Token::Func(Func::Sin),
        "cos" => Token::Func(Func::Cos),
        "tan" => Token::Func(Func::Tan),
        "asin" => Token::Func(Func::Asin),
        "acos" => Token::Func(Func::Acos),
        "atan" => Token::Func(Func::Atan),
        "log" => Token::Func(Func::Log),
        "ln" => Token::Func(Func::Ln),
        "exp" => Token::Func(Func::Exp),
        _ => return Err(()),
    })
}

/// A number starting at `start`; returns it and the index after it.
fn scan_number(chars: &[char], start: usize) -> Result<(f64, usize), ()> {
    let digit_at = |j: usize| chars.get(j).is_some_and(|c| c.is_ascii_digit());
    let mut text = String::new();
    let mut i = start;
    let mut has_point = false;
    while i < chars.len() {
        let c = chars[i];
        if c.is_ascii_digit() {
            text.push(c);
        } else if c == '.' && !has_point && digit_at(i + 1) {
            text.push('.');
            has_point = true;
        } else if c == ',' && !has_point && is_thousands_comma(chars, i) {
            // `1,500`: skip the separator.
        } else if c == ',' && !has_point && digit_at(i + 1) {
            // `1,5`: a decimal comma.
            text.push('.');
            has_point = true;
        } else {
            break;
        }
        i += 1;
    }
    // Exponent: `1e6`, `2.5e-3` (but `2e` alone is 2 × e).
    if matches!(chars.get(i), Some('e' | 'E')) {
        let sign = usize::from(matches!(chars.get(i + 1), Some('+' | '-')));
        if digit_at(i + 1 + sign) {
            text.push('e');
            text.extend(&chars[i + 1..i + 1 + sign]);
            i += 1 + sign;
            while digit_at(i) {
                text.push(chars[i]);
                i += 1;
            }
        }
    }
    // `1e309` parses as infinity.
    let mut value: f64 = text.parse().ok().filter(|value: &f64| value.is_finite()).ok_or(())?;
    // `200k`: thousands (but not `2kg`).
    if matches!(chars.get(i), Some('k' | 'K')) && !chars.get(i + 1).is_some_and(|c| c.is_alphanumeric()) {
        value *= 1000.;
        i += 1;
    }
    Ok((value, i))
}

/// A comma followed by exactly three digits: `1,500`, `1,000,000`.
fn is_thousands_comma(chars: &[char], comma: usize) -> bool {
    let digit_at = |j: usize| chars.get(j).is_some_and(|c| c.is_ascii_digit());
    (1..=3).all(|k| digit_at(comma + k)) && !digit_at(comma + 4)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_in_their_spellings() {
        let num = |text: &str| match tokenize(text).unwrap()[..] {
            [Token::Num(value)] => value,
            ref other => panic!("{text}: {other:?}"),
        };
        assert_eq!(num("1,000,000"), 1e6);
        assert_eq!(num("1,5"), 1.5);
        assert_eq!(num("1,2345"), 1.2345);
        assert_eq!(num(".5"), 0.5);
        assert_eq!(num("2.5e-3"), 0.0025);
        assert_eq!(num("200k"), 200_000.);
    }

    #[test]
    fn standalone_aliases_only() {
        assert_eq!(tokenize("3 x 4").unwrap()[1], Token::Op('*'));
        assert!(tokenize("3x4").is_err());
        assert!(tokenize("10:30").is_err());
        assert!(tokenize("2kg").is_err());
    }

    #[test]
    fn two_e_is_two_times_e() {
        assert_eq!(tokenize("2e").unwrap(), [Token::Num(2.), Token::Const(consts::E)]);
    }
}
