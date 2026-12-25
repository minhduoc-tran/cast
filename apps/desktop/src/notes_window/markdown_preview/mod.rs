//! The Markdown preview: maps `cast_notes` blocks to gpui elements. Pure
//! rendering; the note window decides when to show it and what a task click does.

mod diagram_cache;
mod diagram_drag;
mod diagram_lookup;
mod diagram_node_moves;
mod diagram_node_shifts;
mod diagram_render;
mod preview_alert;
mod preview_blocks;
mod preview_code_block;
mod preview_diagram;
mod preview_inline;
mod preview_lists;
mod preview_selection;
mod preview_table;
mod selection_highlights;

use std::cell::Cell;
use std::rc::Rc;

use std::ops::Range;

use cast_notes::Block;
use gpui::{
    AnyElement, App, Div, ElementId, HighlightStyle, IntoElement, ParentElement, SharedString, Styled, StyledText,
    Window, canvas, div, px, rgb_to_hsla,
};

pub(super) use diagram_cache::DiagramPalette;
pub(super) use diagram_drag::{DiagramDrag, DiagramMove};
pub(super) use diagram_lookup::DiagramLookup;
pub(super) use diagram_node_shifts::{mermaid_block_start, node_shifts, with_node_shifts};
pub(super) use preview_selection::PreviewSelection;

use crate::launcher_theme::LauncherTheme;

/// Called with the byte offset of a task's `[ ]` / `[x]` when its checkbox is clicked.
type ToggleTask = Rc<dyn Fn(usize, &mut Window, &mut App)>;
/// Called with a note's id when a link to it (`cast://note/<id>`) is clicked.
type OpenNote = Rc<dyn Fn(i64, &mut Window, &mut App)>;

/// What every block renderer shares: the theme, the task callback and an id source.
pub(super) struct PreviewCx {
    pub theme: LauncherTheme,
    library_dir: std::path::PathBuf,
    /// Where mermaid blocks get their rendered diagrams.
    pub diagrams: DiagramLookup,
    /// The diagram node being dragged, if any.
    pub diagram_drag: Rc<DiagramDrag>,
    on_toggle_task: ToggleTask,
    on_open_note: OpenNote,
    /// The alerts' headings, in `AlertKind::ALL` order.
    pub alert_titles: [&'static str; 5],
    next_id: Cell<usize>,
    selection: Rc<PreviewSelection>,
    /// How selected text is drawn.
    selection_style: HighlightStyle,
}

impl PreviewCx {
    /// A fresh element id (interactive elements need one that is stable per render).
    pub fn fresh_id(&self) -> ElementId {
        let id = self.next_id.get();
        self.next_id.set(id + 1);
        ElementId::from(("md-preview", id))
    }

    pub fn toggle_task(&self) -> ToggleTask {
        self.on_toggle_task.clone()
    }

    pub fn open_note(&self) -> OpenNote {
        self.on_open_note.clone()
    }

    /// `text` styled with `highlights`, selectable: registered with the selection, its selected part drawn so.
    /// `finish` turns the text into its element (say, with clickable links).
    pub fn selectable_text(
        &self,
        text: String,
        highlights: Vec<(Range<usize>, HighlightStyle)>,
        finish: impl FnOnce(StyledText) -> AnyElement,
    ) -> AnyElement {
        let text = SharedString::from(text);
        let styled = StyledText::new(text.clone());
        let (selected, prepainted) = self.selection.register(text, styled.layout().clone());
        let highlights = selection_highlights::with_selection(highlights, selected, self.selection_style);
        let styled = styled.with_highlights(highlights);
        // Prepainted after the text: from then on its layout can be hit-tested. A flex column, not a block: a
        // block lays its text out inline itself, and the text's own layout (the one hit-tested) stays empty.
        let mark = canvas(move |_, _, _| prepainted.set(true), |_, _, _, _| {}).absolute();
        div().relative().flex().flex_col().child(finish(styled)).child(mark).into_any_element()
    }

    /// Holds the place of a text not drawn this time (a diagram's code once the diagram is ready), so the texts after
    /// it keep their index and the selection stays on them.
    pub fn skipped_text(&self) {
        let _ = self.selection.register(SharedString::default(), StyledText::new("").layout().clone());
    }
}

/// The preview of `blocks`. Links open (http, https, mailto only) on click, a link to a note calls `on_open_note`;
/// a task checkbox click calls `on_toggle_task` with its marker offset. Mermaid blocks draw
/// the diagrams `diagrams` has; the caller starts the ones it lacks (`DiagramLookup::render_missing`).
/// Its texts register with `selection`, which the caller's mouse and key handlers drive; a press
/// on a diagram node starts `diagram_drag`, which they drive too.
pub(super) fn render_preview(
    blocks: &[Block],
    library_dir: &std::path::Path,
    theme: &LauncherTheme,
    alert_titles: [&'static str; 5],
    diagrams: DiagramLookup,
    selection: Rc<PreviewSelection>,
    diagram_drag: Rc<DiagramDrag>,
    on_toggle_task: impl Fn(usize, &mut Window, &mut App) + 'static,
    on_open_note: impl Fn(i64, &mut Window, &mut App) + 'static,
) -> Div {
    let on_toggle_task = Rc::new(on_toggle_task);
    let on_open_note = Rc::new(on_open_note);
    let mut selection_bg = rgb_to_hsla(theme.accent);
    selection_bg.alpha = 0.3;
    let selection_style = HighlightStyle { background_color: Some(selection_bg), ..Default::default() };
    selection.begin_render();
    let cx = PreviewCx {
        theme: theme.clone(),
        library_dir: library_dir.to_owned(),
        diagrams,
        diagram_drag,
        on_toggle_task,
        on_open_note,
        alert_titles,
        next_id: Cell::new(0),
        selection,
        selection_style,
    };
    div()
        .flex()
        .flex_col()
        .gap(px(theme.font_size * 0.8))
        .w_full()
        .text_size(theme.text_body())
        .text_color(theme.text_primary)
        .children(blocks.iter().map(|block| render_block(block, &cx)))
}

/// One block as an element; lists and quotes call back into this for their content.
pub(super) fn render_block(block: &Block, cx: &PreviewCx) -> AnyElement {
    render_block_at(block, cx, 0)
}

/// `depth` is how many lists deep the block sits (it picks the bullet).
pub(super) fn render_block_at(block: &Block, cx: &PreviewCx, depth: usize) -> AnyElement {
    match block {
        Block::Heading { level, spans } => preview_blocks::heading(*level, spans, cx),
        Block::Paragraph(spans) => preview_inline::inline_text(spans, cx).into_any_element(),
        Block::List { ordered, items } => preview_lists::list(*ordered, items, cx, depth),
        Block::CodeBlock { .. } if block.mermaid_source().is_some() => {
            preview_diagram::mermaid_block(block.mermaid_source().unwrap_or_default(), cx)
        }
        Block::CodeBlock { info, text } => preview_code_block::code_block(info.as_deref(), text, cx),
        Block::Quote(blocks) => preview_blocks::quote(blocks, cx, depth),
        Block::Alert { kind, blocks } => preview_alert::alert(*kind, blocks, cx, depth),
        Block::Table { aligns, header, rows } => preview_table::table(aligns, header, rows, cx),
        Block::Rule => preview_blocks::rule(&cx.theme),
    }
}
