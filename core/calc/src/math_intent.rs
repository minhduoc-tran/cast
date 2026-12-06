//! Was the query meant as arithmetic? It already tokenized (so no unknown
//! words: `look 2`, `part-1`, `1password`, `1920x1080` are out). What is left
//! to rule out is the shape of something else: a date, a version or an IP
//! (`20-05-2026`, `1.2.3`), a path (`/usr/2`), a phone number (`+84-90-…`),
//! a lone number (`42`, `-5`), or a word with a number (`Round 2`, `log 2`).

use crate::expression_tokens::Token;

pub fn looks_like_math(expression: &str, tokens: &[Token]) -> bool {
    !expression.starts_with(['/', '~', '+']) && !is_grouped_number(expression) && has_operation(expression, tokens)
}

/// Three or more runs of digits joined by one same separator, `-`, `/` or
/// `.`: `20-05-2026`, `2026/08/04`, `1.2.3`. Mixed ones are sums: `1.5-0.5`.
fn is_grouped_number(text: &str) -> bool {
    let mut separators = text.chars().filter(|c| !c.is_ascii_digit());
    let Some(separator) = separators.next() else {
        return false;
    };
    if !matches!(separator, '-' | '−' | '/' | '.') || separators.any(|c| c != separator) {
        return false;
    }
    let parts: Vec<&str> = text.split(separator).collect();
    parts.len() >= 3 && parts.iter().all(|part| !part.is_empty())
}

/// Something is computed: an operator, a function, a bracket, `%`, `!`, or
/// a number times pi (`2pi`). A leading sign alone (`-5`) is not.
fn has_operation(expression: &str, tokens: &[Token]) -> bool {
    let body = match tokens {
        [Token::Op('-' | '+'), rest @ ..] => rest,
        _ => tokens,
    };
    // A function word and a number, `Round 2`, reads as a name: math needs
    // brackets there, `round(2.5)` (but `√9` is clearly math).
    if let [Token::Func(_), Token::Num(_)] = body
        && expression.trim_start().starts_with(char::is_alphabetic)
    {
        return false;
    }
    let is_operand = |token: &Token| matches!(token, Token::Num(_) | Token::Const(_));
    body.iter().any(|token| {
        matches!(token, Token::Op(_) | Token::Mod | Token::Func(_) | Token::Percent | Token::Factorial | Token::LParen)
        // `2pi`, but not `1e` or `2 e`.
    }) || body.windows(2).any(|pair| is_operand(&pair[0]) && pair[1] == Token::Const(std::f64::consts::PI))
}
