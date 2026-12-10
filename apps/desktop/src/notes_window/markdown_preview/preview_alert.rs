//! GitHub-style alerts (`> [!NOTE]`...) in the preview: a bar and a heading (icon and kind) in the
//! alert's colour, then its content.

use cast_notes::{AlertKind, Block};
use gpui::{AnyElement, FontWeight, IntoElement, ParentElement, Styled, div, px, svg};

use super::{PreviewCx, render_block_at};
use crate::notes_window::notes_icons::{alert_color, alert_glyph};

pub(super) fn alert(kind: AlertKind, blocks: &[Block], cx: &PreviewCx, depth: usize) -> AnyElement {
    let theme = &cx.theme;
    let color = alert_color(kind, theme.is_dark);
    let heading = div()
        .flex()
        .items_center()
        .gap(px(6.))
        .text_color(color)
        .font_weight(FontWeight::SEMIBOLD)
        .child(svg().data(alert_glyph(kind)).flex_none().size(px(16.)).text_color(color))
        .child(cx.alert_titles[kind as usize]);
    div()
        .flex()
        .flex_col()
        .gap(px(theme.font_size * 0.5))
        .w_full()
        .py(px(2.))
        .pl(px(12.))
        .border_l_4()
        .border_color(color)
        .child(heading)
        .children(blocks.iter().map(|block| render_block_at(block, cx, depth)))
        .into_any_element()
}
