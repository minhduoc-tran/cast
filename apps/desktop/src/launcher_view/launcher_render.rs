//! Drawing the launcher: the search bar, then the result panels, the
//! settings card or the home tiles, on a transparent root (only the cards
//! are visible).

use gpui::{Context, MouseButton, Window, div, prelude::*, px};
use gpui_ce_elements::editable_text::actions::{Enter, Escape, NavDown, NavLeft, NavRight, NavUp};

use super::{CopyWithoutPasting, DeleteClip, LAUNCHER_KEY_CONTEXT, LauncherView, QuitLauncher, ToggleSettings};
use crate::home_screen::{HomeScreenProps, render_home_screen};
use crate::launcher_layout::LAUNCHER_PADDING;
use crate::launcher_theme::LauncherTheme;
use crate::result_detail_panel::{ResultDetailProps, render_result_detail_panel};
use crate::result_list_panel::{ResultListProps, render_result_list_panel, scroll_offset_to_show, visible_row_count};
use crate::search_bar::{SearchBarProps, render_search_bar};
use crate::settings_panel::{SettingsPanelProps, render_settings_panel};
use crate::ui_strings::UiStrings;

impl LauncherView {
    fn render_result_panels(&mut self, theme: &LauncherTheme, strings: &'static UiStrings) -> impl IntoElement {
        let visible_rows = visible_row_count(theme.font_size, theme.inner_gap);
        // A bigger font can leave the selection below the (now shorter) list.
        self.scroll_offset = scroll_offset_to_show(self.selected_index, self.scroll_offset, visible_rows);
        // Only the rows on screen need icons; the selection is always one of them.
        let visible_apps = self.results.iter().skip(self.scroll_offset).take(visible_rows);
        self.icon_cache.preload(visible_apps.filter_map(|hit| hit.as_app()));
        let selected = self.results.get(self.selected_index);

        div()
            .flex_1()
            .min_h_0()
            .flex()
            .gap(px(theme.inner_gap))
            .child(render_result_list_panel(ResultListProps {
                results: &self.results,
                selected_index: self.selected_index,
                scroll_offset: self.scroll_offset,
                visible_rows,
                armed_command: self.armed_command,
                can_paste: self.has_global_hotkey(),
                icons: &self.icon_cache,
                theme,
                strings,
            }))
            .child(render_result_detail_panel(ResultDetailProps {
                selected,
                armed_command: self.armed_command,
                icons: &self.icon_cache,
                theme,
                strings,
            }))
    }
}

impl Render for LauncherView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Hidden: draw nothing, so the frame left on screen is empty (see
        // `hide_launcher`, which shrinks the window right after).
        if !self.is_visible {
            return div().into_any_element();
        }
        let theme = self.theme();
        let strings = UiStrings::for_language(self.settings.language);

        let search_bar = render_search_bar(
            SearchBarProps {
                query_input: &self.query_input,
                theme: &theme,
                strings,
                is_settings_open: self.is_settings_open,
                is_clipboard_mode: self.is_clipboard_mode(),
                is_emoji_mode: self.is_emoji_mode(),
            },
            cx.listener(|this, _, window, cx| this.toggle_settings(window, cx)),
        )
        .into_any_element();
        let body = if self.is_settings_open {
            let home = self.home_layout();
            let props = SettingsPanelProps {
                settings: &self.settings,
                settings_path: self.settings_path.as_deref(),
                tab: self.settings_tab,
                recording_hotkey: self.recording_hotkey.as_ref().map(|recording| recording.target),
                dragging_slider: self.dragging_slider,
                font_filter_input: &self.font_filter_input,
                is_font_picker_open: self.is_font_picker_open,
                font_match_count: self.font_matches.len(),
                home: &home,
                weather_city_input: &self.weather_city_input,
                notice: self.settings_notice,
                focus: &self.settings_focus,
                theme: &theme,
                strings,
            };
            Some(render_settings_panel(props, cx).into_any_element())
        } else if self.is_emoji_mode() {
            self.render_emoji_picker(&theme, cx)
        } else if self.is_clipboard_mode() {
            Some(self.render_clipboard_panels(&theme, strings).into_any_element())
        } else if self.is_expanded {
            Some(self.render_result_panels(&theme, strings).into_any_element())
        } else if self.is_home_enabled() {
            let layout = self.home_layout().visible;
            let props = HomeScreenProps {
                layout: &layout,
                status: &self.home_status,
                theme: &theme,
                language: self.settings.language,
            };
            Some(render_home_screen(props, cx).into_any_element())
        } else {
            None
        };

        // No background here: only the cards are visible (see launcher_layout).
        div()
            .key_context(LAUNCHER_KEY_CONTEXT)
            .size_full()
            .flex()
            .flex_col()
            .gap(px(theme.inner_gap))
            .p(px(LAUNCHER_PADDING))
            .text_color(theme.text_primary)
            .when_some(theme.font_family.clone(), |root, family| root.font_family(family))
            // The cards stop this, so it only fires on the transparent area around them.
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, window, cx| this.hide_launcher(window, cx)))
            .capture_action(cx.listener(|this, _: &NavUp, _, cx| {
                this.move_selection(-1, cx);
                cx.stop_propagation();
            }))
            .capture_action(cx.listener(|this, _: &NavDown, _, cx| {
                this.move_selection(1, cx);
                cx.stop_propagation();
            }))
            // ← → move through the emoji grid instead of the caret.
            .capture_action(cx.listener(|this, _: &NavLeft, _, cx| {
                if this.is_emoji_mode() && !this.is_settings_open {
                    this.move_emoji_selection(false, -1, cx);
                    cx.stop_propagation();
                }
            }))
            .capture_action(cx.listener(|this, _: &NavRight, _, cx| {
                if this.is_emoji_mode() && !this.is_settings_open {
                    this.move_emoji_selection(false, 1, cx);
                    cx.stop_propagation();
                }
            }))
            .capture_action(cx.listener(|this, _: &Escape, window, cx| {
                this.dismiss(window, cx);
                cx.stop_propagation();
            }))
            .on_action(cx.listener(|this, _: &Enter, window, cx| this.launch_selected(window, cx)))
            .on_key_up(cx.listener(|this, event, _, _| this.on_key_released(event)))
            .on_action(cx.listener(|this, _: &ToggleSettings, window, cx| this.toggle_settings(window, cx)))
            .on_action(cx.listener(|_, _: &QuitLauncher, _, cx| cx.quit()))
            .on_action(cx.listener(|this, _: &CopyWithoutPasting, window, cx| {
                if this.is_settings_open {
                    return;
                }
                if this.is_clipboard_mode() {
                    this.use_selected_clip(false, window, cx);
                } else if this.is_emoji_mode() {
                    this.use_selected_emoji(false, window, cx);
                } else {
                    this.use_selected_answer(false, window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &DeleteClip, _, cx| {
                // The list is hidden under the settings card.
                if !this.is_settings_open {
                    this.delete_selected_clip(cx);
                }
            }))
            .child(search_bar)
            .children(body)
            .into_any_element()
    }
}
