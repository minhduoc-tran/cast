//! The welcome window: a popup of its own (no search bar), shown instead of
//! the launcher on first launch and by the `Welcome to Cast` command, like
//! Raycast's onboarding. Four steps (see `welcome_panel`); Enter or → for the
//! next, ← back, Esc to skip. Drag it anywhere to move it.
//!
//! The settings and the hotkey recorder stay the launcher's: this window
//! reads them from it (and redraws when it changes) and asks it to change
//! them, so they are saved as from Settings. Closing hands back to the
//! launcher, which saves and shows itself.

use std::time::Duration;

use gpui::{
    App, Bounds, Context, Entity, FocusHandle, KeyDownEvent, MouseButton, Rgba, Subscription, Task, WeakEntity, Window,
    WindowBounds, WindowHandle, WindowOptions, div, prelude::*, px, size,
};

use crate::launcher_layout::CARD_CORNER_RADIUS;
use crate::launcher_theme::LauncherTheme;
use crate::launcher_view::LauncherView;
use crate::system_permissions::{LoginItemStatus, accessibility_granted, ask_for_accessibility, login_item_status};
use crate::ui_strings::UiStrings;
use crate::welcome_panel::{WelcomePanelProps, WelcomeStep, render_welcome_panel};

const WIDTH: f32 = 640.;
const HEIGHT: f32 = 460.;
/// While the permissions step shows, how often Accessibility is checked
/// again (granted in System Settings, the step turns to "Allowed").
const PERMISSION_RECHECK: Duration = Duration::from_secs(1);

pub struct WelcomeWindow {
    launcher: WeakEntity<LauncherView>,
    launcher_window: WindowHandle<LauncherView>,
    step: WelcomeStep,
    focus: FocusHandle,
    _recheck: Option<Task<()>>,
    _launcher_changes: Subscription,
}

impl WelcomeWindow {
    pub fn open(
        launcher: Entity<LauncherView>,
        launcher_window: WindowHandle<LauncherView>,
        cx: &mut App,
    ) -> Option<WindowHandle<Self>> {
        let bounds = Bounds::centered(None, size(px(WIDTH), px(HEIGHT)), cx);
        #[allow(unused_mut)]
        let mut options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: None,
            is_resizable: false,
            is_minimizable: false,
            ..Default::default()
        };
        #[cfg(target_os = "macos")]
        {
            options.macos_window_background = gpui::MacosWindowBackground::Transparent;
        }
        let is_dark = launcher.read(cx).theme().is_dark;
        let handle = cx.open_window(options, |window, cx| {
            cx.new(|cx| {
                let focus = cx.focus_handle();
                window.focus(&focus, cx);
                Self {
                    launcher: launcher.downgrade(),
                    launcher_window,
                    step: WelcomeStep::Welcome,
                    focus,
                    _recheck: None,
                    // Language, hotkeys, notices: drawn from the launcher.
                    _launcher_changes: cx.observe(&launcher, |_, _, cx| cx.notify()),
                }
            })
        });
        let handle = match handle {
            Ok(handle) => handle,
            Err(error) => {
                eprintln!("cast: could not open the welcome window: {error:?}");
                return None;
            }
        };
        let _ = handle.update(cx, |_, window, cx| {
            #[cfg(target_os = "macos")]
            setup_native_window(window, is_dark);
            #[cfg(not(target_os = "macos"))]
            let _ = is_dark;
            cx.activate(true);
            window.activate();
        });
        Some(handle)
    }

    pub(crate) fn next(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.stop_recording(cx);
        match self.step.next() {
            Some(next) => self.show(next, cx),
            None => self.finish(window, cx),
        }
    }

    pub(crate) fn back(&mut self, cx: &mut Context<Self>) {
        if let Some(previous) = self.step.previous() {
            self.stop_recording(cx);
            self.show(previous, cx);
        }
    }

    fn show(&mut self, step: WelcomeStep, cx: &mut Context<Self>) {
        self.step = step;
        if step == WelcomeStep::Permissions && !accessibility_granted() {
            self.recheck_permissions(cx);
        }
        cx.notify();
    }

    /// Done or skipped: the window goes and the launcher takes over.
    pub(crate) fn finish(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.stop_recording(cx);
        let launcher_window = self.launcher_window;
        window.remove_window();
        cx.defer(move |cx| {
            let _ = launcher_window.update(cx, |launcher, window, cx| launcher.on_welcome_window_closed(window, cx));
        });
    }

    pub(crate) fn ask_for_accessibility(&mut self, cx: &mut Context<Self>) {
        ask_for_accessibility();
        self.recheck_permissions(cx);
    }

    /// Redraws every second while the permissions step shows and access is
    /// not granted yet, so a grant made in System Settings shows up.
    fn recheck_permissions(&mut self, cx: &mut Context<Self>) {
        self._recheck = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(PERMISSION_RECHECK).await;
                let keeps_checking = this.update(cx, |this, cx| {
                    cx.notify();
                    this.step == WelcomeStep::Permissions && !accessibility_granted()
                });
                if !matches!(keeps_checking, Ok(true)) {
                    break;
                }
            }
        }));
    }

    /// A step change mid-recording puts the old hotkey back.
    fn stop_recording(&self, cx: &mut Context<Self>) {
        let _ = self.launcher.update(cx, |launcher, cx| launcher.cancel_hotkey_recording(cx));
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let keystroke = &event.keystroke;
        if keystroke.modifiers.modified() {
            return;
        }
        match keystroke.key.as_str() {
            "enter" | "right" => self.next(window, cx),
            "left" => self.back(cx),
            "escape" => self.finish(window, cx),
            _ => return,
        }
        cx.stop_propagation();
    }
}

#[cfg(target_os = "macos")]
fn setup_native_window(window: &mut Window, is_dark: bool) {
    use crate::macos_native_window::{follow_active_space, make_borderless, set_window_appearance};
    let steps = [make_borderless(window), follow_active_space(window), set_window_appearance(window, is_dark)];
    for error in steps.into_iter().filter_map(Result::err) {
        eprintln!("cast: welcome window: {error}");
    }
}

/// The card colour without its see-through: the launcher's cards sit on
/// glass, this window on nothing.
fn solid(color: Rgba, theme: &LauncherTheme) -> Rgba {
    let base = if theme.is_dark { 0.11 } else { 0.96 };
    let mix = |channel: f32| channel * color.alpha + base * (1. - color.alpha);
    Rgba::new(mix(color.color.red), mix(color.color.green), mix(color.color.blue), 1.)
}

impl Render for WelcomeWindow {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(launcher) = self.launcher.upgrade() else {
            return div().into_any_element();
        };
        let launcher = launcher.read(cx);
        let theme = launcher.theme();
        let settings = launcher.settings().clone();
        let strings = UiStrings::for_language(settings.language);
        let props = WelcomePanelProps {
            step: self.step,
            settings: &settings,
            recording_hotkey: launcher.recording_hotkey_target(),
            notice: launcher.settings_notice(),
            is_accessibility_granted: accessibility_granted(),
            // Asked of macOS only where it shows.
            login_item: match self.step {
                WelcomeStep::Permissions => login_item_status(),
                _ => LoginItemStatus::Unavailable,
            },
            theme: &theme,
            strings,
            launcher: self.launcher.clone(),
        };
        let panel = render_welcome_panel(props, cx);

        div()
            .track_focus(&self.focus)
            .size_full()
            .p_6()
            .rounded(px(CARD_CORNER_RADIUS * 1.5))
            .border_1()
            .border_color(theme.panel_border)
            .bg(solid(theme.panel_bg, &theme))
            .text_color(theme.text_primary)
            .text_size(theme.text_body())
            .when_some(theme.font_family.clone(), |root, family| root.font_family(family))
            // Anywhere but a button: move the window.
            .on_mouse_down(MouseButton::Left, |_, window, _| window.start_window_move())
            .on_key_down(cx.listener(Self::on_key_down))
            .child(panel)
            .into_any_element()
    }
}
