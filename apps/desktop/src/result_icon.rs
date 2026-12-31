//! Result icons. Apps: the real icon from the bundle when available,
//! otherwise a coloured rounded square with the name's first letter. Files
//! and folders: Finder's icon for their type, or a plain glyph. Commands:
//! their glyph on a coloured rounded square; the calculator's too.

use cast_commands::CommandId;
use cast_engine::SearchHit;
use cast_indexing::AppEntry;
use gpui::{AnyElement, FontWeight, div, img, prelude::*, px, rgb, rgba, svg};

use crate::app_icon_cache::AppIconCache;
use crate::command_icons::{
    CALCULATOR, CALCULATOR_COLOR, CLIPBOARD, DOCUMENT, FILE_COLOR, FOLDER, GLOBE, TEXT_COLOR, WEB_COLOR, command_icon,
    scope_icon,
};

/// Corner radius of the drawn (non-bundle) icons, relative to their size.
const ICON_CORNER_RATIO: f32 = 0.24;
/// A command glyph fills this much of its square.
const GLYPH_RATIO: f32 = 0.58;

pub fn render_hit_icon(hit: &SearchHit, icons: &AppIconCache, size: f32) -> AnyElement {
    match hit {
        SearchHit::InstallPlugin(_) => match icons.get(hit, size) {
            Some(icon) => img(icon).flex_none().size(px(size)).into_any_element(),
            None => div().flex_none().size(px(size)).into_any_element(),
        },
        SearchHit::Update(_) => match icons.get(hit, size) {
            Some(icon) => img(icon).flex_none().size(px(size)).into_any_element(),
            None if icons.is_loading(hit) => div().flex_none().size(px(size)).into_any_element(),
            None => render_command_icon(CommandId::CheckForUpdates, size).into_any_element(),
        },
        SearchHit::Plugin(cmd) => render_app_icon(hit, &cmd.app, icons, size),
        SearchHit::App(app) => render_app_icon(hit, app, icons, size),
        SearchHit::Command(command) => render_command_icon(*command, size).into_any_element(),
        SearchHit::Calculation(_) => render_glyph_icon(CALCULATOR, CALCULATOR_COLOR, size).into_any_element(),
        SearchHit::OpenUrl(_) | SearchHit::WebSearch(_) => render_glyph_icon(GLOBE, WEB_COLOR, size).into_any_element(),
        SearchHit::Text(text) => render_text_icon(text, TEXT_COLOR, size),
        SearchHit::Scope(scope) => {
            let (glyph, color) = scope_icon(*scope);
            render_glyph_icon(glyph, color, size).into_any_element()
        }
        SearchHit::File(file) => match icons.get(hit, size) {
            Some(icon) => img(icon).flex_none().size(px(size)).into_any_element(),
            None if icons.is_loading(hit) => div().flex_none().size(px(size)).into_any_element(),
            None => render_glyph_icon(if file.is_folder { FOLDER } else { DOCUMENT }, FILE_COLOR, size).into_any_element(),
        },
    }
}

fn render_command_icon(command: CommandId, size: f32) -> impl IntoElement {
    let (glyph, color) = command_icon(command);
    render_glyph_icon(glyph, color, size)
}

/// A white line glyph on a rounded square of `color` (the shape of an app icon).
pub fn render_glyph_icon(glyph: &'static [u8], color: u32, size: f32) -> impl IntoElement {
    let glyph_size = (size * GLYPH_RATIO).round();
    div()
        .flex_none()
        .size(px(size))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(size * ICON_CORNER_RATIO))
        .bg(rgb(color))
        .child(svg().data(glyph).size(px(glyph_size)).text_color(rgb(0xffffff)))
}

/// A copied text's icon: the color itself for a color code, else the clipboard glyph on `glyph_color`.
pub fn render_text_icon(text: &str, glyph_color: u32, size: f32) -> AnyElement {
    match cast_clipboard::parse_color_code(text) {
        Some(color) => render_color_icon(color, size).into_any_element(),
        None => render_glyph_icon(CLIPBOARD, glyph_color, size).into_any_element(),
    }
}

/// `color` on a rounded square; a see-through one over a light and a dark half.
fn render_color_icon(color: [u8; 4], size: f32) -> impl IntoElement {
    let radius = px(size * ICON_CORNER_RATIO);
    let layer = || div().absolute().top_0().left_0().size_full().rounded(radius);
    div()
        .relative()
        .flex_none()
        .size(px(size))
        .rounded(radius)
        .when(color[3] < 255, |icon| {
            let dark_half = div().absolute().top_0().right_0().h_full().w(px(size / 2.)).rounded_r(radius).bg(rgb(0x9a9aa2));
            icon.bg(rgb(0xffffff)).child(dark_half)
        })
        // The hairline keeps a color close to the card's own visible.
        .child(layer().bg(rgba(u32::from_be_bytes(color))).border_1().border_color(rgba(0x80808066)))
}

/// An image thumbnail with the same rounded corners as the drawn icons.
pub fn render_thumbnail_icon(image: std::sync::Arc<gpui::RenderImage>, size: f32) -> impl IntoElement {
    img(image)
        .flex_none()
        .size(px(size))
        .rounded(px(size * ICON_CORNER_RATIO))
        .object_fit(gpui::ObjectFit::Cover)
}

/// Muted, readable-on-white colours; each app always gets the same one.
const ICON_COLORS: [u32; 8] = [
    0x1e88e5, 0x0a66c2, 0x25a366, 0xe8833a, 0x8e5cd9, 0xd94a6b, 0x2b9bb0, 0x6b7280,
];

/// The bundle's icon; its place kept empty while it loads; a letter tile
/// when it has none.
fn render_app_icon(hit: &SearchHit, app: &AppEntry, icons: &AppIconCache, size: f32) -> AnyElement {
    match icons.get(hit, size) {
        Some(icon) => img(icon).flex_none().w(px(size)).h(px(size)).into_any_element(),
        None if icons.is_loading(hit) => div().flex_none().size(px(size)).into_any_element(),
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
        .rounded(px(size * ICON_CORNER_RATIO))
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
