//! Home-screen text per language (kept apart from `ui_strings`, which is
//! long enough already).

use cast_config::Language;
use cast_home::TileId;
use cast_system::WeatherKind;

pub struct HomeStrings {
    pub on: &'static str,
    pub off: &'static str,
    pub unknown: &'static str,
    pub dark: &'static str,
    pub light: &'static str,
    pub lunar: &'static str,
    pub lunar_leap: &'static str,
    pub charging: &'static str,
    pub on_battery: &'static str,
    pub free_of: &'static str,
    pub used_of: &'static str,
    pub press_again: &'static str,
    pub weather_no_city: &'static str,
    pub weather_loading: &'static str,
    pub weather_failed: &'static str,
    pub high: &'static str,
    pub low: &'static str,
    weekdays: [&'static str; 7],
    months: [&'static str; 12],
    titles: [&'static str; 12],
    weather_kinds: [&'static str; 8],
    language: Language,
}

impl HomeStrings {
    pub fn for_language(language: Language) -> &'static Self {
        match language {
            Language::Vi => &VIETNAMESE,
            Language::En => &ENGLISH,
        }
    }

    pub fn title(&self, tile: TileId) -> &'static str {
        let index = TileId::ALL.iter().position(|candidate| *candidate == tile).unwrap_or(0);
        self.titles[index]
    }

    pub fn weather_kind(&self, kind: WeatherKind) -> &'static str {
        self.weather_kinds[kind as usize]
    }

    /// "Thứ Bảy, 5 thg 12" / "Sat, Dec 5". `weekday`: 0 = Sunday.
    pub fn date(&self, weekday: usize, day: u32, month: u32) -> String {
        let weekday = self.weekdays[weekday % 7];
        let month_name = self.months[(month.clamp(1, 12) - 1) as usize];
        match self.language {
            Language::Vi => format!("{weekday}, {day} {month_name}"),
            Language::En => format!("{weekday}, {month_name} {day}"),
        }
    }
}

// Order of `titles` follows `TileId::ALL`; `weather_kinds` follows `WeatherKind`.
const VIETNAMESE: HomeStrings = HomeStrings {
    on: "Bật",
    off: "Tắt",
    unknown: "—",
    dark: "Tối",
    light: "Sáng",
    lunar: "Âm lịch",
    lunar_leap: "Âm lịch (nhuận)",
    charging: "Đang sạc",
    on_battery: "Dùng pin",
    free_of: "trống / ",
    used_of: "đã dùng / ",
    press_again: "Nhấn lần nữa",
    weather_no_city: "Chọn thành phố trong Cài đặt",
    weather_loading: "Đang tải…",
    weather_failed: "Không tải được",
    high: "C",
    low: "T",
    weekdays: ["Chủ Nhật", "Thứ Hai", "Thứ Ba", "Thứ Tư", "Thứ Năm", "Thứ Sáu", "Thứ Bảy"],
    months: ["thg 1", "thg 2", "thg 3", "thg 4", "thg 5", "thg 6", "thg 7", "thg 8", "thg 9", "thg 10", "thg 11", "thg 12"],
    titles: [
        "Đồng hồ", "Bluetooth", "Wi-Fi", "Giao diện", "Giữ thức", "Pin", "Ổ đĩa", "RAM", "Thời tiết", "Khởi động lại",
        "Tắt máy",
        "Khoá máy",
    ],
    weather_kinds: ["Trời quang", "Ít mây", "Nhiều mây", "Sương mù", "Mưa phùn", "Mưa", "Tuyết", "Dông"],
    language: Language::Vi,
};

const ENGLISH: HomeStrings = HomeStrings {
    on: "On",
    off: "Off",
    unknown: "—",
    dark: "Dark",
    light: "Light",
    lunar: "Lunar",
    lunar_leap: "Lunar (leap)",
    charging: "Charging",
    on_battery: "On battery",
    free_of: "free of ",
    used_of: "of ",
    press_again: "Press again",
    weather_no_city: "Set a city in Settings",
    weather_loading: "Loading…",
    weather_failed: "Unavailable",
    high: "H",
    low: "L",
    weekdays: ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"],
    months: ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"],
    titles: [
        "Clock", "Bluetooth", "Wi-Fi", "Theme", "Keep awake", "Battery", "Disk", "RAM", "Weather", "Restart", "Shut down",
        "Lock",
    ],
    weather_kinds: ["Clear", "Partly cloudy", "Cloudy", "Fog", "Drizzle", "Rain", "Snow", "Thunderstorm"],
    language: Language::En,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titles_follow_the_tile_catalog_order() {
        assert_eq!(HomeStrings::for_language(Language::En).title(TileId::Shutdown), "Shut down");
        assert_eq!(HomeStrings::for_language(Language::Vi).title(TileId::Clock), "Đồng hồ");
    }

    #[test]
    fn dates_read_naturally_in_each_language() {
        assert_eq!(HomeStrings::for_language(Language::En).date(6, 5, 12), "Sat, Dec 5");
        assert_eq!(HomeStrings::for_language(Language::Vi).date(0, 25, 10), "Chủ Nhật, 25 thg 10");
    }

    #[test]
    fn weather_kinds_follow_the_enum_order() {
        assert_eq!(HomeStrings::for_language(Language::En).weather_kind(WeatherKind::Thunderstorm), "Thunderstorm");
    }
}
