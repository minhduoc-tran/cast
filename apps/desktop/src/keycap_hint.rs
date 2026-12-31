//! Footer shortcut hints drawn as keycaps, Raycast-style: `[↑][↓] Select`.

use gpui::{Div, FontWeight, Pixels, Rgba, Svg, div, prelude::*, px, svg};

use crate::launcher_theme::LauncherTheme;

pub const KEY_UP: &str = "↑";
pub const KEY_DOWN: &str = "↓";
/// Drawn as an icon: the `↩` character renders as a colour emoji on macOS.
pub const KEY_ENTER: &str = "enter";
const ENTER_ICON_SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M18 5h2v8a3 3 0 0 1-3 3H8.83l2.58 2.59L10 20l-5-5 5-5 1.41 1.41L8.83 14H17a1 1 0 0 0 1-1V5z"/></svg>"#;
pub const KEY_ESCAPE: &str = "esc";

pub fn render_enter_icon(size: Pixels, color: Rgba) -> Svg {
    svg().data(ENTER_ICON_SVG).flex_none().size(size).text_color(color)
}

/// One small rounded key, sized from the theme's small text.
pub fn render_keycap(key: &'static str, theme: &LauncherTheme) -> Div {
    let height = theme.text_small() + px(6.);
    div()
        .flex_none()
        .h(height)
        .min_w(height)
        .px(px(5.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(4.))
        .border_1()
        .border_color(theme.panel_border)
        .bg(theme.badge_bg)
        .text_size(theme.text_tiny() + px(1.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme.text_primary)
        .map(|cap| match key {
            KEY_ENTER => cap.child(render_enter_icon(theme.text_tiny() + px(2.), theme.text_primary)),
            _ => cap.child(key),
        })
}

/// Keycaps followed by what they do.
pub fn render_key_hint(keys: &[&'static str], label: &'static str, theme: &LauncherTheme) -> Div {
    div()
        .flex_none()
        .flex()
        .items_center()
        .gap(px(4.))
        .children(keys.iter().map(|key| render_keycap(key, theme)))
        .child(div().ml(px(2.)).child(label))
}
