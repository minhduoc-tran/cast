//! Settings → Appearance: theme presets, the fine-tuning sliders, the font
//! name and Reset. Changes show at once; a slider saves when released.

use cast_config::{AppearanceOverrides, LauncherSize, ThemeId};
use gpui::{Context, Window};

use super::LauncherView;
use crate::appearance_sliders::AppearanceSlider;
use crate::settings_slider::{SliderEvent, SliderPhase};

impl LauncherView {
    /// Picking a preset takes its colours (overriding tint/text colour would
    /// hide the change); gap and font choices are kept.
    pub(crate) fn set_theme(&mut self, theme: ThemeId, window: &mut Window, cx: &mut Context<Self>) {
        self.settings.theme = theme;
        self.settings.appearance.clear_colors();
        self.fit_window_to_launcher_size(window, cx);
        self.apply_native_theme(window);
        self.persist_settings();
        cx.notify();
    }

    pub(crate) fn on_appearance_slider(
        &mut self,
        slider: AppearanceSlider,
        event: &SliderEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let theme = self.theme();
        slider.apply(event.value, &theme, &mut self.settings.appearance);
        self.apply_native_theme(window);
        if event.phase == SliderPhase::End {
            self.dragging_slider = None;
            self.persist_settings();
        } else {
            self.dragging_slider = Some(slider);
        }
        cx.notify();
    }

    /// Back to the preset as shipped: every override goes, the theme stays.
    pub(crate) fn reset_appearance(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.settings.appearance = AppearanceOverrides::default();
        self.apply_native_theme(window);
        self.fit_window_to_launcher_size(window, cx);
        self.persist_settings();
        cx.notify();
    }

    /// Small, medium or large: the window and the search bar grow together.
    /// Medium, the default, is left out of the file.
    pub(crate) fn set_launcher_size(&mut self, size: LauncherSize, window: &mut Window, cx: &mut Context<Self>) {
        let size = (size != LauncherSize::default()).then_some(size);
        if self.settings.appearance.size == size {
            return;
        }
        self.settings.appearance.size = size;
        // The glass follows once the window has its new size.
        self.fit_window_to_launcher_size(window, cx);
        self.persist_settings();
        cx.notify();
    }

    /// Empty means the system font.
    pub(super) fn set_font_name(&mut self, font_name: &str, cx: &mut Context<Self>) {
        let font_name = Some(font_name.trim()).filter(|name| !name.is_empty()).map(str::to_owned);
        if self.settings.appearance.font_name != font_name {
            self.settings.appearance.font_name = font_name;
            self.persist_settings();
            cx.notify();
        }
    }
}
