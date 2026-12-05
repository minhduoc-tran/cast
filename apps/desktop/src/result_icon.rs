//! App icons: the real icon from the bundle when available, otherwise a
//! coloured rounded square with the name's first letter.

use cast_indexing::AppEntry;
use gpui::{AnyElement, FontWeight, div, img, prelude::*, px, rgb};

use crate::app_icon_cache::AppIconCache;

/// Muted, readable-on-white colours; each app always gets the same one.
const ICON_COLORS: [u32; 8] = [
    0x1e88e5, 0x0a66c2, 0x25a366, 0xe8833a, 0x8e5cd9, 0xd94a6b, 0x2b9bb0, 0x6b7280,
];

/// Expects `icons.preload` to have run for `app` this frame.
pub fn render_app_icon(app: &AppEntry, icons: &AppIconCache, size: f32) -> AnyElement {
    match icons.get(&app.path) {
        Some(icon) => img(icon).flex_none().w(px(size)).h(px(size)).into_any_element(),
        None => render_letter_icon(&app.name, size).into_any_element(),
    }
}

fn render_letter_icon(name: &str, size: f32) -> impl IntoElement {
    let letter = name
        .chars()
        .next()
        .map(|first| first.to_uppercase().to_string())
        .unwrap_or_default();

    div()
        .flex_none()
        .w(px(size))
        .h(px(size))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(size * 0.24))
        .bg(rgb(icon_color_for(name)))
        .text_color(rgb(0xffffff))
        .text_size(px(size * 0.5))
        .font_weight(FontWeight::BOLD)
        .child(letter)
}

/// Stable across runs (unlike `std`'s randomly seeded hasher).
fn icon_color_for(name: &str) -> u32 {
    let hash = name.bytes().fold(0u32, |hash, byte| hash.wrapping_mul(31).wrapping_add(byte as u32));
    ICON_COLORS[hash as usize % ICON_COLORS.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_name_always_gets_same_color() {
        assert_eq!(icon_color_for("Safari"), icon_color_for("Safari"));
    }
}
