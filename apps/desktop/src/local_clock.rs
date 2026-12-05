//! The wall-clock time in the user's time zone, via the C library's
//! `localtime_r` (no date crate needed for hours, minutes and the date).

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
}

pub fn local_now() -> LocalTime {
    // SAFETY: `time(NULL)` only reads the clock; `localtime_r` writes into
    // our zeroed `tm` and returns null on failure, which we check.
    unsafe {
        let now = libc::time(std::ptr::null_mut());
        let mut tm: libc::tm = std::mem::zeroed();
        if libc::localtime_r(&now, &mut tm).is_null() {
            return LocalTime { year: 1970, month: 1, day: 1, weekday: 4, hour: 0, minute: 0 };
        }
        LocalTime {
            year: tm.tm_year + 1900,
            month: (tm.tm_mon + 1) as u32,
            day: tm.tm_mday as u32,
            weekday: tm.tm_wday as usize,
            hour: tm.tm_hour as u32,
            minute: tm.tm_min as u32,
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
}
