//! Tables of the preview: equal-width columns with thin borders.

use cast_notes::{Align, InlineSpan};
use gpui::{AnyElement, Div, FontWeight, IntoElement, ParentElement, Styled, div, px, rgb_to_hsla};

use super::PreviewCx;
use super::preview_inline::inline_text;

type Row = Vec<Vec<InlineSpan>>;

fn cell(spans: &[InlineSpan], align: Align, header: bool, cx: &PreviewCx) -> Div {
    let mut cell = div()
        .flex_1()
        .min_w_0()
        .px(px(8.))
        .py(px(5.))
        .border_1()
        .border_color(rgb_to_hsla(cx.theme.panel_border))
        .child(inline_text(spans, cx));
    cell = match align {
        Align::Center => cell.text_center(),
        Align::Right => cell.text_right(),
        Align::Left | Align::None => cell.text_left(),
    };
    if header {
        cell = cell.font_weight(FontWeight::BOLD).bg(rgb_to_hsla(cx.theme.badge_bg));
    }
    cell
}

fn row(cells: &Row, aligns: &[Align], header: bool, cx: &PreviewCx) -> Div {
    div().flex().flex_row().w_full().children(
        cells.iter().enumerate().map(|(column, spans)| {
            cell(spans, aligns.get(column).copied().unwrap_or(Align::None), header, cx)
        }),
    )
}

/// The header row (bold, tinted) then the body rows.
pub(super) fn table(aligns: &[Align], header: &Row, rows: &[Row], cx: &PreviewCx) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .w_full()
        .child(row(header, aligns, true, cx))
        .children(rows.iter().map(|cells| row(cells, aligns, false, cx)))
        .into_any_element()
}
