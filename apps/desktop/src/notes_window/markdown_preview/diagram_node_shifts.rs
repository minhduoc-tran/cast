//! Where the user dragged a diagram's nodes, kept in the diagram's own text as one Mermaid comment,
//! `%% cast-layout A=12,-40 B=0,30`: each node's shift from where the automatic layout puts it.
//! Mermaid skips `%%` lines, so the diagram still renders elsewhere, only without the moves.

use std::collections::BTreeMap;

const MARKER: &str = "%% cast-layout";

/// Node id to its (x, y) shift, in the diagram's own units.
pub(in crate::notes_window) type NodeShifts = BTreeMap<String, (f32, f32)>;

/// The shifts written in `source` (a later entry for the same node wins).
pub(in crate::notes_window) fn node_shifts(source: &str) -> NodeShifts {
    source
        .lines()
        .filter_map(|line| line.trim().strip_prefix(MARKER))
        .flat_map(str::split_whitespace)
        .filter_map(parse_entry)
        .collect()
}

/// `id=x,y`; the id may itself hold `=`, the last one splits.
fn parse_entry(entry: &str) -> Option<(String, (f32, f32))> {
    let (id, shift) = entry.rsplit_once('=')?;
    let (x, y) = shift.split_once(',')?;
    let (x, y) = (x.parse::<f32>().ok()?, y.parse::<f32>().ok()?);
    (!id.is_empty() && x.is_finite() && y.is_finite()).then(|| (id.to_string(), (x, y)))
}

/// `source` holding `shifts` in one layout line, at the end (the old line goes); no line when
/// every shift rounds to nothing. A trailing newline stays.
pub(in crate::notes_window) fn with_node_shifts(source: &str, shifts: &NodeShifts) -> String {
    let entries: Vec<String> = shifts
        .iter()
        .map(|(id, (x, y))| (id, x.round() as i64, y.round() as i64))
        .filter(|(_, x, y)| *x != 0 || *y != 0)
        .map(|(id, x, y)| format!("{id}={x},{y}"))
        .collect();
    let mut lines: Vec<String> =
        source.lines().filter(|line| !line.trim().starts_with(MARKER)).map(str::to_string).collect();
    while lines.last().is_some_and(|line| line.trim().is_empty()) {
        lines.pop();
    }
    if !entries.is_empty() {
        lines.push(format!("{MARKER} {}", entries.join(" ")));
    }
    let mut text = lines.join("\n");
    if source.ends_with('\n') {
        text.push('\n');
    }
    text
}

/// Where `source`, the text of a ```` ```mermaid ```` block, starts in `body`: the first copy
/// right under a fence line naming mermaid.
pub(in crate::notes_window) fn mermaid_block_start(body: &str, source: &str) -> Option<usize> {
    if source.is_empty() {
        return None;
    }
    body.match_indices(source).map(|(start, _)| start).find(|&start| {
        let before = body[..start].strip_suffix('\n').unwrap_or("");
        let fence = before.rsplit('\n').next().unwrap_or(before).trim_start();
        (fence.starts_with("```") || fence.starts_with("~~~")) && fence.to_ascii_lowercase().contains("mermaid")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shifts_are_read_from_the_layout_line() {
        let shifts = node_shifts("flowchart LR\n  A-->B\n  %% cast-layout A=12,-40 B=0.5,3 bad x=1\n");
        assert_eq!(shifts.get("A"), Some(&(12., -40.)));
        assert_eq!(shifts.get("B"), Some(&(0.5, 3.)));
        assert_eq!(shifts.len(), 2);
    }

    #[test]
    fn writing_shifts_replaces_the_old_line_and_keeps_the_newline() {
        let source = "flowchart LR\n  A-->B\n%% cast-layout A=1,1\n";
        let mut shifts = node_shifts(source);
        shifts.insert("B".into(), (-7.4, 20.6));
        let text = with_node_shifts(source, &shifts);
        assert_eq!(text, "flowchart LR\n  A-->B\n%% cast-layout A=1,1 B=-7,21\n");
        assert_eq!(node_shifts(&text).len(), 2);
    }

    #[test]
    fn no_shift_left_means_no_line() {
        let shifts = NodeShifts::from([("A".to_string(), (0.2, -0.3))]);
        assert_eq!(with_node_shifts("graph TD\nA-->B\n%% cast-layout A=5,5", &shifts), "graph TD\nA-->B");
    }

    #[test]
    fn the_block_is_found_under_its_mermaid_fence() {
        let source = "graph TD\nA-->B\n";
        let body = format!("```\n{source}```\n\n```mermaid\n{source}```\n");
        let start = mermaid_block_start(&body, source).expect("found");
        assert_eq!(&body[..start], "```\ngraph TD\nA-->B\n```\n\n```mermaid\n");
        assert_eq!(mermaid_block_start("graph TD\nA-->B\n", source), None);
    }
}
