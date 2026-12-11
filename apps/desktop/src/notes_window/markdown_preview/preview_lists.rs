//! Bulleted, numbered and task lists of the preview.

use std::borrow::Cow;

use cast_notes::{Block, ListItem, TaskMarker};
use gpui::{
    AnyElement, InteractiveElement, IntoElement, MouseButton, ParentElement, StatefulInteractiveElement, Styled, div,
    px, rgb_to_hsla,
};

use super::{PreviewCx, render_block_at};

/// gpui's default line height (φ times the font size), what the item's text lines use.
const TEXT_LINE_HEIGHT: f32 = std::f32::consts::GOLDEN_RATIO;

/// The list's marker for item `index`: a number, or a bullet that changes with `depth`.
pub(super) fn marker_text(ordered: Option<u64>, index: usize, depth: usize) -> String {
    match ordered {
        Some(start) => format!("{}.", start + index as u64),
        None if depth.is_multiple_of(2) => "•".to_string(),
        None => "◦".to_string(),
    }
}

/// One row per item: marker (or checkbox) then the item's blocks.
pub(super) fn list(ordered: Option<u64>, items: &[ListItem], cx: &PreviewCx, depth: usize) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(px(cx.theme.font_size * 0.3))
        .w_full()
        .children(items.iter().enumerate().map(|(index, item)| {
            let lead = match item.task {
                Some(task) => checkbox(task, cx),
                None => div()
                    .w(px(22.))
                    .flex_none()
                    .text_color(cx.theme.text_muted)
                    .child(marker_text(ordered, index, depth))
                    .into_any_element(),
            };
            div().flex().flex_row().items_start().w_full().child(lead).child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .gap(px(cx.theme.font_size * 0.3))
                    .children(item.blocks.iter().map(|block| {
                        let checked = item.task.is_some_and(|task| task.checked);
                        render_block_at(&done_text(block, checked), cx, depth + 1)
                    })),
            )
        }))
        .into_any_element()
}

/// A done task's own text, struck through (its sub-lists keep their own look).
fn done_text(block: &Block, checked: bool) -> Cow<'_, Block> {
    match block {
        Block::Paragraph(spans) if checked => {
            let mut spans = spans.clone();
            spans.iter_mut().for_each(|span| span.style.strike = true);
            Cow::Owned(Block::Paragraph(spans))
        }
        _ => Cow::Borrowed(block),
    }
}

/// A square that is filled with a tick when checked; a click toggles the task. It sits in a box one text
/// line tall, so it is centred on the item's first line.
fn checkbox(task: TaskMarker, cx: &PreviewCx) -> AnyElement {
    let accent = rgb_to_hsla(cx.theme.accent);
    let on_toggle = cx.toggle_task();
    let size = cx.theme.font_size;
    let mut square = div()
        .id(cx.fresh_id())
        .flex()
        .items_center()
        .justify_center()
        .flex_none()
        .size(px(size))
        .rounded(px(3.))
        .border_1()
        .border_color(accent)
        .text_size(px(size - 3.))
        .cursor_pointer()
        .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
        .on_click(move |_, window, app| on_toggle(task.offset, window, app));
    if task.checked {
        square = square.bg(accent).text_color(rgb_to_hsla(cx.theme.panel_bg)).child("✓");
    }
    let line_height = size * TEXT_LINE_HEIGHT;
    div().h(px(line_height)).flex().items_center().flex_none().mr(px(8.)).child(square).into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markers_count_from_the_start_number_and_alternate_bullets() {
        assert_eq!(marker_text(Some(3), 2, 0), "5.");
        assert_eq!(marker_text(None, 0, 0), "•");
        assert_eq!(marker_text(None, 0, 1), "◦");
        assert_eq!(marker_text(None, 0, 2), "•");
    }
}
