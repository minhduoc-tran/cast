//! Wall-clock time (now, or any instant) in the user's time zone, via the C
//! library's `localtime_r` (no date crate needed for hours, minutes and the
//! date).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalTime {
    pub year: i32,
    /// 1..=12
    pub month: u32,
    /// 1..=31
    pub day: u32,
    /// 0 = Sunday
    pub weekday: usize,
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
}

pub fn local_now() -> LocalTime {
    // SAFETY: `time(NULL)` only reads the clock.
    local_time_at(unsafe { libc::time(std::ptr::null_mut()) })
}

/// `unix_seconds` (since 1970, UTC) in the user's time zone.
pub fn local_time_at(unix_seconds: i64) -> LocalTime {
    // SAFETY: `localtime_r` writes into our zeroed `tm` and returns null on
    // failure, which we check.
    unsafe {
        let time = unix_seconds as libc::time_t;
        let mut tm: libc::tm = std::mem::zeroed();
        if libc::localtime_r(&time, &mut tm).is_null() {
            return LocalTime { year: 1970, month: 1, day: 1, weekday: 4, hour: 0, minute: 0, second: 0 };
        }
        LocalTime {
            year: tm.tm_year + 1900,
            month: (tm.tm_mon + 1) as u32,
            day: tm.tm_mday as u32,
            weekday: tm.tm_wday as usize,
            hour: tm.tm_hour as u32,
            minute: tm.tm_min as u32,
            second: tm.tm_sec as u32,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fields_are_in_range() {
        let now = local_now();
        assert!(now.year >= 2024);
        assert!((1..=12).contains(&now.month) && (1..=31).contains(&now.day));
        assert!(now.weekday < 7 && now.hour < 24 && now.minute < 60);
    }

    #[test]
    fn a_known_instant_lands_on_its_date() {
        // 2026-06-15 12:00 UTC is the 15th in every time zone (UTC-12..+14).
        let local = local_time_at(1_781_524_800);
        assert_eq!((local.year, local.month, local.day), (2026, 6, 15));
    }
}
