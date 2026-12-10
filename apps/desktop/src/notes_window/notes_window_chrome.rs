//! The notes window's frame: the strip the traffic lights sit in, its
//! column colours, the native window set-up, and handing back to the
//! launcher.

use std::collections::HashSet;

use gpui::{
    App, Bounds, ClickEvent, MouseButton, MouseDownEvent, Pixels, Rgba, Window, WindowHandle, div, prelude::*, px, svg,
};

use super::EditorMode;
use crate::launcher_theme::LauncherTheme;
use crate::launcher_view::LauncherView;
use crate::text_tooltip::TextTooltip;

/// The strip the traffic lights sit in, over every column; dragging it
/// moves the window.
pub const TOOLBAR_HEIGHT: f32 = 52.;

/// Now, in Unix seconds (the notes' dates are compared with it).
pub fn unix_now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_secs() as i64)
}

/// What the closing window leaves with the launcher, to open the same way.
pub struct ClosingState {
    pub bounds: Bounds<Pixels>,
    pub nav_collapsed: bool,
    pub list_collapsed: bool,
    pub editor_mode: EditorMode,
    pub expanded_notebooks: HashSet<i64>,
    pub list_width: Option<f32>,
}

/// Tells the launcher, once the closing window's update is over.
pub fn hand_back(launcher_window: WindowHandle<LauncherView>, state: ClosingState, back: bool, cx: &mut App) {
    cx.defer(move |cx| {
        let _ = launcher_window.update(cx, |launcher, window, cx| {
            launcher.on_notes_window_closed(state, back, window, cx);
        });
    });
}

/// Over other apps' windows until it is closed (the red button, ⌘W, Esc, ‹): a click in another app no longer
/// buries it behind that app's windows, and with no Dock icon there was no clicking it back.
#[cfg(target_os = "macos")]
pub fn setup_native_window(window: &mut Window, is_dark: bool) {
    use crate::macos_native_window::{float_above_other_apps, follow_active_space, set_window_appearance};
    let results = [follow_active_space(window), set_window_appearance(window, is_dark), float_above_other_apps(window)];
    for error in results.into_iter().filter_map(Result::err) {
        eprintln!("cast: notes window: {error}");
    }
}

/// Over the window's background, the navigation column: a step lighter in the dark and darker in the light.
pub fn nav_color(theme: &LauncherTheme) -> Rgba {
    let shade = if theme.is_dark { 1. } else { 0. };
    Rgba::new(shade, shade, shade, 0.04)
}

/// Cards drawn over the notes (the delete question): solid, to read on whatever is behind.
pub fn card_color(theme: &LauncherTheme) -> Rgba {
    theme.solid(theme.panel_bg)
}

/// A press on a toolbar strip moves the window; a double press zooms it,
/// as on any title bar.
fn on_toolbar_mouse_down(event: &MouseDownEvent, window: &mut Window, _: &mut App) {
    if event.click_count == 2 {
        window.titlebar_double_click();
    } else {
        window.start_window_move();
    }
}

/// A strip of `TOOLBAR_HEIGHT` that moves the window; buttons on it stop
/// the press from reaching it.
pub fn render_toolbar_strip() -> gpui::Div {
    div()
        .flex_none()
        .h(px(TOOLBAR_HEIGHT))
        .flex()
        .items_center()
        .on_mouse_down(MouseButton::Left, on_toolbar_mouse_down)
}

/// A 1px line between two columns.
pub fn column_divider(theme: &LauncherTheme) -> gpui::Div {
    div().flex_none().w(px(1.)).h_full().bg(theme.panel_border)
}

/// A 18px glyph button on a toolbar strip, with its tooltip.
pub fn toolbar_button(
    id: &'static str,
    glyph: &'static [u8],
    tooltip: TextTooltip,
    theme: &LauncherTheme,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .p(px(6.))
        .rounded(px(6.))
        .cursor_pointer()
        .hover(|button| button.bg(theme.row_selected_bg))
        // Not the toolbar's window move.
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(on_click)
        .tooltip(move |_, cx| cx.new(|_| tooltip.clone()).into())
        .child(svg().data(glyph).size(px(18.)).text_color(theme.text_muted))
}
