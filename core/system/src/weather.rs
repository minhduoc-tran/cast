//! Weather via Open-Meteo (no API key), fetched with the system curl.

use serde::Deserialize;

use crate::command::run;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeatherKind {
    Clear,
    PartlyCloudy,
    Cloudy,
    Fog,
    Drizzle,
    Rain,
    Snow,
    Thunderstorm,
}

impl WeatherKind {
    /// Standard WMO weather interpretation codes. Unknown codes => Cloudy.
    pub fn from_wmo_code(code: u32) -> Self {
        match code {
            0 => Self::Clear,
            1 | 2 => Self::PartlyCloudy,
            3 => Self::Cloudy,
            45 | 48 => Self::Fog,
            51..=57 => Self::Drizzle,
            61..=67 | 80..=82 => Self::Rain,
            71..=77 | 85 | 86 => Self::Snow,
            95..=99 => Self::Thunderstorm,
            _ => Self::Cloudy,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct WeatherReport {
    pub place: String,
    pub temperature_c: f32,
    pub high_c: f32,
    pub low_c: f32,
    pub humidity_percent: u8,
    pub kind: WeatherKind,
}

/// Percent-encode every byte except RFC 3986 unreserved characters.
pub(crate) fn percent_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len() * 3);
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

#[derive(Deserialize)]
struct GeoResponse {
    #[serde(default)]
    results: Vec<GeoPlace>,
}

#[derive(Deserialize)]
struct GeoPlace {
    name: String,
    latitude: f64,
    longitude: f64,
}

#[derive(Deserialize)]
struct ForecastResponse {
    current: Current,
    daily: Daily,
}

#[derive(Deserialize)]
struct Current {
    temperature_2m: f32,
    relative_humidity_2m: f32,
    weather_code: u32,
}

#[derive(Deserialize)]
struct Daily {
    temperature_2m_max: Vec<f32>,
    temperature_2m_min: Vec<f32>,
}

fn parse_geocoding(json: &str) -> Result<GeoPlace, String> {
    let resp: GeoResponse =
        serde_json::from_str(json).map_err(|e| format!("bad geocoding response: {e}"))?;
    resp.results.into_iter().next().ok_or_else(|| "city not found".to_string())
}

fn parse_forecast(json: &str, place: &str) -> Result<WeatherReport, String> {
    let r: ForecastResponse =
        serde_json::from_str(json).map_err(|e| format!("bad forecast response: {e}"))?;
    let high = *r.daily.temperature_2m_max.first().ok_or("forecast missing daily high")?;
    let low = *r.daily.temperature_2m_min.first().ok_or("forecast missing daily low")?;
    Ok(WeatherReport {
        place: place.to_string(),
        temperature_c: r.current.temperature_2m,
        high_c: high,
        low_c: low,
        humidity_percent: r.current.relative_humidity_2m.round().clamp(0.0, 100.0) as u8,
        kind: WeatherKind::from_wmo_code(r.current.weather_code),
    })
}

fn curl(url: &str) -> Result<String, String> {
    run(
        "/usr/bin/curl",
        &["--silent", "--show-error", "--fail", "--max-time", "8", url],
    )
    .map_err(|e| format!("network error: {e}"))
}

/// Geocode `city`, then fetch current conditions and today's high/low.
pub fn fetch_weather(city: &str) -> Result<WeatherReport, String> {
    let city = city.trim();
    if city.is_empty() {
        return Err("city is empty".into());
    }
    let geo_url = format!(
        "https://geocoding-api.open-meteo.com/v1/search?name={}&count=1&language=en&format=json",
        percent_encode(city)
    );
    let place = parse_geocoding(&curl(&geo_url)?)?;
    let url = format!(
        "https://api.open-meteo.com/v1/forecast?latitude={}&longitude={}&current=temperature_2m,relative_humidity_2m,weather_code&daily=temperature_2m_max,temperature_2m_min&timezone=auto&forecast_days=1",
        place.latitude, place.longitude
    );
    parse_forecast(&curl(&url)?, &place.name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_utf8() {
        assert_eq!(percent_encode("Hồ Chí Minh"), "H%E1%BB%93%20Ch%C3%AD%20Minh");
        assert_eq!(percent_encode("a-b_c.d~e"), "a-b_c.d~e");
    }

    #[test]
    fn wmo_codes() {
        use WeatherKind::*;
        for (c, k) in [(0, Clear), (2, PartlyCloudy), (3, Cloudy), (48, Fog), (55, Drizzle),
            (65, Rain), (81, Rain), (75, Snow), (86, Snow), (96, Thunderstorm), (999, Cloudy)] {
            assert_eq!(WeatherKind::from_wmo_code(c), k, "code {c}");
        }
    }

    #[test]
    fn geocoding_ok_and_empty() {
        let j = r#"{"results":[{"id":1,"name":"Hanoi","latitude":21.0245,"longitude":105.84117,"country":"Vietnam"}],"generationtime_ms":0.5}"#;
        let p = parse_geocoding(j).unwrap();
        assert_eq!(p.name, "Hanoi");
        assert_eq!(parse_geocoding(r#"{"generationtime_ms":0.2}"#).err().as_deref(), Some("city not found"));
        assert!(parse_geocoding("nope").is_err());
    }

    #[test]
    fn forecast_ok() {
        let j = r#"{"latitude":21.0,"longitude":105.8,"current":{"time":"2026-12-05T10:00","interval":900,"temperature_2m":24.3,"relative_humidity_2m":78,"weather_code":3},"daily":{"time":["2026-12-05"],"temperature_2m_max":[26.1],"temperature_2m_min":[19.4]}}"#;
        let r = parse_forecast(j, "Hanoi").unwrap();
        assert_eq!(r, WeatherReport { place: "Hanoi".into(), temperature_c: 24.3, high_c: 26.1,
            low_c: 19.4, humidity_percent: 78, kind: WeatherKind::Cloudy });
    }

    #[test]
    fn forecast_missing_daily() {
        let j = r#"{"current":{"temperature_2m":1.0,"relative_humidity_2m":50,"weather_code":0},"daily":{"temperature_2m_max":[],"temperature_2m_min":[]}}"#;
        assert!(parse_forecast(j, "X").is_err());
    }

    /// Network smoke test: `cargo test -p cast-system -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn live_weather() {
        println!("{:?}", fetch_weather("Hanoi"));
    }
}
