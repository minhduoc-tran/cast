//! Dates for the notes list: how long ago a note was edited
//! ("5 minutes ago", "Yesterday", "3 days ago", then a date), the date over
//! the open note.

use crate::local_clock::{LocalTime, local_time_at};
use crate::notes_strings::NotesStrings;

/// How long ago an edit at `unix_seconds` was, in the list's words: minutes
/// and hours within the day, then whole calendar days, then the date.
pub fn relative_age(unix_seconds: i64, now_unix_seconds: i64, strings: &NotesStrings) -> String {
    let elapsed = now_unix_seconds - unix_seconds;
    let (when, now) = (local_time_at(unix_seconds), local_time_at(now_unix_seconds));
    match (elapsed, day_number(&now) - day_number(&when)) {
        // A clock set back can date an edit in the future: still "just now".
        (..60, _) => strings.just_now.to_owned(),
        (60..3600, _) => strings.minutes_ago(elapsed / 60),
        (_, ..=0) => strings.hours_ago(elapsed / 3600),
        (_, 1) => strings.yesterday.to_owned(),
        (_, 2..30) => strings.days_ago(day_number(&now) - day_number(&when)),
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
    fn day_numbers_count_from_1970() {
        let date = |year, month, day| LocalTime { year, month, day, weekday: 0, hour: 0, minute: 0, second: 0 };
        assert_eq!(day_number(&date(1970, 1, 1)), 0);
        assert_eq!(day_number(&date(2026, 3, 1)) - day_number(&date(2026, 2, 28)), 1);
        assert_eq!(day_number(&date(2025, 1, 1)) - day_number(&date(2024, 12, 31)), 1);
    }

    #[test]
    fn ages_get_coarser_with_time() {
        let en = NotesStrings::for_language(Language::En);
        assert_eq!(relative_age(NOON, NOON, en), "just now");
        assert_eq!(relative_age(NOON + 500, NOON, en), "just now");
        assert_eq!(relative_age(NOON - 60, NOON, en), "1 minute ago");
        assert_eq!(relative_age(NOON - 5 * 60, NOON, en), "5 minutes ago");
        // Past the local midnight the same elapsed time reads "Yesterday": the zone decides which.
        let (hour, hours) = (relative_age(NOON - 3600, NOON, en), relative_age(NOON - 2 * 3600, NOON, en));
        assert!(hour == "1 hour ago" || hour == "Yesterday", "{hour}");
        assert!(hours == "2 hours ago" || hours == "Yesterday", "{hours}");
        assert_eq!(relative_age(NOON - DAY, NOON, en), "Yesterday");
        assert_eq!(relative_age(NOON - 3 * DAY, NOON, en), "3 days ago");
        let month_ago = local_time_at(NOON - 30 * DAY);
        assert_eq!(relative_age(NOON - 30 * DAY, NOON, en), format!("May {}, 2026", month_ago.day));
        let vi = NotesStrings::for_language(Language::Vi);
        assert_eq!(relative_age(NOON - 5 * 60, NOON, vi), "5 phút trước");
        assert_eq!(relative_age(NOON - DAY, NOON, vi), "Hôm qua");
        assert_eq!(relative_age(NOON - 30 * DAY, NOON, vi), format!("{}/5/2026", month_ago.day));
    }

    #[test]
    fn full_dates_read_as_sentences() {
        let when = local_time_at(NOON);
        let time = format!("{:02}:{:02}", when.hour, when.minute);
        let day = when.day;
        assert_eq!(full_date(NOON, NotesStrings::for_language(Language::En)), format!("June {day}, 2026 at {time}"));
        let strings = NotesStrings::for_language(Language::Vi);
        assert_eq!(full_date(NOON, strings), format!("{day} tháng 6, 2026 lúc {time}"));
    }
}
