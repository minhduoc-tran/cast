//! Headings, code blocks, quotes and rules of the preview.

use cast_notes::{Block, InlineSpan};
use gpui::{AnyElement, FontWeight, IntoElement, ParentElement, Styled, div, px, rgb_to_hsla};

use super::preview_inline::inline_text;
use super::{PreviewCx, render_block_at};
use crate::launcher_theme::LauncherTheme;
use crate::notes_window::code_syntax_colors::code_highlights;
use crate::notes_window::markdown_editor_style::EDITOR_MONO_FONT;

/// A heading's text size as a multiple of the body size (h1 biggest, h6 = body).
pub(super) fn heading_scale(level: u8) -> f32 {
    match level {
        0 | 1 => 1.8,
        2 => 1.5,
        3 => 1.25,
        4 => 1.1,
        _ => 1.0,
    }
}

/// Bold heading; h1 and h2 get a thin rule underneath.
pub(super) fn heading(level: u8, spans: &[InlineSpan], cx: &PreviewCx) -> AnyElement {
    let theme = &cx.theme;
    let mut block = div()
        .w_full()
        .pt(px(theme.font_size * 0.4))
        .text_size(px(theme.font_size * heading_scale(level)))
        .font_weight(FontWeight::BOLD)
        .child(inline_text(spans, cx));
    if level <= 2 {
        block = block.pb(px(6.)).border_b_1().border_color(rgb_to_hsla(theme.panel_border));
    }
    block.into_any_element()
}

/// Monospace text on a tinted rounded panel, coloured for the language `lang` names.
pub(super) fn code_block(lang: Option<&str>, text: &str, cx: &PreviewCx) -> AnyElement {
    let theme = &cx.theme;
    let mut bg = rgb_to_hsla(theme.badge_bg);
    bg.alpha = bg.alpha.max(0.6);
    div()
        .w_full()
        .p(px(10.))
        .rounded(px(6.))
        .bg(bg)
        .font_family(EDITOR_MONO_FONT)
        .text_size(theme.text_small())
        .child({
            let text = text.trim_end_matches('\n');
            let highlights = code_highlights(lang, text, theme.is_dark);
            cx.selectable_text(text.to_string(), highlights, IntoElement::into_any_element)
        })
        .into_any_element()
}

/// Muted content behind an accent bar on the left.
pub(super) fn quote(blocks: &[Block], cx: &PreviewCx, depth: usize) -> AnyElement {
    let theme = &cx.theme;
    div()
        .flex()
        .flex_col()
        .gap(px(theme.font_size * 0.5))
        .w_full()
        .pl(px(12.))
        .border_l_4()
        .border_color(rgb_to_hsla(theme.accent))
        .text_color(theme.text_muted)
        .children(blocks.iter().map(|block| render_block_at(block, cx, depth)))
        .into_any_element()
}

/// A thin horizontal line.
pub(super) fn rule(theme: &LauncherTheme) -> AnyElement {
    div().w_full().h(px(1.)).bg(rgb_to_hsla(theme.panel_border)).into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headings_shrink_with_level_down_to_body_size() {
        let scales: Vec<f32> = (1..=6).map(heading_scale).collect();
        assert!(scales.windows(2).all(|pair| pair[0] >= pair[1]));
        assert_eq!(scales[5], 1.0);
        assert_eq!(heading_scale(0), heading_scale(1));
        assert_eq!(heading_scale(9), 1.0);
    }
}
