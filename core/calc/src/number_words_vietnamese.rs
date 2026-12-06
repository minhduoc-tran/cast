//! Whole numbers in Vietnamese words, the way they are written on a bank
//! cheque:
//! - "mười lăm", "hai mươi mốt", "hai mươi lăm"
//! - "một trăm linh năm": `linh` when the tens are zero
//! - "một triệu không trăm linh năm nghìn": a group after the first is read
//!   in full, hundreds included; all-zero groups are skipped
//! - groups: nghìn, triệu, tỷ, nghìn tỷ

pub const DIGITS: [&str; 10] = ["không", "một", "hai", "ba", "bốn", "năm", "sáu", "bảy", "tám", "chín"];
/// Answers stay below 1e15 (larger ones are shown in scientific notation).
const SCALES: [&str; 5] = ["", "nghìn", "triệu", "tỷ", "nghìn tỷ"];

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
        // The leading group is read as it is ("năm", not "không trăm linh năm").
        let is_leading = scale == groups.len() - 1;
        words.push(below_thousand(group, !is_leading));
        if let Some(&name) = SCALES.get(scale).filter(|name| !name.is_empty()) {
            words.push(name.into());
        }
    }
    words.join(" ")
}

/// `full`: say the hundreds even when zero ("không trăm").
fn below_thousand(n: usize, full: bool) -> String {
    let (hundreds, tens, units) = (n / 100, n / 10 % 10, n % 10);
    let mut words = Vec::new();
    let says_hundreds = full || hundreds > 0;
    if says_hundreds {
        words.extend([DIGITS[hundreds], "trăm"]);
    }
    match tens {
        0 if units > 0 && says_hundreds => words.extend(["linh", DIGITS[units]]),
        0 if units > 0 => words.push(DIGITS[units]),
        0 => {}
        1 => words.push("mười"),
        _ => words.extend([DIGITS[tens], "mươi"]),
    }
    if tens > 0 {
        match units {
            0 => {}
            1 if tens > 1 => words.push("mốt"),
            5 => words.push("lăm"),
            _ => words.push(DIGITS[units]),
        }
    }
    words.join(" ")
}
