//! Evaluates the tokens by recursive descent. From loosest to tightest:
//!
//! - `+ -`, where a percentage on the right is of the left: `200 + 10%` is 220
//! - `* / mod %`
//! - a sign: `-2^2` is -4
//! - implicit multiplication, tighter than `/`: `1/2pi` is 1/(2π)
//! - `^`, right to left: `2^3^2` is 2^9
//! - `!` and `%` after a value
//! - numbers, constants, `(…)`, and functions: `sqrt 16`, `sin(pi/2)`
//!
//! `None` for anything without a real answer: a leftover or missing token,
//! a division by zero, a result that is NaN or infinite.

use crate::expression_tokens::{Func, Token};

/// 170! is the largest factorial an f64 holds.
const MAX_FACTORIAL: f64 = 170.;
/// Trig results this close to 0 are float noise: `sin(pi)` is 0, not 1.2e-16.
const TRIG_NOISE: f64 = 1e-15;
/// A sum this small next to its operands is rounding left over from
/// cancelling: `0.1 + 0.2 - 0.3` is 0, not 5.6e-17.
const CANCEL_NOISE: f64 = 1e-12;

pub fn evaluate(tokens: &[Token]) -> Option<f64> {
    let mut parser = Parser { tokens, pos: 0 };
    let value = parser.sum()?;
    (parser.pos == tokens.len() && value.is_finite()).then_some(value)
}

/// A value, and whether it is a bare percentage (`10%`), which `+`/`-` read
/// as a share of their left side.
#[derive(Clone, Copy)]
struct Term {
    value: f64,
    is_percent: bool,
}

impl Term {
    fn plain(value: f64) -> Self {
        Self { value, is_percent: false }
    }
}

struct Parser<'a> {
    tokens: &'a [Token],
    pos: usize,
}

impl Parser<'_> {
    fn peek(&self) -> Option<Token> {
        self.tokens.get(self.pos).copied()
    }

    fn take(&mut self, token: Token) -> bool {
        let found = self.peek() == Some(token);
        self.pos += usize::from(found);
        found
    }

    fn sum(&mut self) -> Option<f64> {
        let mut total = self.product()?.value;
        loop {
            let sign = match self.peek() {
                Some(Token::Op('+')) => 1.,
                Some(Token::Op('-')) => -1.,
                _ => return Some(total),
            };
            self.pos += 1;
            let term = self.product()?;
            let (left, right) = if term.is_percent { (total, total * term.value) } else { (total, term.value) };
            total = left + sign * right;
            if total.abs() < CANCEL_NOISE * left.abs().max(right.abs()) {
                total = 0.;
            }
        }
    }

    fn product(&mut self) -> Option<Term> {
        let mut term = self.signed()?;
        // A sign binds looser than an implicit product: `-2pi` is -(2π).
        loop {
            let value = match self.peek() {
                Some(Token::Op('*')) => {
                    self.pos += 1;
                    term.value * self.signed()?.value
                }
                Some(Token::Op('/')) => {
                    self.pos += 1;
                    let divisor = self.signed()?.value;
                    (divisor != 0.).then(|| term.value / divisor)?
                }
                // `postfix` leaves a `%` here only when a value follows it.
                Some(Token::Mod | Token::Percent) => {
                    self.pos += 1;
                    let divisor = self.signed()?.value;
                    // Floored, like Google and Python: the sign of the divisor.
                    (divisor != 0.).then(|| term.value - divisor * (term.value / divisor).floor())?
                }
                _ => return Some(term),
            };
            term = Term::plain(value);
        }
    }

    fn signed(&mut self) -> Option<Term> {
        if self.take(Token::Op('-')) {
            let term = self.signed()?;
            return Some(Term { value: -term.value, ..term });
        }
        if self.take(Token::Op('+')) {
            return self.signed();
        }
        self.implicit_product()
    }

    /// `2pi`, `2(3 + 4)`, `3sqrt 9`; never two bare numbers (`2 3`).
    fn implicit_product(&mut self) -> Option<Term> {
        let mut term = self.power()?;
        while matches!(self.peek(), Some(Token::Const(_) | Token::LParen | Token::Func(_))) {
            term = Term::plain(term.value * self.power()?.value);
        }
        Some(term)
    }

    fn power(&mut self) -> Option<Term> {
        let base = self.postfix()?;
        if !self.take(Token::Op('^')) {
            return Some(base);
        }
        let exponent = self.signed()?.value;
        // `10^400` overflows: no answer, rather than `1/10^400` being 0.
        Some(Term::plain(base.value.powf(exponent))).filter(|term| term.value.is_finite())
    }

    fn postfix(&mut self) -> Option<Term> {
        let mut term = Term::plain(self.atom()?);
        loop {
            match self.peek() {
                Some(Token::Factorial) => {
                    self.pos += 1;
                    term = Term::plain(factorial(term.value)?);
                }
                // `17 % 5` is a remainder: leave the `%` to `product`.
                Some(Token::Percent) if !self.value_follows(self.pos + 1) => {
                    self.pos += 1;
                    term = Term { value: term.value / 100., is_percent: true };
                }
                _ => return Some(term),
            }
        }
    }

    fn value_follows(&self, pos: usize) -> bool {
        matches!(
            self.tokens.get(pos),
            Some(Token::Num(_) | Token::Const(_) | Token::Func(_) | Token::LParen)
        )
    }

    fn atom(&mut self) -> Option<f64> {
        let token = self.peek()?;
        self.pos += 1;
        match token {
            Token::Num(value) | Token::Const(value) => Some(value),
            Token::LParen => {
                let value = self.sum()?;
                self.take(Token::RParen).then_some(value)
            }
            // `sin(x)^2` squares the sine; `sqrt 16 + 1` is 5.
            Token::Func(func) => {
                let argument = if self.peek() == Some(Token::LParen) { self.atom()? } else { self.signed()?.value };
                apply(func, argument)
            }
            _ => None,
        }
    }
}

fn apply(func: Func, x: f64) -> Option<f64> {
    let trig = |value: f64| if value.abs() < TRIG_NOISE { 0. } else { value };
    let value = match func {
        Func::Sqrt => (x >= 0.).then(|| x.sqrt())?,
        Func::Cbrt => x.cbrt(),
        Func::Abs => x.abs(),
        Func::Round => x.round(),
        Func::Floor => x.floor(),
        Func::Ceil => x.ceil(),
        Func::Sin => trig(x.sin()),
        Func::Cos => trig(x.cos()),
        // tan(pi/2) has no answer (not 1.6e16).
        Func::Tan => (x.cos().abs() > TRIG_NOISE).then(|| trig(x.tan()))?,
        Func::Asin => x.asin(),
        Func::Acos => x.acos(),
        Func::Atan => x.atan(),
        Func::Log => (x > 0.).then(|| x.log10())?,
        Func::Ln => (x > 0.).then(|| x.ln())?,
        Func::Exp => x.exp(),
    };
    value.is_finite().then_some(value)
}

fn factorial(n: f64) -> Option<f64> {
    if n < 0. || n.fract() != 0. || n > MAX_FACTORIAL {
        return None;
    }
    Some((2..=n as u64).map(|k| k as f64).product())
}
