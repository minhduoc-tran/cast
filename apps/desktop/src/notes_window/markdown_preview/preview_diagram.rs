//! A ```` ```mermaid ```` block in the preview: the diagram once rendered, else the code.

use gpui::{AnyElement, IntoElement, ObjectFit, ParentElement, Styled, StyledImage, div, img, px, rgb_to_hsla};

use super::PreviewCx;
use super::diagram_cache::DiagramState;
use super::preview_code_block::code_block;

/// The diagram for `source`. While it renders, and when it cannot be drawn, the code stays
/// visible (with the reason under it, in the danger colour). It fits the column's width, keeps
/// its proportions and is never drawn larger than its natural size.
pub(super) fn mermaid_block(source: &str, cx: &PreviewCx) -> AnyElement {
    let theme = &cx.theme;
    match cx.diagrams.get(source) {
        DiagramState::Ready(diagram) => {
            cx.skipped_text();
            div()
                .w_full()
                .flex()
                .justify_center()
                .child(
                    img(diagram.image)
                        .w(px(diagram.width))
                        .max_w_full()
                        .aspect_ratio(diagram.width / diagram.height)
                        .object_fit(ObjectFit::Contain),
                )
                .into_any_element()
        }
        DiagramState::Pending => code_block(None, source, cx),
        DiagramState::Failed(message) => div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(4.))
            .child(code_block(None, source, cx))
            .child(
                div()
                    .text_size(theme.text_small())
                    .text_color(rgb_to_hsla(theme.danger))
                    .child(format!("Mermaid: {message}")),
            )
            .into_any_element(),
    }
}
