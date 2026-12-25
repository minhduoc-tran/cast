//! Applies the user's node shifts (`diagram_node_shifts`) to a computed layout: the nodes move,
//! the edges touching a moved node are drawn again as a simple elbow between the two boxes, a
//! subgraph grows to keep its nodes, and the whole drawing is fitted back into its frame.

use std::collections::HashMap;

use mermaid_rs_renderer::layout::{DiagramData, NodeLayout};
use mermaid_rs_renderer::{DiagramKind, EdgeLayout, Layout};

use super::diagram_node_shifts::NodeShifts;

/// Room left around the drawing once it is fitted.
const MARGIN: f32 = 8.;

type Point = (f32, f32);

/// Diagrams whose nodes can be dragged: the box-and-arrow kinds.
pub(super) fn has_movable_nodes(layout: &Layout) -> bool {
    matches!(layout.diagram, DiagramData::Graph { .. })
        && matches!(layout.kind, DiagramKind::Flowchart | DiagramKind::Class | DiagramKind::State | DiagramKind::Er)
}

/// Moves the nodes in `shifts` (unknown ids are skipped); a layout without shifts stays as it is.
pub(super) fn move_nodes(layout: &mut Layout, shifts: &NodeShifts) {
    let moved: HashMap<String, Point> = shifts
        .iter()
        .filter(|(id, (x, y))| (*x != 0. || *y != 0.) && layout.nodes.contains_key(*id))
        .map(|(id, shift)| (id.clone(), *shift))
        .collect();
    if moved.is_empty() || !has_movable_nodes(layout) {
        return;
    }
    let shift_of = |id: &str| moved.get(id).copied().unwrap_or((0., 0.));
    // Each subgraph's padding around its nodes, before they move.
    let paddings: Vec<Option<[f32; 4]>> = layout
        .subgraphs
        .iter()
        .map(|group| {
            let (left, top, right, bottom) = bounds(group.nodes.iter().filter_map(|id| layout.nodes.get(id)))?;
            Some([left - group.x, top - group.y, group.x + group.width - right, group.y + group.height - bottom])
        })
        .collect();

    for (id, node) in layout.nodes.iter_mut() {
        let (dx, dy) = shift_of(id);
        node.x += dx;
        node.y += dy;
    }
    for edge in &mut layout.edges {
        let (from, to) = (shift_of(&edge.from), shift_of(&edge.to));
        if from == (0., 0.) && to == (0., 0.) {
            continue;
        }
        match (layout.nodes.get(&edge.from), layout.nodes.get(&edge.to)) {
            // Both ends moved together (or a loop): the old route still fits, moved along.
            (Some(a), Some(b)) if from != to && edge.from != edge.to => reroute(edge, a, b, from, to),
            _ => translate_edge(edge, from),
        }
    }
    if let DiagramData::Graph { state_notes } = &mut layout.diagram {
        for note in state_notes {
            let (dx, dy) = shift_of(&note.target);
            note.x += dx;
            note.y += dy;
        }
    }
    for (group, padding) in layout.subgraphs.iter_mut().zip(paddings) {
        let Some([pad_left, pad_top, pad_right, pad_bottom]) = padding else { continue };
        if !group.nodes.iter().any(|id| moved.contains_key(id)) {
            continue;
        }
        if let Some((left, top, right, bottom)) = bounds(group.nodes.iter().filter_map(|id| layout.nodes.get(id))) {
            group.x = left - pad_left;
            group.y = top - pad_top;
            group.width = right + pad_right - group.x;
            group.height = bottom + pad_bottom - group.y;
        }
    }
    fit(layout);
}

/// The smallest box holding `nodes`: (left, top, right, bottom).
fn bounds<'a>(nodes: impl Iterator<Item = &'a NodeLayout>) -> Option<(f32, f32, f32, f32)> {
    nodes.fold(None, |acc, node| {
        let (l, t, r, b) = (node.x, node.y, node.x + node.width, node.y + node.height);
        Some(match acc {
            None => (l, t, r, b),
            Some((al, at, ar, ab)) => (al.min(l), at.min(t), ar.max(r), ab.max(b)),
        })
    })
}

fn translate_edge(edge: &mut EdgeLayout, (dx, dy): Point) {
    for point in &mut edge.points {
        *point = (point.0 + dx, point.1 + dy);
    }
    for anchor in [&mut edge.label_anchor, &mut edge.start_label_anchor, &mut edge.end_label_anchor] {
        if let Some((x, y)) = anchor {
            *anchor = Some((*x + dx, *y + dy));
        }
    }
}

/// An elbow from `a` to `b`: out of the sides facing each other, across halfway, then in. The
/// label sits on the middle run; the end labels follow their node.
fn reroute(edge: &mut EdgeLayout, a: &NodeLayout, b: &NodeLayout, from: Point, to: Point) {
    let center = |n: &NodeLayout| (n.x + n.width / 2., n.y + n.height / 2.);
    let ((ax, ay), (bx, by)) = (center(a), center(b));
    let gap_x = (b.x - (a.x + a.width)).max(a.x - (b.x + b.width));
    let gap_y = (b.y - (a.y + a.height)).max(a.y - (b.y + b.height));
    let (points, label) = if gap_x <= 0. && gap_y <= 0. {
        // The boxes overlap: a straight line, mostly under them.
        (vec![(ax, ay), (bx, by)], ((ax + bx) / 2., (ay + by) / 2.))
    } else if gap_y >= gap_x {
        let (start, end) = if by >= ay { (a.y + a.height, b.y) } else { (a.y, b.y + b.height) };
        let middle = (start + end) / 2.;
        (vec![(ax, start), (ax, middle), (bx, middle), (bx, end)], ((ax + bx) / 2., middle))
    } else {
        let (start, end) = if bx >= ax { (a.x + a.width, b.x) } else { (a.x, b.x + b.width) };
        let middle = (start + end) / 2.;
        (vec![(start, ay), (middle, ay), (middle, by), (end, by)], (middle, (ay + by) / 2.))
    };
    edge.points = points;
    edge.label_anchor = edge.label.as_ref().map(|_| label);
    let follow = |anchor: Option<Point>, (dx, dy): Point| anchor.map(|(x, y)| (x + dx, y + dy));
    edge.start_label_anchor = follow(edge.start_label_anchor, from);
    edge.end_label_anchor = follow(edge.end_label_anchor, to);
}

/// Moves everything so the drawing starts `MARGIN` from the top left, and sizes the frame to it.
fn fit(layout: &mut Layout) {
    let mut boxes: Vec<(f32, f32, f32, f32)> = Vec::new();
    boxes.extend(layout.nodes.values().filter(|n| !n.hidden).map(|n| (n.x, n.y, n.x + n.width, n.y + n.height)));
    boxes.extend(layout.subgraphs.iter().map(|g| (g.x, g.y, g.x + g.width, g.y + g.height)));
    for edge in &layout.edges {
        boxes.extend(edge.points.iter().map(|&(x, y)| (x, y, x, y)));
        let labels = [
            (edge.label_anchor, &edge.label),
            (edge.start_label_anchor, &edge.start_label),
            (edge.end_label_anchor, &edge.end_label),
        ];
        for (anchor, text) in labels {
            if let (Some((x, y)), Some(text)) = (anchor, text) {
                let (half_w, half_h) = (text.width / 2. + 4., text.height / 2. + 2.);
                boxes.push((x - half_w, y - half_h, x + half_w, y + half_h));
            }
        }
    }
    if let DiagramData::Graph { state_notes } = &layout.diagram {
        boxes.extend(state_notes.iter().map(|n| (n.x, n.y, n.x + n.width, n.y + n.height)));
    }
    let Some((left, top, right, bottom)) = boxes
        .into_iter()
        .filter(|b| b.0.is_finite() && b.1.is_finite() && b.2.is_finite() && b.3.is_finite())
        .reduce(|a, b| (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3)))
    else {
        return;
    };
    let (dx, dy) = (MARGIN - left, MARGIN - top);
    for node in layout.nodes.values_mut() {
        node.x += dx;
        node.y += dy;
    }
    for group in &mut layout.subgraphs {
        group.x += dx;
        group.y += dy;
    }
    for edge in &mut layout.edges {
        translate_edge(edge, (dx, dy));
    }
    if let DiagramData::Graph { state_notes } = &mut layout.diagram {
        for note in state_notes {
            note.x += dx;
            note.y += dy;
        }
    }
    layout.width = right - left + MARGIN * 2.;
    layout.height = bottom - top + MARGIN * 2.;
}

/// The visible nodes' boxes as fractions of a `width` × `height` frame, for hit areas over the image.
pub(super) fn node_boxes(layout: &Layout, width: f32, height: f32) -> Vec<(String, [f32; 4])> {
    layout
        .nodes
        .iter()
        .filter(|(_, n)| !n.hidden && n.width > 0. && n.height > 0.)
        .map(|(id, n)| (id.clone(), [n.x / width, n.y / height, n.width / width, n.height / height]))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use mermaid_rs_renderer::{LayoutConfig, Theme, compute_layout, parse_mermaid_strict};

    fn layout(source: &str) -> Layout {
        let parsed = parse_mermaid_strict(source).expect("parses");
        compute_layout(&parsed.graph, &Theme::dark(), &LayoutConfig::default())
    }

    #[test]
    fn a_moved_node_takes_its_edges_and_the_frame_along() {
        let mut moved = layout("flowchart TD\n  A[One] --> B[Two]\n  B --> C[Three]");
        let before = moved.clone();
        move_nodes(&mut moved, &NodeShifts::from([("C".to_string(), (150., 400.))]));
        let (a0, c0, c1) = (&before.nodes["A"], &before.nodes["C"], &moved.nodes["C"]);
        let a1 = &moved.nodes["A"];
        // Relative to A, C went 150 right and 400 down.
        assert!(((c1.x - a1.x) - (c0.x - a0.x) - 150.).abs() < 0.01);
        assert!(((c1.y - a1.y) - (c0.y - a0.y) - 400.).abs() < 0.01);
        assert!(moved.width > before.width + 100. && moved.height > before.height + 350.);
        // Mostly below B: B → C now ends on C's top.
        let end = *moved.edges.iter().find(|e| e.to == "C").unwrap().points.last().unwrap();
        assert!((end.0 - (c1.x + c1.width / 2.)).abs() < 0.01 && (end.1 - c1.y).abs() < 0.01);
        // A → B untouched, relative to A.
        let ab = |l: &Layout| l.edges.iter().find(|e| e.to == "B").unwrap().points[0].0 - l.nodes["A"].x;
        assert!((ab(&moved) - ab(&before)).abs() < 0.01);
    }

    #[test]
    fn no_shift_and_unknown_nodes_change_nothing() {
        let mut moved = layout("flowchart LR\n  A --> B");
        let before = moved.clone();
        move_nodes(&mut moved, &NodeShifts::from([("Z".to_string(), (50., 50.)), ("A".to_string(), (0., 0.))]));
        assert_eq!(moved.width, before.width);
        assert_eq!(moved.nodes["A"].x, before.nodes["A"].x);
    }

    #[test]
    fn sequence_diagrams_have_no_movable_nodes() {
        assert!(!has_movable_nodes(&layout("sequenceDiagram\n  A->>B: hi")));
        assert!(has_movable_nodes(&layout("flowchart LR\n  A --> B")));
    }
}
