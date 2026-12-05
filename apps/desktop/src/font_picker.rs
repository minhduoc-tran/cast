//! Settings → Appearance → Font: a select showing the current font, which
//! opens a popover with a filter field and every installed font family, each
//! row drawn in its own font. Rows come from a virtualised `uniform_list`, so
//! only the visible fonts are ever loaded. State and row rendering live in
//! `launcher_view::font_picker_actions`.

use gpui::{
    Anchor, App, ClickEvent, Context, Entity, FontWeight, MouseButton, SharedString, Window, anchored, deferred, div,
    prelude::*, px, rgb_to_hsla, uniform_list,
};
use gpui_ce_elements::editable_text::{EditableTextState, text_input};

use crate::launcher_theme::LauncherTheme;
use crate::launcher_view::LauncherView;
use crate::ui_strings::UiStrings;

/// The entry meaning "no override": the system UI font.
pub const SYSTEM_FONT: &str = "system-ui";
/// macOS's name for the system UI font, to draw the `system-ui` row in it.
const SYSTEM_FONT_FAMILY: &str = ".SystemUIFont";
pub const FONT_ROW_HEIGHT: f32 = 28.;
const POPOVER_WIDTH: f32 = 320.;
const LIST_HEIGHT: f32 = 224.;

/// Font families GPUI can resolve, without macOS's hidden `.`-prefixed
/// ones, sorted and de-duplicated case-insensitively.
pub fn installed_font_families(cx: &App) -> Vec<SharedString> {
    let mut names: Vec<String> = cx
        .text_system()
        .all_font_names()
        .into_iter()
        .filter(|name| !name.starts_with('.') && !name.trim().is_empty())
        .collect();
    names.sort_by_key(|name| name.to_lowercase());
    names.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
    names.into_iter().map(SharedString::from).collect()
}

/// `system-ui` first, then every family containing `query` (any case).
pub fn filter_fonts(families: &[SharedString], query: &str) -> Vec<SharedString> {
    let query = query.trim().to_lowercase();
    let matches = |name: &str| query.is_empty() || name.to_lowercase().contains(&query);
    std::iter::once(SharedString::from(SYSTEM_FONT))
        .filter(|name| matches(name))
        .chain(families.iter().filter(|name| matches(name)).cloned())
        .collect()
}

pub struct FontSelectProps<'a> {
    /// `None` = system font.
    pub current: Option<&'a str>,
    pub is_open: bool,
    pub match_count: usize,
    pub filter_input: &'a Entity<EditableTextState>,
    pub theme: &'a LauncherTheme,
    pub strings: &'static UiStrings,
}

pub fn render_font_select(props: FontSelectProps<'_>, cx: &mut Context<LauncherView>) -> impl IntoElement {
    let FontSelectProps { current, is_open, match_count, filter_input, theme, strings } = props;
    let label = SharedString::from(current.unwrap_or(SYSTEM_FONT).to_owned());

    let field = div()
        .id("font-select")
        .flex()
        .items_center()
        .justify_between()
        .gap_2()
        .px_3()
        .py_1()
        .rounded_md()
        .border_1()
        .border_color(if is_open { theme.accent } else { theme.panel_border })
        .bg(theme.badge_bg)
        .cursor_pointer()
        .hover(|field| field.border_color(theme.accent))
        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| this.toggle_font_picker(window, cx)))
        .child(div().min_w_0().truncate().when_some(current, |label, family| label.font_family(family.to_owned())).child(label))
        .child(div().flex_none().text_color(theme.text_muted).child("▾"));

    // The font row sits near the bottom of the tab, so the popover opens
    // upwards: anchored at the field's top edge by its bottom-left corner.
    div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .when(is_open, |select| {
            let popover = render_popover(match_count, filter_input, theme, strings, cx);
            select.child(deferred(anchored().anchor(Anchor::BottomLeft).snap_to_window().child(popover)).priority(1))
        })
        .child(field)
}

fn render_popover(
    match_count: usize,
    filter_input: &Entity<EditableTextState>,
    theme: &LauncherTheme,
    strings: &UiStrings,
    cx: &mut Context<LauncherView>,
) -> impl IntoElement {
    let filter = div()
        .px_3()
        .py_1()
        .rounded_md()
        .border_1()
        .border_color(theme.panel_border)
        .child(
            text_input("font-filter")
                .state(filter_input.downgrade())
                .placeholder(strings.font_filter_placeholder)
                .placeholder_color(theme.text_muted)
                .caret_color(rgb_to_hsla(theme.accent))
                .min_h_auto()
                .max_h_auto()
                .whitespace_nowrap(),
        );

    let list = uniform_list("font-list", match_count, cx.processor(|this, range, _: &mut Window, cx| this.render_font_rows(range, cx)))
        .h(px(LIST_HEIGHT.min(FONT_ROW_HEIGHT * match_count.max(1) as f32)));

    div()
        .occlude()
        .mb_1()
        .w(px(POPOVER_WIDTH))
        .flex()
        .flex_col()
        .gap_2()
        .p_2()
        .rounded_lg()
        .border_1()
        .border_color(theme.panel_border)
        // Opaque: the popover floats over other rows.
        .bg(opaque(theme.panel_bg))
        .shadow_lg()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_mouse_down_out(cx.listener(|this, _, window, cx| this.close_font_picker(window, cx)))
        .child(filter)
        .child(list)
}

fn opaque(mut color: gpui::Rgba) -> gpui::Rgba {
    color.alpha = 1.;
    color
}

/// One row of the font list: the family name drawn in that family.
pub fn render_font_row(
    index: usize,
    family: &SharedString,
    is_current: bool,
    theme: &LauncherTheme,
    cx: &mut Context<LauncherView>,
) -> impl IntoElement {
    let family_for_click = family.clone();
    div()
        .id(("font-row", index))
        .h(px(FONT_ROW_HEIGHT))
        .flex()
        .items_center()
        .px_2()
        .rounded_md()
        .cursor_pointer()
        .truncate()
        .when(is_current, |row| row.bg(theme.row_selected_bg).font_weight(FontWeight::SEMIBOLD))
        .hover(|row| row.bg(theme.row_selected_bg))
        .font_family(if family.as_ref() == SYSTEM_FONT { SharedString::from(SYSTEM_FONT_FAMILY) } else { family.clone() })
        .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.pick_font(&family_for_click, window, cx)))
        .child(family.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn families() -> Vec<SharedString> {
        ["Avenir", "Helvetica Neue", "Menlo", "SF Mono"].into_iter().map(SharedString::from).collect()
    }

    #[test]
    fn empty_query_lists_system_font_first_then_everything() {
        let all = filter_fonts(&families(), "");
        assert_eq!(all.first().map(|name| name.as_ref()), Some(SYSTEM_FONT));
        assert_eq!(all.len(), 5);
    }

    #[test]
    fn query_matches_anywhere_ignoring_case() {
        let matches = filter_fonts(&families(), "MON");
        let names: Vec<&str> = matches.iter().map(|name| name.as_ref()).collect();
        assert_eq!(names, ["SF Mono"]);
    }

    #[test]
    fn system_font_is_dropped_when_the_query_does_not_match_it() {
        assert!(filter_fonts(&families(), "menlo").iter().all(|name| name.as_ref() != SYSTEM_FONT));
    }
}
