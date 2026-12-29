//! Recognises a copied text that is one color code, so a list can show the color.

/// Longer texts are never a color; most clips stop here.
const MAX_LEN: usize = 64;

/// sRGB red, green, blue and alpha (0–255) of `text`, if a HEX, RGB, HSL or OKLCH code is all it is.
pub fn parse_color_code(text: &str) -> Option<[u8; 4]> {
    let text = text.trim();
    if text.is_empty() || text.len() > MAX_LEN || !text.is_ascii() {
        return None;
    }
    let text = text.to_ascii_lowercase();
    if let Some(digits) = text.strip_prefix('#') {
        // "#123" is more likely an issue than a color; "#333" is a color.
        let is_number = digits.len() < 6 && digits.bytes().all(|b| b.is_ascii_digit());
        let is_one_digit = digits.bytes().all(|b| Some(b) == digits.bytes().next());
        return if is_number && !is_one_digit { None } else { hex(digits) };
    }
    if let Some((kind, body)) = text.strip_suffix(')').and_then(|text| text.split_once('(')) {
        return function(kind, body);
    }
    // Without the "#": not a word ("facade") and not a number (a one-time code).
    let has = |test: fn(&u8) -> bool| text.as_bytes().iter().any(test);
    (text.len() == 6 && has(u8::is_ascii_digit) && has(u8::is_ascii_alphabetic)).then(|| hex(&text)).flatten()
}

fn hex(digits: &str) -> Option<[u8; 4]> {
    if !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let value = u32::from_str_radix(digits, 16).ok()?;
    let nibble = |shift: u32| ((value >> shift) & 0xf) as u8 * 0x11;
    match digits.len() {
        3 => Some([nibble(8), nibble(4), nibble(0), 255]),
        4 => Some([nibble(12), nibble(8), nibble(4), nibble(0)]),
        6 => Some(((value << 8) | 0xff).to_be_bytes()),
        8 => Some(value.to_be_bytes()),
        _ => None,
    }
}

/// `rgb(…)`, `hsl(…)` and `oklch(…)`, with commas or spaces and an optional alpha.
fn function(kind: &str, body: &str) -> Option<[u8; 4]> {
    let parts: Vec<&str> = if body.contains(',') {
        body.split(',').map(str::trim).collect()
    } else {
        let (color, alpha) = body.split_once('/').map_or((body, None), |(color, alpha)| (color, Some(alpha.trim())));
        color.split_whitespace().chain(alpha).collect()
    };
    let (&[a, b, c], alpha) = match parts.as_slice() {
        [color @ .., alpha] if color.len() == 3 => (color.first_chunk()?, unit(alpha, 1.)?),
        color if color.len() == 3 => (color.first_chunk()?, 1.),
        _ => return None,
    };
    let [red, green, blue] = match kind {
        "rgb" | "rgba" => [unit(a, 255.)?, unit(b, 255.)?, unit(c, 255.)?],
        "hsl" | "hsla" if b.ends_with('%') && c.ends_with('%') => hsl(degrees(a)?, unit(b, 1.)?, unit(c, 1.)?),
        // 100% of chroma is 0.4.
        "oklch" => oklch(unit(a, 1.)?, unit(b, 1.)? * if b.ends_with('%') { 0.4 } else { 1. }, degrees(c)?),
        _ => return None,
    };
    Some([red, green, blue, alpha].map(|value| (value.clamp(0., 1.) * 255.).round() as u8))
}

/// A percentage, or a number out of `scale`, as 0–1; `None` outside it.
fn unit(token: &str, scale: f64) -> Option<f64> {
    let value = match token.strip_suffix('%') {
        Some(percent) => percent.parse::<f64>().ok()? / 100.,
        None => token.parse::<f64>().ok()? / scale,
    };
    (0. ..=1.).contains(&value).then_some(value)
}

fn degrees(token: &str) -> Option<f64> {
    let value: f64 = token.strip_suffix("deg").unwrap_or(token).parse().ok()?;
    value.is_finite().then(|| value.rem_euclid(360.))
}

fn hsl(hue: f64, saturation: f64, lightness: f64) -> [f64; 3] {
    let reach = saturation * lightness.min(1. - lightness);
    [0., 8., 4.].map(|offset| {
        let k = (offset + hue / 30.) % 12.;
        lightness - reach * (k - 3.).min(9. - k).clamp(-1., 1.)
    })
}

/// Björn Ottosson's OKLab to sRGB; colors outside sRGB are clipped by the caller.
fn oklch(lightness: f64, chroma: f64, hue: f64) -> [f64; 3] {
    let (y, x) = hue.to_radians().sin_cos();
    let (a, b) = (chroma * x, chroma * y);
    let l = (lightness + 0.3963377774 * a + 0.2158037573 * b).powi(3);
    let m = (lightness - 0.1055613458 * a - 0.0638541728 * b).powi(3);
    let s = (lightness - 0.0894841775 * a - 1.291485548 * b).powi(3);
    [
        4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
        -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
        -0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s,
    ]
    .map(|value| if value <= 0.0031308 { value * 12.92 } else { 1.055 * value.powf(1. / 2.4) - 0.055 })
}

#[cfg(test)]
mod tests {
    use super::parse_color_code;

    #[test]
    fn every_format_color_picker_copies_is_a_color() {
        let turquoise = Some([69, 199, 215, 255]);
        for text in [
            "#45C7D7",
            "45C7D7",
            " #45c7d7\n",
            "rgb(69, 199, 215)",
            "rgb(69 199 215)",
            "hsl(186.575 64.602% 55.686%)",
            "oklch(76.603% 0.11272 206.829)",
        ] {
            assert_eq!(parse_color_code(text), turquoise, "{text}");
        }
        let half_yellow = Some([255, 210, 63, 128]);
        for text in ["#FFD23F80", "rgba(255, 210, 63, 0.502)", "hsl(45.938 100% 62.353% / 0.502)"] {
            assert_eq!(parse_color_code(text), half_yellow, "{text}");
        }
        assert_eq!(parse_color_code("#abc"), Some([0xaa, 0xbb, 0xcc, 255]));
        assert_eq!(parse_color_code("#333"), Some([0x33, 0x33, 0x33, 255]));
        assert_eq!(parse_color_code("hsl(-120deg, 100%, 50%)"), Some([0, 0, 255, 255]));
    }

    #[test]
    fn other_texts_are_not_colors() {
        for text in [
            "", "#", "#12", "#123", "#1234", "#12345", "#xyzxyz", "123456", "facade", "a1b2c3d", "color: #45C7D7", "#fff #000",
            "rgb()", "rgb(1, 2)", "rgb(1,,2)", "rgb(300, 0, 0)", "rgb(1 2 3 4 5)", "print(a, b, c)", "hsl(1, 2, 3)",
            "oklch(nan 0 0)", "màu đỏ", "+fffff", "#+fffff",
        ] {
            assert_eq!(parse_color_code(text), None, "{text}");
        }
    }
}
