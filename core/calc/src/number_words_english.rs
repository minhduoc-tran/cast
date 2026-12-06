//! Whole numbers in English words, US style: "one hundred five" (no "and"),
//! "twenty-one".

pub const DIGITS: [&str; 10] = ["zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine"];
const TEENS: [&str; 10] =
    ["ten", "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen"];
const TENS: [&str; 10] = ["", "", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety"];
/// Answers stay below 1e15 (larger ones are shown in scientific notation).
const SCALES: [&str; 5] = ["", "thousand", "million", "billion", "trillion"];

pub fn integer(n: u64) -> String {
    if n == 0 {
        return DIGITS[0].into();
    }
    let groups: Vec<usize> = std::iter::successors(Some(n), |rest| Some(rest / 1000).filter(|&rest| rest > 0))
        .map(|rest| (rest % 1000) as usize)
        .collect();
    let mut words = Vec::new();
    for (scale, &group) in groups.iter().enumerate().rev() {
        if group == 0 {
            continue;
        }
        words.push(below_thousand(group));
        if let Some(&name) = SCALES.get(scale).filter(|name| !name.is_empty()) {
            words.push(name.into());
        }
    }
    words.join(" ")
}

fn below_thousand(n: usize) -> String {
    let (hundreds, rest) = (n / 100, n % 100);
    let rest = match rest {
        0 => None,
        1..=9 => Some(DIGITS[rest].to_owned()),
        10..=19 => Some(TEENS[rest - 10].to_owned()),
        _ if rest % 10 == 0 => Some(TENS[rest / 10].to_owned()),
        _ => Some(format!("{}-{}", TENS[rest / 10], DIGITS[rest % 10])),
    };
    let hundreds = (hundreds > 0).then(|| format!("{} hundred", DIGITS[hundreds]));
    hundreds.into_iter().chain(rest).collect::<Vec<_>>().join(" ")
}
