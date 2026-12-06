//! The launcher's side of `Open Camera`: it opens the camera window (see
//! `camera_window`) and hides, keeps the camera choices while cast runs,
//! and receives the camera's events. Those come through one channel that
//! lives as long as the launcher, so a photo taken just before the window
//! closes still gets copied or saved (see `camera_photo_actions`).

use gpui::{Context, Task, Window};

use super::LauncherView;
use crate::result_list_panel::scroll_offset_to_show;
use crate::camera_capture::CameraEvent;
use crate::camera_window::{CameraSetup, CameraWindow};

/// What a photo was taken for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhotoUse {
    /// To the clipboard only, no file.
    Copy,
    /// To the Desktop.
    Save,
}

/// The camera events channel and the task that reads it.
pub(super) struct CameraEvents {
    sender: async_channel::Sender<CameraEvent>,
    _task: Task<()>,
}

impl LauncherView {
    /// The command: the camera window comes up (or to the front), the
    /// launcher hides without hiding the app (that would take the window).
    pub(super) fn open_camera_window(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // Where the cards start, before the window shrinks away.
        let padding = gpui::px(crate::launcher_layout::LAUNCHER_PADDING);
        let origin = window.bounds().origin + gpui::point(padding, padding);
        let launcher_window = window.window_handle().downcast::<LauncherView>();
        self.put_launcher_away(false, window, cx);
        if let Some(handle) = self.camera_window {
            if handle.update(cx, |_, window, _| window.activate()).is_ok() {
                return;
            }
            self.camera_window = None;
        }
        let setup = CameraSetup {
            events: self.camera_events_sender(cx),
            mirrored: self.camera_mirrored,
            last_camera_id: self.last_camera_id.clone(),
            width: self.camera_window_width,
            origin: Some(origin),
            launcher_window: match launcher_window {
                Some(handle) => handle,
                None => return,
            },
            theme: self.theme(),
            language: self.settings.language,
        };
        let launcher = cx.weak_entity();
        // Opened once this update is over, not in the middle of it.
        cx.spawn(async move |this, cx| {
            let handle = cx.update(|cx| CameraWindow::open(launcher, setup, cx));
            let _ = this.update(cx, |this, _| this.camera_window = handle);
        })
        .detach();
    }

    /// The camera window closed; `width` is kept for next time. `back`
    /// (‹ or Esc): the search comes back as it was left, query, results and
    /// selection. Otherwise (⌘W) the search is reset and, unless the
    /// launcher is up, focus goes back to the app before.
    pub fn on_camera_window_closed(&mut self, width: f32, back: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.camera_window = None;
        self.camera_window_width = width;
        if self.is_visible {
            return;
        }
        if !back {
            self.leave_every_mode(cx);
            self.clear_query(cx);
            return cx.hide();
        }
        let selected = self.selected_index;
        self.show_launcher(window, cx);
        // Hidden, the launcher dropped its results: search again.
        let query = self.query_input.read(cx).as_str().to_owned();
        self.on_query_changed(&query, window, cx);
        self.selected_index = selected.min(self.results.len().saturating_sub(1));
        self.scroll_offset = scroll_offset_to_show(self.selected_index, 0, self.visible_rows());
    }

    /// The camera last used and ⌘M's choice, for next time.
    pub fn remember_camera(&mut self, camera_id: String, mirrored: bool) {
        self.last_camera_id = Some(camera_id);
        self.camera_mirrored = mirrored;
    }

    /// A photo was taken for `photo_use`; it arrives later, in order.
    pub fn expect_photo(&mut self, photo_use: PhotoUse) {
        self.pending_photos.push_back(photo_use);
    }

    fn camera_events_sender(&mut self, cx: &mut Context<Self>) -> async_channel::Sender<CameraEvent> {
        if let Some(events) = &self.camera_events {
            return events.sender.clone();
        }
        let (sender, received) = async_channel::unbounded();
        let task = cx.spawn(async move |this, cx| {
            while let Ok(event) = received.recv().await {
                if this.update(cx, |this, cx| this.on_camera_event(event, cx)).is_err() {
                    break;
                }
            }
        });
        self.camera_events = Some(CameraEvents { sender: sender.clone(), _task: task });
        sender
    }

    fn on_camera_event(&mut self, event: CameraEvent, cx: &mut Context<Self>) {
        match event {
            CameraEvent::Photo(photo) => {
                let photo_use = self.pending_photos.pop_front().unwrap_or(PhotoUse::Save);
                self.use_photo(photo, photo_use, cx);
            }
            event => {
                if let Some(handle) = self.camera_window {
                    let _ = handle.update(cx, |camera, _, cx| camera.on_preview_event(&event, cx));
                }
            }
        }
    }
}
