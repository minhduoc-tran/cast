//! Mermaid source to SVG: parse, lay out and draw with `mermaid-rs-renderer` (pure Rust, no
//! browser). The app turns the SVG into a picture.

use std::panic::{AssertUnwindSafe, catch_unwind};

use mermaid_rs_renderer::{
    LayoutConfig, Theme, compute_layout, measure_svg_dimensions, parse_mermaid_strict, render_svg,
};

use serde_json::{Value, json};

use crate::diagram_node_moves::{has_movable_nodes, move_nodes, node_boxes};
use crate::diagram_node_shifts::node_shifts;
use crate::{Answer, number, string};

/// What a diagram is drawn for: a dark or light window, and the colour of its lines (0xrrggbb).
#[derive(Debug, Clone, Copy)]
struct DiagramPalette {
    dark: bool,
    line: u32,
}

struct Diagram {
    svg: String,
    width: f32,
    height: f32,
    /// The nodes that can be dragged, as shares of the drawing: left, top, width, height.
    nodes: Vec<(String, [f32; 4])>,
    /// The drawing's size in the layout's own units, which node shifts count in.
    units: (f32, f32),
}

/// `{"source", "dark", "line"}` → the SVG, its size, its draggable nodes and its units.
pub fn diagram(request: &Value) -> Answer {
    let palette = DiagramPalette { dark: request["dark"] == true, line: number(request, "line")? as u32 };
    let diagram = render_diagram(string(request, "source")?.trim(), palette)?;
    let nodes: Vec<_> = diagram.nodes.iter().map(|(id, frame)| json!({ "id": id, "frame": frame })).collect();
    Ok(json!({
        "svg": diagram.svg,
        "size": [diagram.width, diagram.height],
        "nodes": nodes,
        "units": [diagram.units.0, diagram.units.1],
    }))
}

/// The renderer's palette for the window: its dark theme on a dark window, the modern one on a
/// light one, both drawn without a background so the note's own shows through. Lines and arrows
/// take the accent colour so they stand out from the boxes.
fn palette(colors: DiagramPalette) -> Theme {
    let mut theme = if colors.dark { Theme::dark() } else { Theme::modern() };
    theme.background = "none".to_string();
    theme.line_color = format!("#{:06x}", colors.line);
    theme.sequence_actor_line = theme.line_color.clone();
    if colors.dark {
        // The dark theme's label boxes nearly vanish on a dark window.
        theme.edge_label_background = "#2c2f36".to_string();
    }
    theme
}

/// The renderer draws sequence lifelines as hairlines (a fixed 0.5 wide, the only lines that
/// thin), which vanish once scaled down. Redraws them as dashed accent lines, a little fainter
/// than the message arrows so those still read first.
fn bolder_lifelines(svg: String, theme: &Theme) -> String {
    let hairline = format!("stroke=\"{}\" stroke-width=\"0.5\"/>", theme.sequence_actor_line);
    let lifeline = format!(
        "stroke=\"{}\" stroke-width=\"1.5\" stroke-dasharray=\"6 4\" stroke-opacity=\"0.7\"/>",
        theme.sequence_actor_line
    );
    svg.replace(&hairline, &lifeline)
}

/// Renders `source` or says in one line why it cannot. Runs on a background thread. The layout
/// code is third-party, so a panic in it becomes an error instead of taking the app down.
fn render_diagram(source: &str, colors: DiagramPalette) -> Result<Diagram, String> {
    catch_unwind(AssertUnwindSafe(|| draw(source, colors)))
        .unwrap_or_else(|_| Err("the diagram could not be drawn".to_string()))
}

fn draw(source: &str, colors: DiagramPalette) -> Result<Diagram, String> {
    let theme = palette(colors);
    let layout_config = LayoutConfig::default();
    let parsed = parse_mermaid_strict(source).map_err(|error| one_line(&error.to_string()))?;
    let mut layout = compute_layout(&parsed.graph, &theme, &layout_config);
    move_nodes(&mut layout, &node_shifts(source));
    let size = measure_svg_dimensions(&layout, &layout_config, None);
    if !(size.width.is_finite() && size.height.is_finite() && size.width >= 1. && size.height >= 1.) {
        return Err("the diagram is empty".to_string());
    }
    let units = (size.viewbox_width.max(1.), size.viewbox_height.max(1.));
    let nodes = if has_movable_nodes(&layout) { node_boxes(&layout, units.0, units.1) } else { Vec::new() };
    let svg = bolder_lifelines(render_svg(&layout, &theme, &layout_config), &theme);
    Ok(Diagram { svg, width: size.width, height: size.height, nodes, units })
}

/// The error text on a single line (a message can span several).
fn one_line(message: &str) -> String {
    message.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    const DARK: DiagramPalette = DiagramPalette { dark: true, line: 0x4f8cff };
    const LIGHT: DiagramPalette = DiagramPalette { dark: false, line: 0x2563eb };

    #[test]
    fn lines_take_the_accent_colour() {
        let diagram = render_diagram("flowchart LR\n    A --> B", DARK).expect("renders");
        assert!(diagram.svg.contains("#4f8cff"));
        assert_eq!(diagram.nodes.len(), 2);
    }

    #[test]
    fn a_layout_line_moves_a_node() {
        let plain = render_diagram("flowchart LR\n    A --> B", DARK).expect("renders");
        let moved = render_diagram("flowchart LR\n    A --> B\n%% cast-layout B=0,200", DARK).expect("renders");
        assert!(moved.height > plain.height + 150.);
    }

    #[test]
    fn a_flowchart_renders_with_a_size() {
        let diagram = render_diagram("flowchart TD\n    A[Start] --> B{Decision}\n    B -->|Yes| C[Do it]", DARK)
            .expect("renders");
        assert!(diagram.width > 20. && diagram.height > 20.);
        assert!(diagram.svg.starts_with("<svg"));
    }

    #[test]
    fn lifelines_are_dashed_accent_lines() {
        let diagram = render_diagram("sequenceDiagram\n    A->>B: hi", DARK).expect("renders");
        let svg = diagram.svg;
        assert!(!svg.contains("stroke-width=\"0.5\""));
        assert!(svg.contains("stroke=\"#4f8cff\" stroke-width=\"1.5\" stroke-dasharray=\"6 4\""));
    }

    #[test]
    fn a_sequence_diagram_renders_in_the_light_palette() {
        assert!(render_diagram("sequenceDiagram\n    A->>B: hi\n    B-->>A: yo", LIGHT).is_ok());
    }

    #[test]
    fn nonsense_is_an_error_on_one_line() {
        let message = render_diagram("this is not a diagram\n\n  at all", LIGHT).err().expect("fails");
        assert!(!message.is_empty() && !message.contains('\n'), "{message:?}");
    }

    #[test]
    fn an_empty_diagram_is_an_error() {
        assert!(render_diagram("", LIGHT).is_err());
    }
}
