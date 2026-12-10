//! The "/" menu's card under the "/" (or "[["): group headings, then rows of an icon, the entry's name
//! and its keyword; it scrolls when the rows do not fit.

use gpui::{
    Anchor, AnyElement, Bounds, Context, FontWeight, MouseButton, Pixels, Rgba, SharedString, Window, anchored,
    deferred, div, point, prelude::*, px, svg,
};

use cast_notes::QuickInsert;

use super::NotesWindow;
use super::notes_icons::{
    QI_BOLD, QI_BULLET, QI_CODE, QI_DATE, QI_DIVIDER, QI_HEADING1, QI_HEADING2, QI_HEADING3, QI_HEADING4, QI_IMAGE,
    QI_INLINE_CODE, QI_ITALIC, QI_LINK, QI_MERMAID, QI_NUMBERED, QI_QUOTE, QI_STRIKE, QI_TABLE, QI_TODO, alert_color,
    alert_glyph,
};
use super::quick_insert_menu_model::MenuEntry;
use crate::command_icons::DOCUMENT;
use crate::launcher_theme::LauncherTheme;
use crate::notes_strings::NotesStrings;

const POPUP_WIDTH: f32 = 300.;
/// About nine rows; more scroll.
const MAX_LIST_HEIGHT: f32 = 320.;

/// The icon at the left of a catalog entry's row.
fn glyph(entry: QuickInsert) -> &'static [u8] {
    match entry {
        QuickInsert::Heading1 => QI_HEADING1,
        QuickInsert::Heading2 => QI_HEADING2,
        QuickInsert::Heading3 => QI_HEADING3,
        QuickInsert::Heading4 => QI_HEADING4,
        QuickInsert::Bullet => QI_BULLET,
        QuickInsert::Numbered => QI_NUMBERED,
        QuickInsert::Todo => QI_TODO,
        QuickInsert::Code | QuickInsert::CodeIn(_) => QI_CODE,
        QuickInsert::Quote => QI_QUOTE,
        QuickInsert::Divider => QI_DIVIDER,
        QuickInsert::Table => QI_TABLE,
        QuickInsert::Mermaid => QI_MERMAID,
        QuickInsert::Link => QI_LINK,
        QuickInsert::NoteLink => DOCUMENT,
        QuickInsert::Image => QI_IMAGE,
        QuickInsert::Bold => QI_BOLD,
        QuickInsert::Italic => QI_ITALIC,
        QuickInsert::Strike => QI_STRIKE,
        QuickInsert::InlineCode => QI_INLINE_CODE,
        QuickInsert::Date => QI_DATE,
        QuickInsert::Alert(kind) => alert_glyph(kind),
    }
}

/// A row's icon (and its colour), name and the keyword at its right.
fn row_parts(
    entry: &MenuEntry,
    strings: &NotesStrings,
    theme: &LauncherTheme,
) -> (&'static [u8], Rgba, String, String) {
    match entry {
        MenuEntry::Note { title, .. } => (DOCUMENT, theme.text_muted, title.clone(), String::new()),
        MenuEntry::Insert(entry) => {
            let name = match *entry {
                QuickInsert::CodeIn(language) => language.label(),
                QuickInsert::Alert(kind) => strings.alert_titles[kind as usize],
                entry => entry.plain_index().map_or("", |index| strings.quick_insert_names[index]),
            };
            let color = match *entry {
                QuickInsert::Alert(kind) => alert_color(kind, theme.is_dark),
                _ => theme.accent,
            };
            (glyph(*entry), color, name.to_owned(), format!("/{}", entry.keywords()[0]))
        }
    }
}

impl NotesWindow {
    /// The menu under the token (`None` when it is closed, or the text has never been laid out).
    pub(super) fn render_quick_insert(&self, window: &mut Window, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        if !self.quick_insert_visible(window, cx) {
            return None;
        }
        let (menu, open) = (self.quick_insert.menu.as_ref()?, self.open_note.as_ref()?);
        // Under the token's start, so the card stays put while the word after it is typed.
        let start = menu.token.range.start;
        let laid_out: Option<Bounds<Pixels>> =
            open.input.update(cx, |input, cx| input.bounds_at_byte(start, window, cx));
        let below = match laid_out {
            Some(bounds) => {
                let below = point(bounds.origin.x, bounds.origin.y + bounds.size.height + px(4.));
                self.quick_insert.anchor.set(Some((start, below)));
                below
            }
            // The text was edited this frame and is laid out while it paints: draw again
            // right after (else the card waited for the caret's next blink).
            None => {
                if open.input.read(cx).layout_is_stale() {
                    window.request_animation_frame();
                }
                self.quick_insert.anchor.get().filter(|(at, _)| *at == start)?.1
            }
        };
        let (theme, strings) = (&self.theme, self.strings());
        let mut solid: Rgba = theme.panel_bg;
        solid.alpha = 1.;
        let mut children: Vec<AnyElement> = Vec::with_capacity(menu.entries.len() + 4);
        for (index, entry) in menu.entries.iter().enumerate() {
            if index == 0 || entry.heading() != menu.entries[index - 1].heading() {
                children.push(
                    div()
                        .px(px(8.))
                        .pt(px(if index == 0 { 4. } else { 10. }))
                        .pb(px(4.))
                        .text_size(theme.text_small())
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme.text_muted)
                        .child(strings.quick_insert_sections[entry.heading()])
                        .into_any_element(),
                );
            }
            let (icon, icon_color, name, keyword) = row_parts(entry, strings, theme);
            let row = div()
                .id(("quick-insert", index))
                .px(px(8.))
                .py(px(5.))
                .flex()
                .items_center()
                .gap(px(10.))
                .rounded(px(5.))
                .cursor_pointer()
                .when(index == menu.highlight, |row| row.bg(theme.row_selected_bg))
                .hover(|row| row.bg(theme.row_selected_bg))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, window, cx| {
                        this.insert_quick_entry(index, window, cx);
                        cx.stop_propagation();
                    }),
                )
                .child(
                    div()
                        .w(px(26.))
                        .flex_none()
                        .flex()
                        .justify_center()
                        .child(svg().data(icon).flex_none().size(px(16.)).text_color(icon_color)),
                )
                .child(div().flex_1().min_w_0().truncate().child(SharedString::from(name)))
                .child(
                    div()
                        .flex_none()
                        .text_size(theme.text_small())
                        .text_color(theme.text_muted)
                        .child(SharedString::from(keyword)),
                );
            children.push(row.into_any_element());
        }
        let list = div()
            .id("quick-insert-list")
            .max_h(px(MAX_LIST_HEIGHT))
            .overflow_y_scroll()
            .track_scroll(&self.quick_insert.scroll)
            .flex()
            .flex_col()
            .children(children);
        let card = div()
            .w(px(POPUP_WIDTH))
            .p(px(4.))
            .rounded_lg()
            .border_1()
            .border_color(theme.panel_border)
            .bg(solid)
            .shadow_lg()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(list);
        Some(deferred(anchored().anchor(Anchor::TopLeft).position(below).snap_to_window().child(card)).priority(2))
    }
}
