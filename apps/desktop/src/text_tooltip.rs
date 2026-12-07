//! A tooltip chip: what a button or icon is, and its shortcut, muted after
//! it ("Safari ⌘1", "New Note ⌘N"). Solid, as it can fall where the window
//! is transparent.

use gpui::{Context, Rgba, SharedString, Window, div, prelude::*, px, rgb};

use crate::launcher_theme::LauncherTheme;

#[derive(Clone)]
pub struct TextTooltip {
    label: SharedString,
    shortcut: Option<SharedString>,
    font_family: Option<SharedString>,
    font_size: gpui::Pixels,
    background: Rgba,
    border: Rgba,
    text: Rgba,
    muted: Rgba,
}

impl TextTooltip {
    pub fn new(label: impl Into<SharedString>, shortcut: Option<SharedString>, theme: &LauncherTheme) -> Self {
        Self {
            label: label.into(),
            shortcut,
            font_family: theme.font_family.clone(),
            font_size: theme.text_small(),
            background: rgb(if theme.is_dark { 0x2c2c2e } else { 0xf5f5f7 }),
            border: theme.panel_border,
            text: theme.text_primary,
            muted: theme.text_muted,
        }
    }
}

impl Render for TextTooltip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .when_some(self.font_family.clone(), |chip, family| chip.font_family(family))
            .flex()
            .items_center()
            .gap(px(6.))
            .px(px(8.))
            .py(px(4.))
            .rounded(px(6.))
            .border_1()
            .border_color(self.border)
            .bg(self.background)
            .shadow_md()
            .text_size(self.font_size)
            .text_color(self.text)
            .child(self.label.clone())
            .children(self.shortcut.clone().map(|shortcut| div().text_color(self.muted).child(shortcut)))
    }
}
