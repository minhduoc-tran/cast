//! Answers as text: 15 significant digits at most (all an f64 holds
//! reliably, so `1234567.89 * 100` is 123,456,789 and not …88.9999999851),
//! of which up to 10 decimals (enough for `1/100000`, few enough to hide
//! noise like `0.1 + 0.2`). Scientific notation when plain decimals would be
//! unreadably long or lose the digits that matter.

/// From here up, `1e15` reads better than sixteen digits.
const SCIENTIFIC_ABOVE: f64 = 1e15;
/// Below this, ten decimals would round a small value's digits away.
const SCIENTIFIC_BELOW: f64 = 1e-6;
const DECIMALS: usize = 10;
const SIGNIFICANT_DIGITS: usize = 15;

/// For reading: `1,234,567.89`.
pub fn format_display(value: f64) -> String {
    format_number(value, true)
}

/// For pasting and typing back: `1234567.89`.
pub fn format_raw(value: f64) -> String {
    format_number(value, false)
}

fn format_number(value: f64, group: bool) -> String {
    let magnitude = value.abs();
    if magnitude == 0. {
        return "0".into();
    }
    if !(SCIENTIFIC_BELOW..SCIENTIFIC_ABOVE).contains(&magnitude) {
        let text = format!("{value:.DECIMALS$e}");
        let (mantissa, exponent) = text.split_once('e').unwrap_or((&text, "0"));
        return format!("{}e{exponent}", trim_zeros(mantissa));
    }
    let integer_digits = if magnitude < 1. { 0 } else { magnitude.log10().floor() as usize + 1 };
    let decimals = SIGNIFICANT_DIGITS.saturating_sub(integer_digits).min(DECIMALS);
    let text = format!("{value:.decimals$}");
    let text = trim_zeros(&text);
    // A tiny negative rounds to "-0".
    if text == "-0" {
        return "0".into();
    }
    if !group {
        return text.to_owned();
    }
    let (sign, unsigned) = text.strip_prefix('-').map_or(("", text), |rest| ("-", rest));
    let (integer, fraction) = unsigned.split_once('.').map_or((unsigned, None), |(i, f)| (i, Some(f)));
    let fraction = fraction.map(|f| format!(".{f}")).unwrap_or_default();
    format!("{sign}{}{fraction}", group_thousands(integer))
}

/// `1.2500` → `1.25`, `3.000` → `3`.
fn trim_zeros(text: &str) -> &str {
    if text.contains('.') { text.trim_end_matches('0').trim_end_matches('.') } else { text }
}

fn group_thousands(digits: &str) -> String {
    let mut grouped = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    grouped
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grouping_and_trimming() {
        assert_eq!(format_display(1234567.5), "1,234,567.5");
        assert_eq!(format_display(-1000.), "-1,000");
        assert_eq!(format_display(999.), "999");
        assert_eq!(format_raw(1234567.5), "1234567.5");
    }

    #[test]
    fn small_and_large_magnitudes() {
        assert_eq!(format_display(0.00001), "0.00001");
        assert_eq!(format_display(2. / 300000.), "0.0000066667");
        assert_eq!(format_display(1. / 7e9), "1.4285714286e-10");
        assert_eq!(format_display(2f64.powi(100)), "1.2676506002e30");
        assert_eq!(format_display(1e15), "1e15");
    }

    #[test]
    fn big_values_keep_fifteen_significant_digits() {
        assert_eq!(format_display(1234567.89 * 100.), "123,456,789");
        assert_eq!(format_display(1.15 * 100000000.), "115,000,000");
        assert_eq!(format_display(123456789012.345), "123,456,789,012.345");
        assert_eq!(format_display(1e14 / 3.), "33,333,333,333,333.3");
    }

    #[test]
    fn negative_zero_is_zero() {
        assert_eq!(format_display(-0.), "0");
        assert_eq!(format_display(-1e-12), "-1e-12");
    }
}
