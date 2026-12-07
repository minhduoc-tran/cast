//! What the notes list shows of a note, as Apple Notes does: its first line
//! as the title, the text after it as a one-line preview, and a date that
//! gets coarser with age ("15:50", "Yesterday", "Monday", "7/12/2026").

use cast_matching::fold;

use crate::local_clock::{LocalTime, local_time_at};
use crate::notes_strings::NotesStrings;

/// The first line with text, trimmed.
pub fn note_title(body: &str) -> Option<&str> {
    body.lines().map(str::trim).find(|line| !line.is_empty())
}

/// The lines after the title, joined: enough to fill the list's one line.
pub fn note_preview(body: &str) -> Option<String> {
    let mut lines = body.lines().map(str::trim).filter(|line| !line.is_empty());
    lines.next()?;
    let rest: Vec<&str> = lines.take(4).collect();
    (!rest.is_empty()).then(|| rest.join(" "))
}

/// Whether the note holds `folded_query` (see `cast_matching::fold`: no
/// case, no Vietnamese marks). An empty query matches every note.
pub fn note_matches(body: &str, folded_query: &str) -> bool {
    folded_query.is_empty() || fold(body).contains(folded_query)
}

/// The list's date for an edit at `unix_seconds`: the time today,
/// yesterday, the weekday within the week, else the date.
pub fn list_date(unix_seconds: i64, now_unix_seconds: i64, strings: &NotesStrings) -> String {
    let (when, now) = (local_time_at(unix_seconds), local_time_at(now_unix_seconds));
    match day_number(&now) - day_number(&when) {
        // A clock set back can date an edit in the future: still "today".
        ..=0 => format!("{:02}:{:02}", when.hour, when.minute),
        1 => strings.yesterday.to_owned(),
        2..=6 => strings.weekdays[when.weekday % 7].to_owned(),
        _ => short_date(&when, strings),
    }
}

/// Above the text: "December 7, 2026 at 15:50", "7 tháng 12, 2026 lúc 15:50".
pub fn full_date(unix_seconds: i64, strings: &NotesStrings) -> String {
    let when = local_time_at(unix_seconds);
    let time = format!("{:02}:{:02}", when.hour, when.minute);
    match strings.months {
        Some(months) => format!("{} {}, {} at {time}", month_name(months, &when), when.day, when.year),
        None => format!("{} tháng {}, {} lúc {time}", when.day, when.month, when.year),
    }
}

fn short_date(when: &LocalTime, strings: &NotesStrings) -> String {
    match strings.months {
        Some(months) => {
            let month: String = month_name(months, when).chars().take(3).collect();
            format!("{month} {}, {}", when.day, when.year)
        }
        None => format!("{}/{}/{}", when.day, when.month, when.year),
    }
}

fn month_name(months: [&'static str; 12], when: &LocalTime) -> &'static str {
    months[(when.month as usize).clamp(1, 12) - 1]
}

/// Days since 1970-01-01 of the calendar date (Howard Hinnant's
/// `days_from_civil`), to count whole days between two local dates.
fn day_number(time: &LocalTime) -> i64 {
    let (month, day) = (i64::from(time.month), i64::from(time.day));
    let year = i64::from(time.year) - i64::from(month <= 2);
    let era = year.div_euclid(400);
    let year_of_era = year - era * 400;
    let day_of_year = (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

#[cfg(test)]
mod tests {
    use cast_config::Language;

    use super::*;

    const DAY: i64 = 24 * 60 * 60;
    /// 2026-06-15 12:00 UTC (the 15th or 16th, by time zone: expected
    /// dates are read back in local time).
    const NOON: i64 = 1_781_524_800;

    #[test]
    fn the_first_line_with_text_is_the_title_and_the_rest_the_preview() {
        let body = "\n  Đi chợ  \n\ntrứng\nsữa\n";
        assert_eq!(note_title(body), Some("Đi chợ"));
        assert_eq!(note_preview(body).as_deref(), Some("trứng sữa"));
        assert_eq!(note_preview("Chỉ có tiêu đề"), None);
        assert_eq!(note_title(" \n "), None);
    }

    #[test]
    fn search_ignores_case_and_vietnamese_marks() {
        assert!(note_matches("Họp với Đức lúc 3h", &fold("duc")));
        assert!(note_matches("anything", ""));
        assert!(!note_matches("Đi chợ", &fold("họp")));
    }

    #[test]
    fn day_numbers_count_from_1970() {
        let date = |year, month, day| LocalTime { year, month, day, weekday: 0, hour: 0, minute: 0, second: 0 };
        assert_eq!(day_number(&date(1970, 1, 1)), 0);
        assert_eq!(day_number(&date(2026, 3, 1)) - day_number(&date(2026, 2, 28)), 1);
        assert_eq!(day_number(&date(2025, 1, 1)) - day_number(&date(2024, 12, 31)), 1);
    }

    #[test]
    fn list_dates_get_coarser_with_age() {
        let strings = NotesStrings::for_language(Language::En);
        assert_eq!(list_date(NOON - DAY, NOON, strings), "Yesterday");
        assert_eq!(list_date(NOON - 3 * DAY, NOON, strings), strings.weekdays[local_time_at(NOON - 3 * DAY).weekday]);
        let month_ago = local_time_at(NOON - 30 * DAY);
        assert_eq!(list_date(NOON - 30 * DAY, NOON, strings), format!("May {}, 2026", month_ago.day));
        let vietnamese = NotesStrings::for_language(Language::Vi);
        assert_eq!(list_date(NOON - 30 * DAY, NOON, vietnamese), format!("{}/5/2026", month_ago.day));
        assert!(list_date(NOON, NOON, strings).contains(':'));
    }

    #[test]
    fn full_dates_read_as_sentences() {
        let when = local_time_at(NOON);
        let time = format!("{:02}:{:02}", when.hour, when.minute);
        let day = when.day;
        assert_eq!(full_date(NOON, NotesStrings::for_language(Language::En)), format!("June {day}, 2026 at {time}"));
        assert_eq!(full_date(NOON, NotesStrings::for_language(Language::Vi)), format!("{day} tháng 6, 2026 lúc {time}"));
    }
}
