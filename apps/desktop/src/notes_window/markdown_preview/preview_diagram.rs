//! A ```` ```mermaid ```` block in the preview: the diagram once rendered, else the code. A
//! box-and-arrow diagram's nodes can be dragged (see `diagram_drag`).

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    AnyElement, Bounds, CursorStyle, InteractiveElement, IntoElement, MouseButton, ObjectFit, ParentElement, Styled,
    StyledImage, canvas, div, img, px, relative, rgb_to_hsla,
};

use super::PreviewCx;
use super::diagram_cache::{Diagram, DiagramState};
use super::preview_code_block::code_block;

/// The diagram for `source`. While it renders, and when it cannot be drawn, the code stays
/// visible (with the reason under it, in the danger colour). It fits the column's width, keeps
/// its proportions and is never drawn larger than its natural size.
pub(super) fn mermaid_block(source: &str, cx: &PreviewCx) -> AnyElement {
    let theme = &cx.theme;
    match cx.diagrams.get(source) {
        DiagramState::Ready(diagram) => {
            cx.skipped_text();
            div().w_full().flex().justify_center().child(diagram_frame(source, &diagram, cx)).into_any_element()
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

/// The image, a grab area over each movable node, and the outline of the node being dragged.
fn diagram_frame(source: &str, diagram: &Diagram, cx: &PreviewCx) -> impl IntoElement {
    let picture = img(diagram.image.clone()).size_full().object_fit(ObjectFit::Contain);
    // Just after a drop: the old drawing until the new one is decoded, not a blank.
    let picture = match diagram.previous.clone() {
        Some(previous) => picture.with_loading(move || {
            img(previous.clone()).size_full().object_fit(ObjectFit::Contain).into_any_element()
        }),
        None => picture,
    };
    // Where the image is on screen, for turning a drag in pixels into a move in the diagram.
    let image_bounds = Rc::new(Cell::new(Bounds::default()));
    let record = image_bounds.clone();
    let mut frame = div()
        .relative()
        .w(px(diagram.width))
        .max_w_full()
        .aspect_ratio(diagram.width / diagram.height)
        .child(picture)
        .child(canvas(move |bounds, _, _| record.set(bounds), |_, _, _, _| {}).absolute().size_full());

    let source: Rc<str> = source.into();
    for (id, node_box) in diagram.nodes.iter() {
        let [left, top, width, height] = *node_box;
        let (drag, image_bounds, source, id, node_box) =
            (cx.diagram_drag.clone(), image_bounds.clone(), source.clone(), id.clone(), *node_box);
        let units = diagram.units;
        frame = frame.child(
            div()
                .absolute()
                .left(relative(left))
                .top(relative(top))
                .w(relative(width))
                .h(relative(height))
                .cursor(CursorStyle::OpenHand)
                .on_mouse_down(MouseButton::Left, move |event, window, _| {
                    drag.press(&source, &id, node_box, image_bounds.get(), units, event.position);
                    // Not a text selection, and the focus stays where it is.
                    window.prevent_default();
                }),
        );
    }
    if let Some([left, top, width, height]) = cx.diagram_drag.outline(&source) {
        let mut fill = rgb_to_hsla(cx.theme.accent);
        fill.alpha = 0.18;
        frame = frame.child(
            div()
                .absolute()
                .left(relative(left))
                .top(relative(top))
                .w(relative(width))
                .h(relative(height))
                .rounded(px(4.))
                .border_2()
                .border_color(cx.theme.accent)
                .bg(fill)
                .cursor(CursorStyle::ClosedHand),
        );
    }
    frame
}
