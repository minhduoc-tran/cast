//! `Open Camera`'s own window (like Raycast's): the camera, live, where the
//! launcher was (it hides), floating above other apps until closed, to check
//! how you look before a call. Enter copies the picture (no file), ⌘S saves
//! it to the Desktop, ⌘M mirrors, Tab switches camera, ⌘K lists all of it;
//! Esc (or ‹) goes back to the launcher, ⌘W closes. Drag it anywhere to move
//! it, or its edges (or ⌘= / ⌘-) to resize it. A shutter covers the video
//! while the camera starts, then opens like a lens's iris.
//!
//! The camera runs only while the window is open. Photos go to the launcher
//! (see `launcher_view::camera_actions`), which outlives this window, so one
//! taken just before closing still arrives.

mod camera_action_menu;
mod camera_session_control;
mod camera_window_size;

use cast_config::Language;
use gpui::{
    App, Bounds, Context, FocusHandle, KeyBinding, MouseButton, Task, WeakEntity, Window, WindowBounds, WindowHandle,
    WindowOptions, actions, div, prelude::*, px, size,
};

pub use camera_action_menu::CameraAction;
use camera_session_control::CameraStatus;

use crate::camera_capture::{Camera, CameraEvent, CameraPreview};
use crate::camera_panel::{CameraPanelProps, render_camera_panel};
use crate::camera_strings::CameraStrings;
use crate::launcher_theme::LauncherTheme;
use crate::launcher_view::LauncherView;

pub use camera_window_size::DEFAULT_WIDTH as DEFAULT_CAMERA_WINDOW_WIDTH;

const CAMERA_KEY_CONTEXT: &str = "CameraWindow";

actions!(camera, [
    /// Enter: the ⌘K list's selected action, or the first one (copy).
    RunPrimary,
    SavePhoto,
    ToggleMirror,
    SwitchCamera,
    ToggleCameraActions,
    PreviousAction,
    NextAction,
    /// Esc: back to the launcher (closing the ⌘K list first).
    GoBack,
    /// ⌘W: just close.
    CloseCamera,
    GrowWindow,
    ShrinkWindow,
]);

pub fn camera_key_bindings() -> Vec<KeyBinding> {
    let context = Some(CAMERA_KEY_CONTEXT);
    vec![
        KeyBinding::new("enter", RunPrimary, context),
        KeyBinding::new("cmd-c", RunPrimary, context),
        KeyBinding::new("cmd-s", SavePhoto, context),
        KeyBinding::new("cmd-m", ToggleMirror, context),
        KeyBinding::new("tab", SwitchCamera, context),
        KeyBinding::new("cmd-k", ToggleCameraActions, context),
        KeyBinding::new("up", PreviousAction, context),
        KeyBinding::new("down", NextAction, context),
        KeyBinding::new("escape", GoBack, context),
        KeyBinding::new("cmd-w", CloseCamera, context),
        KeyBinding::new("cmd-=", GrowWindow, context),
        KeyBinding::new("cmd-+", GrowWindow, context),
        KeyBinding::new("cmd--", ShrinkWindow, context),
    ]
}

/// What the launcher hands the window as it opens.
pub struct CameraSetup {
    /// The launcher's camera events channel (photos go back through it).
    pub events: async_channel::Sender<CameraEvent>,
    pub mirrored: bool,
    pub last_camera_id: Option<String>,
    /// The window's width when it last closed.
    pub width: f32,
    /// Where the launcher's top-left card was: the window opens there.
    pub origin: Option<gpui::Point<gpui::Pixels>>,
    /// To go back to it.
    pub launcher_window: WindowHandle<LauncherView>,
    pub theme: LauncherTheme,
    pub language: Language,
}

pub struct CameraWindow {
    launcher: WeakEntity<LauncherView>,
    launcher_window: WindowHandle<LauncherView>,
    focus: FocusHandle,
    cameras: Vec<Camera>,
    index: usize,
    status: CameraStatus,
    preview: Option<CameraPreview>,
    events: async_channel::Sender<CameraEvent>,
    mirrored: bool,
    /// The ⌘K list's selected row, while it is open.
    menu: Option<usize>,
    is_flashing: bool,
    /// After a photo by key, until a key is let go: a held key repeats, and
    /// each repeat would be another photo.
    awaits_key_release: bool,
    theme: LauncherTheme,
    language: Language,
    _access_task: Option<Task<()>>,
    _flash_timer: Option<Task<()>>,
}

impl CameraWindow {
    pub fn open(launcher: WeakEntity<LauncherView>, setup: CameraSetup, cx: &mut App) -> Option<WindowHandle<Self>> {
        let width = camera_window_size::clamp_width(setup.width);
        let window_size = size(px(width), px(camera_window_size::height_for(width)));
        let bounds = match setup.origin {
            Some(origin) => Bounds::new(origin, window_size),
            None => Bounds::centered(None, window_size, cx),
        };
        #[allow(unused_mut)]
        let mut options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: None,
            is_resizable: true,
            is_minimizable: false,
            ..Default::default()
        };
        #[cfg(target_os = "macos")]
        {
            options.macos_window_background = gpui::MacosWindowBackground::Transparent;
        }
        let handle = cx.open_window(options, |window, cx| {
            cx.new(|cx| {
                let cameras = crate::camera_capture::list_cameras();
                let last = setup.last_camera_id.as_ref();
                let index = last.and_then(|id| cameras.iter().position(|camera| &camera.id == id)).unwrap_or(0);
                let focus = cx.focus_handle();
                window.focus(&focus, cx);
                Self {
                    launcher,
                    launcher_window: setup.launcher_window,
                    focus,
                    cameras,
                    index,
                    status: CameraStatus::Starting,
                    preview: None,
                    events: setup.events,
                    mirrored: setup.mirrored,
                    menu: None,
                    is_flashing: false,
                    awaits_key_release: false,
                    theme: setup.theme,
                    language: setup.language,
                    _access_task: None,
                    _flash_timer: None,
                }
            })
        });
        let handle = match handle {
            Ok(handle) => handle,
            Err(error) => {
                eprintln!("cast: could not open the camera window: {error:?}");
                return None;
            }
        };
        let _ = handle.update(cx, |view, window, cx| {
            #[cfg(target_os = "macos")]
            setup_native_window(window);
            cx.activate(true);
            window.activate();
            view.start(window, cx);
        });
        Some(handle)
    }

    fn strings(&self) -> &'static CameraStrings {
        CameraStrings::for_language(self.language)
    }

    /// The camera stops and the window goes; the launcher keeps its size
    /// for next time, and comes back (`back`, Esc and ‹) or hands focus back
    /// to the app before (⌘W).
    fn close(&mut self, back: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.preview = None;
        let launcher_window = self.launcher_window;
        let width = f32::from(window.viewport_size().width);
        window.remove_window();
        cx.defer(move |cx| {
            let _ = launcher_window.update(cx, |launcher, window, cx| {
                launcher.on_camera_window_closed(width, back, window, cx);
            });
        });
    }
}

#[cfg(target_os = "macos")]
fn setup_native_window(window: &mut Window) {
    use crate::macos_native_window::{
        float_above_other_apps, follow_active_space, make_borderless, make_resizable, set_window_appearance,
    };
    let (min_width, aspect) = (camera_window_size::MIN_WIDTH.into(), camera_window_size::ASPECT);
    let steps = [
        make_borderless(window),
        make_resizable(window, min_width, (aspect.0.into(), aspect.1.into())),
        float_above_other_apps(window),
        follow_active_space(window),
        set_window_appearance(window, true),
    ];
    for error in steps.into_iter().filter_map(Result::err) {
        eprintln!("cast: camera window: {error}");
    }
}

impl Render for CameraWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let props = CameraPanelProps {
            camera_name: self.cameras.get(self.index).map(|camera| camera.name.as_str()),
            camera_position: (self.cameras.len() > 1).then_some((self.index + 1, self.cameras.len())),
            has_video: self.preview.is_some(),
            message: self.status_message(),
            hints: self.footer_hints(),
            shutter: self.shutter(window),
            is_flashing: self.is_flashing,
            theme: &self.theme,
        };
        let overlays = vec![self.render_back_button(cx), self.render_action_menu(cx)].into_iter().flatten().collect();

        div()
            .key_context(CAMERA_KEY_CONTEXT)
            .track_focus(&self.focus)
            .size_full()
            .text_color(self.theme.text_primary)
            .when_some(self.theme.font_family.clone(), |root, family| root.font_family(family))
            // Anywhere but a button or the list: move the window.
            .on_mouse_down(MouseButton::Left, |_, window, _| window.start_window_move())
            .on_key_up(cx.listener(|this, _, _, _| this.awaits_key_release = false))
            .on_action(cx.listener(|this, _: &RunPrimary, window, cx| this.run_primary(window, cx)))
            .on_action(cx.listener(|this, _: &SavePhoto, window, cx| this.run(CameraAction::SavePhoto, true, window, cx)))
            .on_action(cx.listener(|this, _: &ToggleMirror, window, cx| this.run(CameraAction::Mirror, true, window, cx)))
            .on_action(cx.listener(|this, _: &SwitchCamera, window, cx| {
                this.run(CameraAction::SwitchCamera, true, window, cx)
            }))
            .on_action(cx.listener(|this, _: &ToggleCameraActions, _, cx| this.toggle_action_menu(cx)))
            .on_action(cx.listener(|this, _: &PreviousAction, _, cx| this.move_in_action_menu(-1, cx)))
            .on_action(cx.listener(|this, _: &NextAction, _, cx| this.move_in_action_menu(1, cx)))
            .on_action(cx.listener(|this, _: &GrowWindow, window, cx| this.step_size(true, window, cx)))
            .on_action(cx.listener(|this, _: &ShrinkWindow, window, cx| this.step_size(false, window, cx)))
            .on_action(cx.listener(|this, _: &GoBack, window, cx| {
                if this.menu.take().is_some() {
                    return cx.notify();
                }
                this.close(true, window, cx);
            }))
            .on_action(cx.listener(|this, _: &CloseCamera, window, cx| this.close(false, window, cx)))
            .child(render_camera_panel(props, overlays))
    }
}
