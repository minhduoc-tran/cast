//! Mermaid source to a gpui image: parse, lay out and draw to SVG with `mermaid-rs-renderer`
//! (pure Rust, no browser), then hand the SVG to gpui, which rasterises it in colour.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;

use gpui::{Image, ImageFormat};
use mermaid_rs_renderer::{
    LayoutConfig, Theme, compute_layout, measure_svg_dimensions, parse_mermaid_strict, render_svg,
};

use super::diagram_cache::Diagram;

/// The renderer's palette for the window: its dark theme on a dark window, the modern one on a
/// light one, both drawn without a background so the note's own shows through.
fn palette(dark: bool) -> Theme {
    let mut theme = if dark { Theme::dark() } else { Theme::modern() };
    theme.background = "none".to_string();
    theme
}

/// Renders `source` or says in one line why it cannot. Runs on a background thread. The layout
/// code is third-party, so a panic in it becomes an error instead of taking the app down.
pub(super) fn render_diagram(source: &str, dark: bool) -> Result<Diagram, String> {
    catch_unwind(AssertUnwindSafe(|| draw(source, dark)))
        .unwrap_or_else(|_| Err("the diagram could not be drawn".to_string()))
}

fn draw(source: &str, dark: bool) -> Result<Diagram, String> {
    let theme = palette(dark);
    let layout_config = LayoutConfig::default();
    let parsed = parse_mermaid_strict(source).map_err(|error| one_line(&error.to_string()))?;
    let layout = compute_layout(&parsed.graph, &theme, &layout_config);
    let size = measure_svg_dimensions(&layout, &layout_config, None);
    if !(size.width.is_finite() && size.height.is_finite() && size.width >= 1. && size.height >= 1.) {
        return Err("the diagram is empty".to_string());
    }
    let svg = render_svg(&layout, &theme, &layout_config);
    let image = Arc::new(Image::from_bytes(ImageFormat::Svg, svg.into_bytes()));
    Ok(Diagram { image, width: size.width, height: size.height })
}

/// The error text on a single line (a message can span several).
fn one_line(message: &str) -> String {
    message.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flowchart_renders_with_a_size() {
        let diagram = render_diagram("flowchart TD\n    A[Start] --> B{Decision}\n    B -->|Yes| C[Do it]", true)
            .expect("renders");
        assert!(diagram.width > 20. && diagram.height > 20.);
        assert!(!diagram.image.bytes().is_empty());
        assert!(std::str::from_utf8(diagram.image.bytes()).unwrap().starts_with("<svg"));
    }

    #[test]
    fn a_sequence_diagram_renders_in_the_light_palette() {
        assert!(render_diagram("sequenceDiagram\n    A->>B: hi\n    B-->>A: yo", false).is_ok());
    }

    #[test]
    fn nonsense_is_an_error_on_one_line() {
        let message = render_diagram("this is not a diagram\n\n  at all", false).err().expect("fails");
        assert!(!message.is_empty() && !message.contains('\n'), "{message:?}");
    }

    #[test]
    fn an_empty_diagram_is_an_error() {
        assert!(render_diagram("", false).is_err());
    }
}
