//! Showing and hiding the launcher. It hides (instead of quitting) on Esc,
//! after opening an app and when another app becomes active; the global
//! hotkey brings it back.

use gpui::{Context, Focusable, Window};

use super::LauncherView;
use crate::result_list_panel::scroll_offset_to_show;

/// The window's height while hidden (see `hide_launcher`).
const HIDDEN_WINDOW_HEIGHT: f64 = 1.;

impl LauncherView {
    /// Without a registered hotkey nothing could bring a hidden launcher back.
    pub fn has_global_hotkey(&self) -> bool {
        self.hotkey.as_ref().is_some_and(|hotkeys| hotkeys.is_any_registered())
    }

    /// Window activation changed. Losing focus hides the launcher, but only
    /// once it has had focus since it was shown: macOS may refuse to activate
    /// an app while the user works in another one (cooperative activation),
    /// and that must not hide the launcher before the user ever saw it.
    pub(super) fn on_window_activation_changed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if window.is_window_active() {
            // Activated while hidden: Cast.app opened again from Finder,
            // Spotlight or Launchpad, like Raycast. (gpui's reopen callback
            // can't tell: the hidden launcher is a 1-point window, not gone.)
            if !self.is_visible {
                // A Dock click can activate this hidden window before the reopen event.
                if self.activate_open_notes(window, cx) {
                    return;
                }
                self.show_launcher(window, cx);
            }
            self.is_visible = true;
            self.has_been_active_since_show = true;
        } else if self.has_been_active_since_show && !cfg!(feature = "scroll-bench") && !self.is_away_for_a_dialog() {
            self.dismiss_launcher(window, cx);
        }
    }

    /// Focus went to a dialog that is part of using cast: the folder picker,
    /// or macOS asking for file access during the first scan.
    fn is_away_for_a_dialog(&self) -> bool {
        self.is_picking_folder || (self.is_scanning_files && self.files_scanned_at.is_none())
    }

    fn shrink_window_while_hidden(&mut self, window: &mut Window) {
        #[cfg(target_os = "macos")]
        if self.full_window_frame.is_none() {
            match crate::macos_native_window::shrink_window_keeping_top(window, HIDDEN_WINDOW_HEIGHT) {
                Ok(frame) => self.full_window_frame = Some(frame),
                Err(error) => eprintln!("cast: could not shrink the hidden window: {error}"),
            }
            if let Err(error) = crate::macos_native_window::set_click_through(window, true) {
                eprintln!("cast: could not let clicks through the hidden window: {error}");
            }
        }
        #[cfg(not(target_os = "macos"))]
        let _ = window;
    }

    /// Back to full size (the launcher size picked in Settings →
    /// Appearance), in the middle of the screen the mouse is on.
    fn restore_window_size(&mut self, window: &mut Window) {
        #[cfg(target_os = "macos")]
        {
            self.full_window_frame = None;
            let geometry = self.theme().geometry;
            let size = objc2_foundation::NSSize::new(geometry.width.into(), geometry.height.into());
            if let Err(error) = crate::macos_native_window::center_on_mouse_screen(window, Some(size)) {
                eprintln!("cast: could not place the window: {error}");
            }
            if let Err(error) = crate::macos_native_window::set_click_through(window, false) {
                eprintln!("cast: could not take clicks again: {error}");
            }
        }
        #[cfg(not(target_os = "macos"))]
        let _ = window;
    }

    /// A new launcher size, while the launcher is up: the window takes it
    /// right after this update, then the glass follows. (Hidden, it is
    /// shrunk, and takes it when shown again.)
    pub(super) fn fit_window_to_launcher_size(&self, window: &mut Window, cx: &mut Context<Self>) {
        #[cfg(target_os = "macos")]
        {
            use crate::macos_native_window::{center_native_window_on_mouse_screen, native_window, window_size};
            let geometry = self.theme().geometry;
            let size = objc2_foundation::NSSize::new(geometry.width.into(), geometry.height.into());
            let has_size = window_size(window).is_ok_and(|now| now.width == size.width && now.height == size.height);
            if self.full_window_frame.is_some() || has_size {
                return;
            }
            let ns_window = match native_window(window) {
                Ok(ns_window) => ns_window,
                Err(error) => return eprintln!("cast: could not resize the window: {error}"),
            };
            // Outside GPUI's update, so that GPUI sees the new size.
            cx.spawn_in(window, async move |this, cx| {
                // SAFETY: main thread (a foreground task); the launcher's
                // window lives as long as the app.
                if let Err(error) = unsafe { center_native_window_on_mouse_screen(ns_window, Some(size)) } {
                    eprintln!("cast: could not resize the window: {error}");
                }
                let _ = this.update_in(cx, |this, window, cx| {
                    this.apply_native_theme(window);
                    cx.notify();
                });
            })
            .detach();
        }
        #[cfg(not(target_os = "macos"))]
        let _ = (window, cx);
    }

    /// Hidden is the launcher's usual state, so it holds as little as it can
    /// then: icons and file previews (and their GPU textures) and the font
    /// list go, and freed
    /// heap pages go back to the OS. All of it reloads on demand.
    fn release_memory_while_hidden(&mut self, window: &mut Window) {
        let pictures = self.file_previews.take_pictures();
        for image in self.icon_cache.take_all().into_iter().chain(self.clip_thumbnails.take_all()).chain(pictures) {
            let _ = window.drop_image(image);
        }
        self.font_families = None;
        self.font_matches = Vec::new();
        self.results = Vec::new();
        crate::memory_relief::return_freed_heap_pages();
    }

    /// The global hotkey: hide if in front, otherwise bring to front.
    pub fn toggle_visibility(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_visible && window.is_window_active() {
            self.dismiss_launcher(window, cx);
        } else {
            self.show_launcher(window, cx);
        }
    }

    pub fn show_launcher(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // AppKit can report activation and a reopen for the same invocation.
        // Keep the entrance already in flight and the original paste target.
        if self.is_visible && self.has_been_active_since_show && window.is_window_active() {
            window.focus(&self.query_input.focus_handle(cx), cx);
            return;
        }
        self.notes_paste_target = self.notes_window.and_then(|notes| {
            notes.update(cx, |_, window, cx| {
                window.focused(cx).filter(|_| window.is_window_active()).map(|focus| (notes, focus))
            }).ok().flatten()
        });
        // Back to full size before anything is drawn (see `hide_launcher`).
        self.restore_window_size(window);
        self.is_visible = true;
        self.has_been_active_since_show = false;
        self.refresh_running_apps();
        if let Some(root) = cast_indexing::plugin_directory() {
            if self.engine.refresh_plugins(&root) {
                self.sync_menu_bar_extensions();
            }
        }
        // Before the search: its rows go under an empty one.
        self.present_updates(false, window, cx);
        self.restore_dismissed_search(window, cx);
        self.list_updates(window, cx);
        // They open with the launcher, not dropping from the bar after it.
        self.shown_surface.set(self.card_surface());
        let bar = (self.card_surface() == crate::launcher_layout::CardSurface::BarOnly).then(|| {
            let theme = self.theme();
            (theme.geometry.bar_height.into(), theme.search_radius().into())
        });
        crate::motion::present_with(window, cx, crate::motion::Entrance::Launcher { bar });
        window.focus(&self.query_input.focus_handle(cx), cx);
        self.rescan_files_if_stale(cx);
        self.refresh_browser_search(cx);
        cx.notify();
        // Glass only once the cards it sits under have been drawn.
        let view = cx.weak_entity();
        window.on_next_frame(move |window, cx| {
            let _ = view.update(cx, |view, cx| {
                if view.is_visible {
                    view.sync_card_glass(window, cx);
                }
            });
        });
    }

    /// After running something: resets to an empty bar, then hides the whole app, which hands
    /// focus back to the app that was in front before. (Hiding without running anything keeps the
    /// search: `dismiss_launcher`.)
    pub(super) fn hide_launcher(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.put_launcher_away(true, window, cx);
    }

    /// Hides the launcher window; with `hide_app`, the whole app too (but
    /// never while the camera window is open: it would go with it), after
    /// resetting to an empty bar. Without (the camera window takes over),
    /// the search stays as it was, to come back to (like Raycast's ‹).
    pub(super) fn put_launcher_away(&mut self, hide_app: bool, window: &mut Window, cx: &mut Context<Self>) {
        if !self.is_visible {
            return;
        }
        if hide_app {
            // Closing settings also puts back a hotkey suspended for recording.
            self.close_settings(window, cx);
            self.leave_every_mode(cx);
            self.clear_query(cx);
            self.dismissed_at = None;
        }
        self.hide_window(hide_app, window, cx);
    }

    /// Hides the launcher window as it is; with `hide_app`, the whole app too (see `put_launcher_away`).
    pub(super) fn hide_window(&mut self, hide_app: bool, window: &mut Window, cx: &mut Context<Self>) {
        // Nothing left to bring it back (no hotkey, no menu bar icon): quit.
        if hide_app && !self.has_global_hotkey() && !self.has_menu_bar() && !self.has_own_window() {
            cx.quit();
            return;
        }
        self.selection_motion.reset();
        self.is_visible = false;
        self.cancel_review();
        self.notes_paste_target = None;
        self.hide_all_glass();
        cx.notify();

        // While hidden the window is drawn empty, then shrunk to 1pt tall:
        // its frame buffers scale with its size (~18 MB at full size), and the
        // launcher spends most of its life hidden. Because the last frame on
        // screen is empty, re-growing it on show can't flash stale content.
        // Next-frame callbacks run *before* that frame is drawn, so the empty
        // frame is drawn in frame N and we shrink and hide at N+1.
        let view = cx.weak_entity();
        window.on_next_frame(move |window, _| {
            window.on_next_frame(move |window, cx| {
                let still_hidden = view.upgrade().is_some_and(|view| !view.read(cx).is_visible);
                if still_hidden {
                    let _ = view.update(cx, |view, _| {
                        view.release_memory_while_hidden(window);
                        view.shrink_window_while_hidden(window);
                    });
                    let has_own_window = view.upgrade().is_some_and(|view| view.read(cx).has_own_window());
                    if hide_app && !has_own_window {
                        cx.hide();
                    }
                }
            });
        });
    }

    /// The camera or notes window closed. `back` (‹ or Esc): the search
    /// comes back as it was left, query, results and selection. Otherwise
    /// (⌘W) the search is reset and, unless the launcher is up, focus goes
    /// back to the app before.
    pub(super) fn return_from_own_window(&mut self, back: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_visible {
            return;
        }
        if !back {
            self.leave_every_mode(cx);
            self.clear_query(cx);
            // The other own window (camera or notes) would go with the app.
            if !self.has_own_window() {
                cx.hide();
            }
            return;
        }
        let selected = self.selected_index;
        self.show_launcher(window, cx);
        // Hidden, the launcher dropped its results: search again.
        let query = self.query_input.read(cx).as_str().to_owned();
        self.on_query_changed(&query, window, cx);
        self.selected_index = selected.min(self.results.len().saturating_sub(1));
        self.scroll_offset = scroll_offset_to_show(self.selected_index, 0, self.visible_rows());
    }
}
