//! The font picker's state: open/close, filtering, choosing a family, and the
//! rows its virtualised list asks for.

use std::ops::Range;

use gpui::{AnyElement, Context, Focusable, Window, prelude::*};

use super::LauncherView;
use crate::font_picker::{SYSTEM_FONT, filter_fonts, installed_font_families, render_font_row};

impl LauncherView {
    pub(crate) fn toggle_font_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_font_picker_open {
            self.close_font_picker(window, cx);
        } else {
            self.open_font_picker(window, cx);
        }
    }

    fn open_font_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // Listing families costs a few ms: do it once, on first open.
        if self.font_families.is_none() {
            self.font_families = Some(installed_font_families(cx));
        }
        self.is_font_picker_open = true;
        // A fresh, empty filter (its TextChanged refreshes the matches too).
        self.font_filter_input.update(cx, |input, cx| input.emplace("", cx));
        self.refresh_font_matches(cx);
        window.focus(&self.font_filter_input.focus_handle(cx), cx);
        cx.notify();
    }

    pub(crate) fn close_font_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.is_font_picker_open {
            return;
        }
        self.is_font_picker_open = false;
        window.focus(&self.settings_focus, cx);
        cx.notify();
    }

    pub(super) fn refresh_font_matches(&mut self, cx: &mut Context<Self>) {
        let query = self.font_filter_input.read(cx).as_str().to_owned();
        self.font_matches = filter_fonts(self.font_families.as_deref().unwrap_or_default(), &query);
    }

    /// `system-ui` clears the override (back to the system font).
    pub(crate) fn pick_font(&mut self, family: &str, window: &mut Window, cx: &mut Context<Self>) {
        let font_name = if family == SYSTEM_FONT { "" } else { family };
        self.set_font_name(font_name, cx);
        self.close_font_picker(window, cx);
    }

    /// Enter in the filter field picks the first match.
    pub(super) fn pick_first_font_match(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(first) = self.font_matches.first().cloned() {
            self.pick_font(&first, window, cx);
        }
    }

    pub(crate) fn render_font_rows(&mut self, range: Range<usize>, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let theme = self.theme();
        let current = self.settings.appearance.font_name.clone().unwrap_or_else(|| SYSTEM_FONT.to_owned());
        let rows: Vec<_> = range.filter_map(|index| Some((index, self.font_matches.get(index)?.clone()))).collect();
        rows.into_iter()
            .map(|(index, family)| {
                render_font_row(index, &family, family.as_ref() == current, &theme, cx).into_any_element()
            })
            .collect()
    }
}
