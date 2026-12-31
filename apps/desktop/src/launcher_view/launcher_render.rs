//! Drawing the launcher: the search bar, then the result panels, the
//! settings card or the home tiles, on a transparent root (only the cards
//! are visible).

use gpui::{Context, MouseButton, Window, div, prelude::*, px};
use gpui_ce_elements::editable_text::actions::{Enter, Escape, NavDown, NavLeft, NavRight, NavUp};

use super::{
    CopyFile, CopyPath, CopyWithoutPasting, DeleteClip, LAUNCHER_KEY_CONTEXT, LauncherMode, LauncherView,
    DeleteAllClips, NameBookmark, OpenInTerminal, OpenWith, QuickLook, QuitLauncher, SetAlias, ToggleActions,
    ToggleBookmark, ToggleSettings,
};
use crate::bookmark_strings::BookmarkStrings;
use crate::clip_action_menu::ClipAction;
use crate::file_action_menu_view::{FileActionMenuProps, render_file_action_menu};
use crate::file_actions::FileAction;
use crate::result_detail_panel::detail_icon_size;
use crate::result_icon::render_hit_icon;
use crate::home_screen::{HomeScreenProps, render_home_screen};
use crate::launcher_layout::LAUNCHER_PADDING;
use crate::launcher_theme::LauncherTheme;
use crate::result_detail_panel::{ResultDetailProps, render_result_detail_panel};
use crate::running_app_strip::render_running_app_strip;
use crate::result_list_panel::{ResultListProps, render_result_list_panel, scroll_offset_to_show, visible_row_count};
use crate::command_icons::scope_icon;
use crate::search_bar::{ScopeChip, SearchBarProps, render_search_bar};
use crate::search_scope_strings::ScopeStrings;
use crate::settings_extensions_tab::ExtensionsStatus;
use crate::settings_panel::{SettingsPanelProps, render_settings_panel};
use crate::ui_strings::UiStrings;

impl LauncherView {
    pub(super) fn selection_frame(&mut self, window: &Window, cx: &gpui::App) -> crate::selection_motion::SelectionFrame {
        if cx.reduce_motion() {
            self.selection_motion.reset();
        }
        let (frame, active) = self.selection_motion.sample(self.selected_index, self.scroll_offset, std::time::Instant::now());
        if active {
            window.request_animation_frame();
        } else {
            self.selection_motion.reset();
        }
        frame
    }

    /// The prefix chip, in the main search only; while an alias is typed,
    /// the app or command it is for.
    fn scope_chip(&self, strings: &'static UiStrings) -> Option<ScopeChip> {
        if let Some(chip) = self.alias_chip(strings.language) {
            return Some(chip);
        }
        let scope = self.scope.filter(|_| self.mode == LauncherMode::Search)?;
        let scope_strings = ScopeStrings::for_language(strings.language);
        let placeholder = scope_strings.description(scope);
        Some(ScopeChip { glyph: scope_icon(scope).0, label: scope_strings.chip(scope).into(), placeholder })
    }

    /// `@bookmark` in the main search: rows show their bookmarks' names.
    fn is_bookmark_scope(&self) -> bool {
        self.mode == LauncherMode::Search && self.scope == Some(cast_engine::SearchScope::Bookmarks)
    }

    /// `is_scoped_to_files`: `@file` / `@folder` / `@recent` typed (an
    /// empty list then reads as in file search).
    fn render_result_panels(
        &mut self,
        is_scoped_to_files: bool,
        window: &Window,
        theme: &LauncherTheme,
        strings: &'static UiStrings,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let visible_rows = visible_row_count(theme.font_size, theme.inner_gap, &theme.geometry);
        // A bigger font can leave the selection below the (now shorter) list.
        self.scroll_offset = scroll_offset_to_show(self.selected_index, self.scroll_offset, visible_rows);
        let selection = self.selection_frame(window, cx);
        // Only the rows on screen need icons; the selection is always one of them.
        let missing = self.icon_cache.start_missing(self.results.iter().skip(self.scroll_offset).take(visible_rows));
        self.load_missing_icons(missing, cx);
        // The "Open With" list's app icons, while it shows.
        let app_icons: Vec<_> = match &self.file_action_menu {
            Some(menu) if menu.app_selected.is_some() => {
                let size = crate::file_action_menu_view::open_with_icon_size(theme);
                menu.apps.iter().map(|app| self.icon_cache.app_icon(&app.path, size)).collect()
            }
            _ => Vec::new(),
        };
        let selected = self.results.get(self.selected_index);
        let web_engine = self.web_search_target().name;
        let empty_message = if self.is_file_mode() || is_scoped_to_files {
            self.file_search_empty_message(strings)
        } else if self.is_bookmark_scope() && self.engine.bookmarks().is_empty() {
            BookmarkStrings::for_language(strings.language).empty.into()
        } else {
            strings.no_results.into()
        };

        div()
            .flex_1()
            .min_h_0()
            .flex()
            .gap(px(theme.inner_gap))
            .child(render_result_list_panel(ResultListProps {
                results: &self.results,
                plugin_install: self.plugin_install.clone().updating_cast(self.app_update.is_installing),
                selection,
                scroll_offset: self.scroll_offset,
                visible_rows,
                armed_command: self.armed_command,
                armed_trash: self.armed_trash.as_deref(),
                can_paste: self.can_paste(),
                empty_message,
                web_engine: &web_engine,
                aliases: self.engine.aliases(),
                bookmarks: self.is_bookmark_scope().then(|| self.engine.bookmarks()),
                running_apps: &self.running_apps,
                is_typing_alias: self.name_edit.is_some(),
                is_alias_mode: self.is_alias_mode(),
                icons: &self.icon_cache,
                on_click: Self::row_click_handler(cx),
                on_scroll: Self::list_scroll_handler(cx),
                theme,
                strings,
            }))
            .child(match (&self.file_action_menu, selected) {
                (Some(menu), Some(hit)) => render_file_action_menu(FileActionMenuProps {
                    hit,
                    title: self.hit_title(hit).into(),
                    menu,
                    icon: render_hit_icon(hit, &self.icon_cache, detail_icon_size(theme)),
                    app_icons,
                    is_trash_armed: crate::plugin_install::is_removal_armed(hit, self.armed_trash.as_deref()),
                    is_bookmarked: self.engine.bookmarks().contains(hit),
                    can_paste: self.can_paste(),
                    language: self.settings.language,
                    theme,
                })
                .into_any_element(),
                _ => render_result_detail_panel(ResultDetailProps {
                    selected,
                    file_preview: selected.and_then(|hit| hit.as_file()).and_then(|file| self.file_previews.get(file)),
                    armed_command: self.armed_command,
                    web_engine: &web_engine,
                    alias: selected.and_then(|hit| self.engine.aliases().of(hit)),
                    bookmark: selected.and_then(|hit| self.engine.bookmarks().get(hit)),
                    is_alias_mode: self.is_alias_mode(),
                    icons: &self.icon_cache,
                    theme,
                    strings,
                })
                .opacity(selection.detail_opacity)
                .into_any_element(),
            })
    }
}

impl Render for LauncherView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Hidden: draw nothing, so the frame left on screen is empty (see
        // `hide_launcher`, which shrinks the window right after).
        if !self.is_visible {
            return div().into_any_element();
        }
        let theme = self.theme();
        let icon_sizes = [
            crate::result_row::row_icon_size(theme.font_size),
            theme.geometry.running_app_icon_size,
            detail_icon_size(&theme),
        ];
        for image in self.icon_cache.configure(window.scale_factor(), icon_sizes) {
            let _ = window.drop_image(image);
        }
        let strings = UiStrings::for_language(self.settings.language);
        let shows_results = !self.is_settings_open && (self.is_expanded || self.is_file_mode());
        if shows_results && self.file_action_menu.is_none() {
            self.request_file_preview(cx);
        }

        let running_apps = self.shows_running_apps().then(|| {
            let missing = self.icon_cache.start_missing(self.running_apps.strip());
            self.load_missing_icons(missing, cx);
            let view = cx.weak_entity();
            let on_click = move |index, window: &mut Window, cx: &mut gpui::App| {
                let _ = view.update(cx, |this, cx| this.switch_to_running_app(index, window, cx));
            };
            render_running_app_strip(self.running_apps.strip(), &self.icon_cache, &theme, on_click).into_any_element()
        });
        let search_bar = render_search_bar(
            SearchBarProps {
                query_input: &self.query_input,
                theme: &theme,
                strings,
                settings_title: self.is_settings_open.then_some(strings.settings_title),
                is_clipboard_mode: self.is_clipboard_mode(),
                is_emoji_mode: self.is_emoji_mode(),
                is_file_mode: self.is_file_mode(),
                is_alias_mode: self.is_alias_mode(),
                chip: self.scope_chip(strings),
                trailing: running_apps,
            },
            cx.listener(|this, _, window, cx| this.toggle_settings(window, cx)),
        )
        .into_any_element();
        let body = if self.is_settings_open {
            let extension_rows = self.extension_rows(detail_icon_size(&theme), cx);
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
                file_scan: self.file_scan_status(),
                extensions: ExtensionsStatus {
                    rows: extension_rows,
                    progress: self.plugin_install.clone(),
                    registry: self.registry_status,
                    armed: self.armed_trash.as_deref(),
                },
                notice: self.settings_notice,
                focus: &self.settings_focus,
                theme: &theme,
                strings,
            };
            Some(render_settings_panel(props, cx).into_any_element())
        } else if self.is_emoji_mode() {
            self.render_emoji_picker(&theme, cx)

        } else if self.is_clipboard_mode() {
            Some(self.render_clipboard_panels(&theme, strings, window, cx).into_any_element())
        } else if let Some(update) = self.cast_update().cloned() {
            Some(self.render_cast_update(&update, &theme, cx))
        } else if self.is_expanded {
            let is_scoped_to_files = self.is_scoped_to_files(cx);
            Some(self.render_result_panels(is_scoped_to_files, window, &theme, strings, cx).into_any_element())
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

        let panel_id = match self.mode {
            _ if self.is_settings_open => "settings",
            LauncherMode::Search if self.cast_update().is_some() => "cast-update",
            LauncherMode::Search if self.is_expanded => "results",
            LauncherMode::Search => "home",
            LauncherMode::Clipboard { .. } => "clipboard",
            LauncherMode::Emoji => "emoji",
            LauncherMode::Files => "files",
            LauncherMode::Aliases => "aliases",
        };
        let body = body.map(|content| {
            let panel = div().flex().flex_col().flex_1().min_h_0().child(content);
            crate::motion::reveal(panel, panel_id)
        });

        // Keep the unused part of the window clear below the search field.
        let root = div()
            .key_context(LAUNCHER_KEY_CONTEXT)
            .size_full()
            .flex()
            .flex_col()
            .gap(px(theme.inner_gap))
            .p(px(LAUNCHER_PADDING))
            .text_color(theme.text_primary)
            .when_some(theme.font_family.clone(), |root, family| root.font_family(family))
            // The cards stop this, so it only fires on the transparent area around them.
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, window, cx| this.dismiss_launcher(window, cx)))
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
            .on_key_down(cx.listener(|this, event, window, cx| this.on_running_app_key(event, window, cx)))
            .on_action(cx.listener(|this, _: &ToggleSettings, window, cx| this.toggle_settings(window, cx)))
            .on_action(cx.listener(|_, _: &QuitLauncher, _, cx| cx.quit()))
            .on_action(cx.listener(|this, _: &CopyWithoutPasting, window, cx| {
                if this.is_settings_open || this.name_edit.is_some() {
                    return;
                }
                if this.is_clipboard_mode() {
                    this.use_selected_clip(false, window, cx);
                } else if this.is_emoji_mode() {
                    this.use_selected_emoji(false, window, cx);
                } else if this.selected_file().is_some() {
                    this.run_file_action(FileAction::RevealInFinder, window, cx);
                } else {
                    this.use_selected_answer(false, window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &DeleteClip, window, cx| {
                // The list is hidden under the settings card.
                if this.is_clipboard_mode() && !this.is_settings_open {
                    this.run_clip_action(ClipAction::Delete, window, cx);
                } else if this.is_alias_mode() && !this.is_settings_open && this.name_edit.is_none() {
                    this.remove_selected_alias(cx);
                } else {
                    this.uninstall_selected_extension(window, cx);
                    this.run_file_action_key(FileAction::MoveToTrash, window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &ToggleActions, _, cx| {
                if this.is_settings_open {
                } else if this.is_clipboard_mode() {
                    this.toggle_clip_action_menu(cx);
                } else {
                    this.toggle_file_action_menu(cx);
                }
            }))
            .on_action(cx.listener(|this, _: &DeleteAllClips, window, cx| {
                if this.is_clipboard_mode() && !this.is_settings_open {
                    this.run_clip_action(ClipAction::DeleteAll, window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &OpenWith, window, cx| this.run_file_action_key(FileAction::OpenWith, window, cx)))
            .on_action(cx.listener(|this, _: &CopyPath, window, cx| this.run_file_action_key(FileAction::CopyPath, window, cx)))
            .on_action(cx.listener(|this, _: &CopyFile, window, cx| this.run_file_action_key(FileAction::CopyFile, window, cx)))
            .on_action(cx.listener(|this, _: &OpenInTerminal, window, cx| {
                this.run_file_action_key(FileAction::OpenInTerminal, window, cx)
            }))
            .on_action(cx.listener(|this, _: &QuickLook, window, cx| this.run_file_action_key(FileAction::QuickLook, window, cx)))
            .on_action(cx.listener(|this, _: &SetAlias, _, cx| this.start_alias_edit(cx)))
            .on_action(cx.listener(|this, _: &ToggleBookmark, window, cx| this.toggle_selected_bookmark(window, cx)))
            .on_action(cx.listener(|this, _: &NameBookmark, _, cx| this.start_bookmark_rename(cx)))
            .when(theme.is_glass, |root| root.child(theme.glass_background(self.card_surface())))
            .child(search_bar)
            .children(body);
        // macOS animates the entire native content layer, including the glass.
        #[cfg(not(target_os = "macos"))]
        let root = crate::motion::reveal(root, "launcher-open");
        root.into_any_element()
    }
}
