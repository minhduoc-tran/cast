//! Mermaid source to a gpui image: parse, lay out and draw to SVG with `mermaid-rs-renderer`
//! (pure Rust, no browser), then hand the SVG to gpui, which rasterises it in colour.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;

use gpui::{Image, ImageFormat};
use mermaid_rs_renderer::{
    LayoutConfig, Theme, compute_layout, measure_svg_dimensions, parse_mermaid_strict, render_svg,
};

use super::diagram_cache::{Diagram, DiagramPalette};
use super::diagram_node_moves::{has_movable_nodes, move_nodes, node_boxes};
use super::diagram_node_shifts::node_shifts;

/// The renderer's palette for the window: its dark theme on a dark window, the modern one on a
/// light one, both drawn without a background so the note's own shows through. Lines and arrows
/// take the accent colour so they stand out from the boxes.
fn palette(colors: DiagramPalette) -> Theme {
    let mut theme = if colors.dark { Theme::dark() } else { Theme::modern() };
    theme.background = "none".to_string();
    theme.line_color = format!("#{:06x}", colors.line);
    if colors.dark {
        // The dark theme's lifelines and label boxes nearly vanish on a dark window.
        theme.sequence_actor_line = "#9aa0a6".to_string();
        theme.edge_label_background = "#2c2f36".to_string();
    }
    theme
}

/// Renders `source` or says in one line why it cannot. Runs on a background thread. The layout
/// code is third-party, so a panic in it becomes an error instead of taking the app down.
pub(super) fn render_diagram(source: &str, colors: DiagramPalette) -> Result<Diagram, String> {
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
    let svg = render_svg(&layout, &theme, &layout_config);
    let image = Arc::new(Image::from_bytes(ImageFormat::Svg, svg.into_bytes()));
    Ok(Diagram { image, width: size.width, height: size.height, nodes: nodes.into(), units, previous: None })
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
        assert!(std::str::from_utf8(diagram.image.bytes()).unwrap().contains("#4f8cff"));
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
        assert!(!diagram.image.bytes().is_empty());
        assert!(std::str::from_utf8(diagram.image.bytes()).unwrap().starts_with("<svg"));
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
