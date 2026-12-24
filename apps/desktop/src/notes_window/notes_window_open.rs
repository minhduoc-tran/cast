//! Opening the notes window: its size, title bar and the red button.

use gpui::{App, AppContext, Bounds, TitlebarOptions, WindowBounds, WindowHandle, WindowOptions, point, px, size};

use super::notes_window_chrome::{self, hand_back};
use super::{NotesSetup, NotesWindow};
use crate::notes_strings::NotesStrings;

const DEFAULT_SIZE: (f32, f32) = (1120., 680.);
/// Narrow enough for the list and the editor with the navigation hidden;
/// with it showing, the editor gets about 200px at this width.
const MIN_SIZE: (f32, f32) = (640., 420.);

impl NotesWindow {
    pub fn open(setup: NotesSetup, cx: &mut App) -> Option<WindowHandle<Self>> {
        let strings = NotesStrings::for_language(setup.language);
        let default_size = size(px(DEFAULT_SIZE.0), px(DEFAULT_SIZE.1));
        let bounds = setup.bounds.unwrap_or_else(|| Bounds::centered(None, default_size, cx));
        let options = WindowOptions {
            show: !cfg!(target_os = "macos"),
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(TitlebarOptions {
                title: Some(strings.title.into()),
                appears_transparent: true,
                traffic_light_position: Some(point(px(18.), px(18.))),
            }),
            is_resizable: true,
            // No Dock icon to bring a minimised window back from.
            is_minimizable: false,
            window_min_size: Some(size(px(MIN_SIZE.0), px(MIN_SIZE.1))),
            // The toolbar moves the window itself (see `render_toolbar_strip`).
            app_owns_titlebar_drag: true,
            // See-through like the launcher where there is glass to put under it (see `macos_window_glass`).
            #[cfg(target_os = "macos")]
            macos_window_background: if crate::macos_window_glass::WindowGlass::is_supported() {
                gpui::MacosWindowBackground::Transparent
            } else {
                gpui::MacosWindowBackground::Opaque
            },
            ..Default::default()
        };
        let (launcher_window, is_dark) = (setup.launcher_window, setup.theme.is_dark);
        let handle = match cx.open_window(options, |window, cx| cx.new(|cx| Self::new(setup, window, cx))) {
            Ok(handle) => handle,
            Err(error) => {
                eprintln!("cast: could not open the notes window: {error:?}");
                return None;
            }
        };
        let _ = handle.update(cx, |this, window, cx| {
            #[cfg(target_os = "macos")]
            notes_window_chrome::setup_native_window(window, is_dark);
            #[cfg(target_os = "macos")]
            if crate::macos_window_glass::WindowGlass::is_supported() {
                match crate::macos_window_glass::WindowGlass::install(window, this.theme.glass_tint) {
                    Ok(glass) => this.glass = Some(glass),
                    Err(error) => eprintln!("cast: notes window glass: {error}"),
                }
            }
            #[cfg(not(target_os = "macos"))]
            let _ = is_dark;
            // The red button: same as ⌘W.
            let view = cx.weak_entity();
            window.on_window_should_close(cx, move |window, cx| {
                let state = view.update(cx, |this, cx| {
                    this.drop_open_note_if_empty(cx);
                    this.closing_state(window)
                });
                if let Ok(state) = state {
                    hand_back(launcher_window, state, false, cx);
                }
                true
            });
            crate::motion::present_with(window, cx, crate::motion::Entrance::ExpandWidth);
        });
        Some(handle)
    }
}
