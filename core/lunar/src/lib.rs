//! Solar -> Vietnamese lunar calendar conversion.
//!
//! Implements the astronomical method (new moon + sun longitude) popularised by
//! Hồ Ngọc Đức. Month boundaries depend on the time zone, so the UTC offset is
//! an explicit parameter (Vietnam uses UTC+7, which differs from the Chinese
//! calendar's UTC+8 and occasionally shifts Tết by a day).

use std::f64::consts::PI;

/// UTC offset of Vietnam in hours.
pub const VIETNAM_UTC_OFFSET_HOURS: f64 = 7.0;

/// Mean length of a synodic month in days.
const SYNODIC_MONTH: f64 = 29.530588853;
/// Julian day number offset used by the lunation counter `k`.
const LUNATION_EPOCH: f64 = 2415021.076998695;

/// A date in the lunar calendar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LunarDate {
    pub day: u32,
    pub month: u32,
    pub year: i32,
    pub is_leap_month: bool,
}

/// Julian day number of a Gregorian calendar date (noon-based integer day).
fn julian_day(day: i64, month: i64, year: i64) -> i64 {
    let a = (14 - month).div_euclid(12);
    let y = year + 4800 - a;
    let m = month + 12 * a - 3;
    day + (153 * m + 2).div_euclid(5) + 365 * y + y.div_euclid(4) - y.div_euclid(100)
        + y.div_euclid(400)
        - 32045
}

/// Julian day number (local time zone) of the `k`-th new moon after 1900-01-01.
fn new_moon_day(k: i64, utc_offset: f64) -> i64 {
    let k = k as f64;
    let t = k / 1236.85;
    let t2 = t * t;
    let t3 = t2 * t;
    let dr = PI / 180.0;

    let mut jd1 = 2415020.75933 + 29.53058868 * k + 0.0001178 * t2 - 0.000000155 * t3;
    jd1 += 0.00033 * ((166.56 + 132.87 * t - 0.009173 * t2) * dr).sin();

    // Sun's mean anomaly, moon's mean anomaly, moon's argument of latitude.
    let m = 359.2242 + 29.10535608 * k - 0.0000333 * t2 - 0.00000347 * t3;
    let mpr = 306.0253 + 385.81691806 * k + 0.0107306 * t2 + 0.00001236 * t3;
    let f = 21.2964 + 390.67050646 * k - 0.0016528 * t2 - 0.00000239 * t3;

    let mut c1 = (0.1734 - 0.000393 * t) * (m * dr).sin() + 0.0021 * (2.0 * dr * m).sin();
    c1 += -0.4068 * (mpr * dr).sin() + 0.0161 * (dr * 2.0 * mpr).sin();
    c1 -= 0.0004 * (dr * 3.0 * mpr).sin();
    c1 += 0.0104 * (dr * 2.0 * f).sin() - 0.0051 * (dr * (m + mpr)).sin();
    c1 += -0.0074 * (dr * (m - mpr)).sin() + 0.0004 * (dr * (2.0 * f + m)).sin();
    c1 -= 0.0004 * (dr * (2.0 * f - m)).sin() + 0.0006 * (dr * (2.0 * f + mpr)).sin();
    c1 += 0.0010 * (dr * (2.0 * f - mpr)).sin() + 0.0005 * (dr * (2.0 * mpr + m)).sin();

    let delta_t = if t < -11.0 {
        0.001 + 0.000839 * t + 0.0002261 * t2 - 0.00000845 * t3 - 0.000000081 * t * t3
    } else {
        -0.000278 + 0.000265 * t + 0.000262 * t2
    };

    (jd1 + c1 - delta_t + 0.5 + utc_offset / 24.0).floor() as i64
}

/// Sector (0..12, each 30 degrees) of the sun's ecliptic longitude at the
/// given local Julian day. Sector 9 is the winter solstice boundary.
fn sun_longitude_sector(jdn: i64, utc_offset: f64) -> i64 {
    let t = (jdn as f64 - 2451545.5 - utc_offset / 24.0) / 36525.0;
    let t2 = t * t;
    let dr = PI / 180.0;
    let m = 357.52910 + 35999.05030 * t - 0.0001559 * t2 - 0.00000048 * t * t2;
    let l0 = 280.46645 + 36000.76983 * t + 0.0003032 * t2;
    let dl = (1.9146 - 0.004817 * t - 0.000014 * t2) * (dr * m).sin()
        + (0.019993 - 0.000101 * t) * (dr * 2.0 * m).sin()
        + 0.00029 * (dr * 3.0 * m).sin();
    let l = (l0 + dl) * dr;
    let l = l - PI * 2.0 * (l / (PI * 2.0)).floor();
    (l / PI * 6.0).floor() as i64
}

/// Start day of the lunar month containing the winter solstice of `year`
/// (the 11th lunar month of that year).
fn lunar_month_11(year: i64, utc_offset: f64) -> i64 {
    let off = julian_day(31, 12, year) - 2415021;
    let k = (off as f64 / SYNODIC_MONTH).floor() as i64;
    let nm = new_moon_day(k, utc_offset);
    if sun_longitude_sector(nm, utc_offset) >= 9 {
        new_moon_day(k - 1, utc_offset)
    } else {
        nm
    }
}

/// Offset (in months after month 11 starting at `a11`) of the leap month in a
/// 13-month lunar year: the first month containing no major solar term.
fn leap_month_offset(a11: i64, utc_offset: f64) -> i64 {
    let k = ((a11 as f64 - LUNATION_EPOCH) / SYNODIC_MONTH + 0.5).floor() as i64;
    let mut i = 1;
    let mut arc = sun_longitude_sector(new_moon_day(k + i, utc_offset), utc_offset);
    loop {
        let last = arc;
        i += 1;
        arc = sun_longitude_sector(new_moon_day(k + i, utc_offset), utc_offset);
        if arc == last || i >= 14 {
            break;
        }
    }
    i - 1
}

/// Convert a Gregorian date to the lunar calendar.
///
/// `utc_offset_hours`: 7.0 for Vietnam. Inputs are not range-checked; the
/// function is total (never panics) but results are meaningless for
/// impossible dates.
pub fn solar_to_lunar(day: u32, month: u32, year: i32, utc_offset_hours: f64) -> LunarDate {
    let tz = utc_offset_hours;
    let year = i64::from(year);
    let day_number = julian_day(i64::from(day), i64::from(month), year);

    let k = ((day_number as f64 - LUNATION_EPOCH) / SYNODIC_MONTH).floor() as i64;
    let mut month_start = new_moon_day(k + 1, tz);
    if month_start > day_number {
        month_start = new_moon_day(k, tz);
    }

    let mut a11 = lunar_month_11(year, tz);
    let mut b11 = a11;
    let mut lunar_year;
    if a11 >= month_start {
        lunar_year = year;
        a11 = lunar_month_11(year - 1, tz);
    } else {
        lunar_year = year + 1;
        b11 = lunar_month_11(year + 1, tz);
    }

    let lunar_day = day_number - month_start + 1;
    let diff = (month_start - a11).div_euclid(29);
    let mut is_leap = false;
    let mut lunar_month = diff + 11;
    if b11 - a11 > 365 {
        let leap_diff = leap_month_offset(a11, tz);
        if diff >= leap_diff {
            lunar_month = diff + 10;
            is_leap = diff == leap_diff;
        }
    }
    if lunar_month > 12 {
        lunar_month -= 12;
    }
    if lunar_month >= 11 && diff < 4 {
        lunar_year -= 1;
    }

    LunarDate {
        day: lunar_day.clamp(0, i64::from(u32::MAX)) as u32,
        month: lunar_month.clamp(0, i64::from(u32::MAX)) as u32,
        year: lunar_year.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32,
        is_leap_month: is_leap,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lunar(d: u32, m: u32, y: i32) -> LunarDate {
        solar_to_lunar(d, m, y, VIETNAM_UTC_OFFSET_HOURS)
    }

    fn expect(day: u32, month: u32, year: i32, is_leap_month: bool) -> LunarDate {
        LunarDate { day, month, year, is_leap_month }
    }

    #[test]
    fn julian_day_known_values() {
        // J2000.0 noon is JDN 2451545 on 2000-01-01.
        assert_eq!(julian_day(1, 1, 2000), 2451545);
        assert_eq!(julian_day(31, 12, 1899), 2415020);
    }

    #[test]
    fn tet_2024() {
        assert_eq!(lunar(10, 2, 2024), expect(1, 1, 2024, false));
    }

    #[test]
    fn tet_2025() {
        assert_eq!(lunar(29, 1, 2025), expect(1, 1, 2025, false));
    }

    #[test]
    fn tet_2026() {
        assert_eq!(lunar(17, 2, 2026), expect(1, 1, 2026, false));
    }

    #[test]
    fn day_before_tet_2026_is_end_of_month_12() {
        let d = lunar(16, 2, 2026);
        assert_eq!((d.month, d.year, d.is_leap_month), (12, 2025, false));
        assert!(d.day == 29 || d.day == 30, "day was {}", d.day);
    }

    #[test]
    fn day_before_tet_2025() {
        let d = lunar(28, 1, 2025);
        assert_eq!((d.month, d.year), (12, 2024));
    }

    #[test]
    fn leap_month_2023() {
        assert_eq!(lunar(22, 3, 2023), expect(1, 2, 2023, true));
        // Day before the leap month is the end of regular month 2.
        let d = lunar(21, 3, 2023);
        assert_eq!((d.month, d.is_leap_month), (2, false));
    }

    #[test]
    fn mid_autumn_2025() {
        assert_eq!(lunar(6, 10, 2025), expect(15, 8, 2025, false));
    }

    #[test]
    fn new_year_gregorian_belongs_to_previous_lunar_year() {
        let d = lunar(1, 1, 2025);
        assert_eq!((d.month, d.year), (12, 2024));
    }

    #[test]
    fn consecutive_days_advance_or_roll_over() {
        // Walk a full year; day must increase by 1 or reset to 1.
        let mut prev = lunar(1, 1, 2025);
        for (m, days) in [31u32, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
            .iter()
            .enumerate()
        {
            for d in 1..=*days {
                if m == 0 && d == 1 {
                    continue;
                }
                let cur = lunar(d, m as u32 + 1, 2025);
                assert!(
                    cur.day == prev.day + 1 || cur.day == 1,
                    "{d}/{} -> {cur:?} after {prev:?}",
                    m + 1
                );
                assert!((1..=30).contains(&cur.day));
                prev = cur;
            }
        }
    }

    #[test]
    fn invalid_input_does_not_panic() {
        let _ = solar_to_lunar(0, 0, 2025, 7.0);
        let _ = solar_to_lunar(99, 99, -5000, 7.0);
        let _ = solar_to_lunar(1, 1, i32::MAX, 7.0);
    }
}
