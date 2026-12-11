//! The caret's menu card under the "/" (or "[[", "```", or the code word being completed): group
//! headings, then rows of an icon, the entry's name and its keyword; it scrolls when the rows do not fit.

use gpui::{
    Anchor, AnyElement, Bounds, Context, FontWeight, Hsla, MouseButton, Pixels, Rgba, SharedString, Window, anchored,
    deferred, div, point, prelude::*, px, svg,
};

use cast_notes::{CodeTokenKind, CompletionKind, FenceChoice, QuickInsert};

use super::NotesWindow;
use super::code_syntax_colors::code_token_color;
use super::markdown_editor_style::EDITOR_MONO_FONT;
use super::notes_icons::{
    QI_BOLD, QI_BULLET, QI_CODE, QI_DATE, QI_DIVIDER, QI_HEADING1, QI_HEADING2, QI_HEADING3, QI_HEADING4, QI_IMAGE,
    QI_INLINE_CODE, QI_ITALIC, QI_LINK, QI_MERMAID, QI_NUMBERED, QI_QUOTE, QI_STRIKE, QI_TABLE, QI_TODO, alert_color,
    alert_glyph,
};
use super::quick_insert_menu_model::{MenuEntry, starts_group};
use crate::command_icons::DOCUMENT;
use crate::launcher_theme::LauncherTheme;
use crate::notes_strings::NotesStrings;

const POPUP_WIDTH: f32 = 300.;
/// How opaque the card is.
const POPUP_OPACITY: f32 = 0.8;
/// Code completions are short words: a narrower card.
const COMPLETION_WIDTH: f32 = 240.;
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
        QuickInsert::Code | QuickInsert::CodeIn(_) | QuickInsert::CodeFor(_) => QI_CODE,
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

/// What sits at a row's left.
enum RowIcon {
    Svg(&'static [u8], Rgba),
    /// A letter on a tint, for a code completion's kind.
    Badge(&'static str, Hsla),
}

/// The badge letter and colour of a completion's kind.
fn completion_badge(kind: CompletionKind, is_dark: bool) -> RowIcon {
    let (letter, token) = match kind {
        CompletionKind::Keyword => ("k", CodeTokenKind::Keyword),
        CompletionKind::Type => ("T", CodeTokenKind::Type),
        CompletionKind::Constant => ("c", CodeTokenKind::Constant),
        CompletionKind::Builtin => ("ƒ", CodeTokenKind::Function),
        CompletionKind::Framework(_) => ("◆", CodeTokenKind::Tag),
        CompletionKind::Name => ("x", CodeTokenKind::Property),
    };
    RowIcon::Badge(letter, code_token_color(token, is_dark))
}

/// A row's icon, name and the keyword at its right.
fn row_parts(entry: &MenuEntry, strings: &NotesStrings, theme: &LauncherTheme) -> (RowIcon, String, String) {
    match entry {
        MenuEntry::Note { title, .. } => (RowIcon::Svg(DOCUMENT, theme.text_muted), title.clone(), String::new()),
        MenuEntry::Fence(FenceChoice::Plain) => {
            (RowIcon::Svg(QI_CODE, theme.text_muted), strings.plain_text_block.to_owned(), "```".to_owned())
        }
        MenuEntry::Fence(FenceChoice::Language(language)) => {
            (RowIcon::Svg(QI_CODE, theme.accent), language.label().to_owned(), language.tag().to_owned())
        }
        MenuEntry::Fence(FenceChoice::Framework(framework)) => {
            (RowIcon::Svg(QI_CODE, theme.accent), framework.label().to_owned(), framework.info())
        }
        MenuEntry::FenceAttribute(attribute) => {
            let hint = strings.fence_attribute_hints[*attribute as usize];
            (RowIcon::Svg(QI_CODE, theme.accent), attribute.template().0.to_owned(), hint.to_owned())
        }
        MenuEntry::Completion(completion) => {
            let kind = match completion.kind {
                CompletionKind::Keyword => strings.completion_kinds[0],
                CompletionKind::Type => strings.completion_kinds[1],
                CompletionKind::Constant => strings.completion_kinds[2],
                CompletionKind::Builtin => strings.completion_kinds[3],
                CompletionKind::Name => strings.completion_kinds[4],
                CompletionKind::Framework(framework) => framework.label(),
            };
            (completion_badge(completion.kind, theme.is_dark), completion.word.clone(), kind.to_owned())
        }
        MenuEntry::Insert(entry) => {
            let name = match *entry {
                QuickInsert::CodeIn(language) => language.label(),
                QuickInsert::CodeFor(framework) => framework.label(),
                QuickInsert::Alert(kind) => strings.alert_titles[kind as usize],
                entry => entry.plain_index().map_or("", |index| strings.quick_insert_names[index]),
            };
            let color = match *entry {
                QuickInsert::Alert(kind) => alert_color(kind, theme.is_dark),
                _ => theme.accent,
            };
            (RowIcon::Svg(glyph(*entry), color), name.to_owned(), format!("/{}", entry.keywords()[0]))
        }
    }
}

/// A row's icon element.
fn icon_element(icon: RowIcon) -> AnyElement {
    match icon {
        RowIcon::Svg(data, color) => svg().data(data).flex_none().size(px(16.)).text_color(color).into_any_element(),
        RowIcon::Badge(letter, color) => {
            let mut tint = color;
            tint.alpha *= 0.18;
            div()
                .size(px(16.))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(3.))
                .bg(tint)
                .text_color(color)
                .text_size(px(11.))
                .font_family(EDITOR_MONO_FONT)
                .font_weight(FontWeight::BOLD)
                .child(letter)
                .into_any_element()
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
        // Edited this frame: the text is laid out while it paints, and the old layout puts the card
        // in the wrong place.
        let stale = open.input.read(cx).layout_is_stale();
        let laid_out: Option<Bounds<Pixels>> =
            if stale { None } else { open.input.update(cx, |input, cx| input.bounds_at_byte(start, window, cx)) };
        let below = match laid_out {
            Some(bounds) => {
                let below = point(bounds.origin.x, bounds.origin.y + bounds.size.height + px(4.));
                self.quick_insert.anchor.set(Some((start, below)));
                below
            }
            // The text was edited this frame and is laid out while it paints: draw again
            // right after (else the card waited for the caret's next blink).
            None => {
                if stale {
                    window.request_animation_frame();
                }
                self.quick_insert.anchor.get().filter(|(at, _)| *at == start)?.1
            }
        };
        let (theme, strings) = (&self.theme, self.strings());
        // Slightly see-through, like the window's frosted glass: the note shows faintly behind it.
        let mut solid: Rgba = theme.panel_bg;
        solid.alpha = POPUP_OPACITY;
        let mut children: Vec<AnyElement> = Vec::with_capacity(menu.entries.len() + 4);
        for (index, entry) in menu.entries.iter().enumerate() {
            if let Some(heading) = entry.heading().filter(|_| starts_group(&menu.entries, index)) {
                children.push(
                    div()
                        .px(px(8.))
                        .pt(px(if index == 0 { 4. } else { 10. }))
                        .pb(px(4.))
                        .text_size(theme.text_small())
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme.text_muted)
                        .child(strings.quick_insert_sections[heading])
                        .into_any_element(),
                );
            }
            let (icon, name, keyword) = row_parts(entry, strings, theme);
            let code = matches!(entry, MenuEntry::Completion(_) | MenuEntry::FenceAttribute(_));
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
                        .child(icon_element(icon)),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .when(code, |name| name.font_family(EDITOR_MONO_FONT))
                        .child(SharedString::from(name)),
                )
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
        let completing = menu.entries.first().is_some_and(|entry| matches!(entry, MenuEntry::Completion(_)));
        let card = div()
            .w(px(if completing { COMPLETION_WIDTH } else { POPUP_WIDTH }))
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
