//! The camera window's actions: each on its own key, all listed by ⌘K
//! (like Raycast's action panel; ↑↓ and Enter, or a click). Copy and Save
//! take a photo of the current frame; the launcher then copies or saves it.

use std::time::Duration;

use gpui::{AnyElement, Context, MouseButton, Window, div, prelude::*, px, rgba, svg};

use super::CameraWindow;
use crate::camera_panel::{BAR_BG, Hint, over_video_colors};
use crate::camera_strings::CameraStrings;
use crate::keycap_hint::{KEY_ENTER, KEY_ESCAPE, render_keycap};
use crate::launcher_view::PhotoUse;

/// How long the card flashes white when a photo is taken.
const FLASH_DURATION: Duration = Duration::from_millis(150);
/// macOS's Privacy & Security → Camera.
const CAMERA_PRIVACY_URL: &str = "x-apple.systempreferences:com.apple.preference.security?Privacy_Camera";
const MENU_WIDTH: f32 = 260.;
const ROW_SELECTED_BG: u32 = 0xffffff26;
const BACK_ICON: &[u8] = crate::home_tile_icons::line_icon!(r#"<path d="M15 5l-7 7 7 7"/>"#);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CameraAction {
    /// The current frame to the clipboard, no file.
    CopyPhoto,
    SavePhoto,
    Mirror,
    SwitchCamera,
    /// Instead of the photo actions while access is off.
    OpenPrivacySettings,
    /// Back to the launcher.
    Back,
}

impl CameraAction {
    fn keys(self) -> &'static [&'static str] {
        match self {
            CameraAction::CopyPhoto | CameraAction::OpenPrivacySettings => &[KEY_ENTER],
            CameraAction::SavePhoto => &["⌘", "S"],
            CameraAction::Mirror => &["⌘", "M"],
            CameraAction::SwitchCamera => &["tab"],
            CameraAction::Back => &[KEY_ESCAPE],
        }
    }

    fn label(self, strings: &CameraStrings) -> &'static str {
        match self {
            CameraAction::CopyPhoto => strings.copy_photo,
            CameraAction::SavePhoto => strings.save_photo,
            CameraAction::Mirror => strings.mirror,
            CameraAction::SwitchCamera => strings.switch_camera,
            CameraAction::OpenPrivacySettings => strings.open_privacy,
            CameraAction::Back => strings.back,
        }
    }
}

impl CameraWindow {
    /// What can be done now, the Enter one first.
    fn actions(&self) -> Vec<CameraAction> {
        let mut actions = Vec::new();
        if self.is_live() {
            actions.extend([CameraAction::CopyPhoto, CameraAction::SavePhoto, CameraAction::Mirror]);
        } else if self.is_access_denied() {
            actions.push(CameraAction::OpenPrivacySettings);
        }
        if self.can_switch() {
            actions.push(CameraAction::SwitchCamera);
        }
        actions.push(CameraAction::Back);
        actions
    }

    pub(super) fn footer_hints(&self) -> Vec<Hint> {
        let strings = self.strings();
        let first = self.actions().into_iter().next().filter(|action| *action != CameraAction::Back);
        let mut hints: Vec<Hint> = first.map(|action| (action.keys(), action.label(strings))).into_iter().collect();
        hints.push((&["⌘", "K"], strings.actions));
        hints
    }

    /// Enter: the list's selected action, else the first.
    pub(super) fn run_primary(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let actions = self.actions();
        let action = match self.menu {
            Some(selected) => actions.get(selected).copied(),
            None => actions.first().copied(),
        };
        if let Some(action) = action {
            self.run(action, true, window, cx);
        }
    }

    /// `by_key`: pressed (a held key repeats), not clicked.
    pub(super) fn run(&mut self, action: CameraAction, by_key: bool, window: &mut Window, cx: &mut Context<Self>) {
        if !self.actions().contains(&action) {
            return;
        }
        self.menu = None;
        match action {
            CameraAction::CopyPhoto => self.take_photo(PhotoUse::Copy, by_key, cx),
            CameraAction::SavePhoto => self.take_photo(PhotoUse::Save, by_key, cx),
            CameraAction::Mirror => {
                self.mirrored = !self.mirrored;
                if let Some(preview) = &self.preview {
                    preview.set_mirrored(self.mirrored);
                }
                let (id, mirrored) = (self.cameras.get(self.index).map(|camera| camera.id.clone()), self.mirrored);
                let _ = self.launcher.update(cx, |launcher, _| id.map(|id| launcher.remember_camera(id, mirrored)));
            }
            CameraAction::SwitchCamera => {
                self.index = (self.index + 1) % self.cameras.len();
                self.start_camera(window, cx);
            }
            CameraAction::OpenPrivacySettings => {
                if let Err(error) = crate::app_launcher::open_url(CAMERA_PRIVACY_URL) {
                    eprintln!("cast: could not open the privacy settings: {error}");
                }
                return self.close(false, window, cx);
            }
            CameraAction::Back => return self.close(true, window, cx),
        }
        cx.notify();
    }

    fn take_photo(&mut self, photo_use: PhotoUse, by_key: bool, cx: &mut Context<Self>) {
        let Some(preview) = self.preview.as_ref().filter(|_| !(by_key && self.awaits_key_release)) else {
            return;
        };
        if let Err(error) = preview.take_photo() {
            return eprintln!("cast: photo: {error}");
        }
        self.awaits_key_release = by_key;
        let _ = self.launcher.update(cx, |launcher, _| launcher.expect_photo(photo_use));
        self.is_flashing = true;
        self._flash_timer = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(FLASH_DURATION).await;
            let _ = this.update(cx, |this, cx| {
                this.is_flashing = false;
                cx.notify();
            });
        }));
    }

    pub(super) fn toggle_action_menu(&mut self, cx: &mut Context<Self>) {
        self.menu = if self.menu.is_some() { None } else { Some(0) };
        cx.notify();
    }

    pub(super) fn move_in_action_menu(&mut self, delta: isize, cx: &mut Context<Self>) {
        let count = self.actions().len() as isize;
        if let Some(selected) = &mut self.menu {
            *selected = (*selected as isize + delta).rem_euclid(count) as usize;
            cx.notify();
        }
    }

    /// The ⌘K list, above the footer on the right.
    pub(super) fn render_action_menu(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let selected = self.menu?;
        let colors = over_video_colors(&self.theme);
        let strings = self.strings();
        let rows = self.actions().into_iter().enumerate().map(|(index, action)| {
            div()
                .id(index)
                .flex()
                .items_center()
                .justify_between()
                .gap_3()
                .px_2()
                .py_1()
                .rounded(px(6.))
                .when(index == selected, |row| row.bg(rgba(ROW_SELECTED_BG)))
                .text_color(colors.text_primary)
                .child(action.label(strings))
                .child(div().flex().gap(px(4.)).children(action.keys().iter().map(|key| render_keycap(key, &colors))))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(cx.listener(move |this, _, window, cx| this.run(action, false, window, cx)))
        });
        Some(
            div()
                .absolute()
                .right(px(12.))
                .bottom(px(52.))
                .w(px(MENU_WIDTH))
                .p_1()
                .flex()
                .flex_col()
                .gap(px(2.))
                .rounded(px(10.))
                .border_1()
                .border_color(rgba(0xffffff33))
                .bg(rgba(BAR_BG))
                .text_size(colors.text_small())
                .children(rows)
                .into_any_element(),
        )
    }

    /// ‹ in the top-left corner: back to the launcher.
    pub(super) fn render_back_button(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let colors = over_video_colors(&self.theme);
        Some(
            div()
                .id("camera-back")
                .absolute()
                .top(px(10.))
                .left(px(10.))
                .size(px(22.))
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(rgba(BAR_BG))
                .child(svg().data(BACK_ICON).size(px(14.)).text_color(colors.text_primary))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(cx.listener(|this, _, window, cx| this.run(CameraAction::Back, false, window, cx)))
                .into_any_element(),
        )
    }
}
