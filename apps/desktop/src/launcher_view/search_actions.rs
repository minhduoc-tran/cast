//! Typing, moving the selection, opening the selected app or file or running
//! the selected command, Esc.

use std::rc::Rc;

use cast_engine::SearchHit;
use gpui::{Context, ScrollWheelEvent, Window, px};

use super::{LauncherMode, LauncherView};
use crate::app_launcher::open_path;
use crate::file_actions::FileAction;
use crate::list_wheel_scroll::{OnListScroll, scroll_list_window};
use crate::result_list_panel::{OnRowClick, row_pitch, scroll_offset_to_show};
use crate::ui_strings::command_language;

/// More than fit on screen; the list scrolls through them with ↑↓.
pub(super) const SEARCH_RESULT_LIMIT: usize = 50;

impl LauncherView {
    pub(super) fn on_query_changed(&mut self, query: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.selection_motion.reset();
        // A name being typed (⌘⇧A, ⌘⇧D): the list stays as it was.
        if self.name_edit.is_some() {
            return cx.notify();
        }
        if self.is_clipboard_mode() {
            return self.on_clip_query_changed(query, cx);
        }
        if self.is_emoji_mode() {
            return self.on_emoji_query_changed(query, cx);
        }
        if self.is_file_mode() {
            return self.on_file_query_changed(query, cx);
        }
        if self.is_alias_mode() {
            return self.on_alias_query_changed(query, cx);
        }

        if self.make_chip_from_typed(query, cx) {
            return;
        }
        let surface = self.card_surface();
        let query = self.full_query(query);
        // Apps open and quit while the launcher is up too (dots, the strip).
        self.running_apps.refresh_if_stale();
        let language = command_language(self.settings.language);
        self.results = self.engine.search(&query, SEARCH_RESULT_LIMIT, language);
        if !query.trim().is_empty() && !matches!(self.results.first(), Some(SearchHit::OpenUrl(_))) {
            self.scan_files_if_needed(cx);
        }
        self.file_action_menu = None;
        self.selected_index = self.take_reselect_index();
        self.disarm_command();
        self.scroll_offset = 0;

        if self.is_root_search(cx) {
            self.results = self.prompts.rows();
        }
        self.is_expanded = !query.trim().is_empty() || !self.results.is_empty();
        if self.card_surface() != surface {
            self.sync_card_glass(window, cx);
        }
        cx.notify();
    }

    pub(super) fn move_selection(&mut self, delta: isize, cx: &mut Context<Self>) {
        if self.name_edit.is_some() {
            return;
        }
        if self.is_emoji_mode() {
            return self.move_emoji_selection(true, delta, cx);
        }
        if self.move_in_file_action_menu(delta, cx) || self.move_in_clip_action_menu(delta, cx) {
            return;
        }
        let len = if self.is_clipboard_mode() { self.clip_results.len() } else { self.results.len() };
        if len == 0 {
            return;
        }
        self.disarm_command();
        let (old, old_offset) = (self.selected_index, self.scroll_offset);
        let len = len as isize;
        self.selected_index = (self.selected_index as isize + delta).rem_euclid(len) as usize;
        self.scroll_offset = scroll_offset_to_show(self.selected_index, self.scroll_offset, self.visible_rows());
        if old != self.selected_index && !cx.reduce_motion() {
            self.selection_motion.move_to(old, old_offset, self.selected_index, self.scroll_offset, std::time::Instant::now());
        }
        cx.notify();
    }

    /// What a wheel or trackpad scroll over the list calls.
    pub(super) fn list_scroll_handler(cx: &mut Context<Self>) -> OnListScroll {
        let view = cx.weak_entity();
        Rc::new(move |event, _, cx| {
            let _ = view.update(cx, |this, cx| this.scroll_list(event, cx));
        })
    }

    /// Scrolls the rows on screen, carrying the selection along when it would leave them.
    fn scroll_list(&mut self, event: &ScrollWheelEvent, cx: &mut Context<Self>) {
        let len = if self.is_clipboard_mode() { self.clip_results.len() } else { self.results.len() };
        let pitch = row_pitch(self.theme().font_size);
        // Positive y scrolls the content down, towards the list's start.
        let pixels = -f32::from(event.delta.pixel_delta(px(pitch)).y);
        let rows = self.wheel_rows.add(pixels, pitch);
        if rows == 0 {
            return;
        }
        let Some((offset, selected)) =
            scroll_list_window(self.scroll_offset, self.selected_index, len, self.visible_rows(), rows)
        else {
            return self.wheel_rows.reset();
        };
        self.selection_motion.reset();
        self.scroll_offset = offset;
        if selected != self.selected_index {
            self.disarm_command();
            self.selected_index = selected;
            // An open ⌘K menu belongs to the row that was selected.
            self.file_action_menu = None;
            self.clip_action_menu = None;
        }
        cx.notify();
    }

    /// What a click on a list row calls.
    pub(super) fn row_click_handler(cx: &mut Context<Self>) -> OnRowClick {
        let view = cx.weak_entity();
        Rc::new(move |index, window, cx| {
            let _ = view.update(cx, |this, cx| this.launch_clicked_row(index, window, cx));
        })
    }

    /// A click on row `index` of the list (results or clips): picks it and does what Enter does.
    pub(super) fn launch_clicked_row(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let len = if self.is_clipboard_mode() { self.clip_results.len() } else { self.results.len() };
        if index >= len || self.name_edit.is_some() || self.is_settings_open {
            return;
        }
        if index != self.selected_index {
            self.disarm_command();
            self.selected_index = index;
        }
        // An open ⌘K menu belongs to the row picked before.
        self.file_action_menu = None;
        self.clip_action_menu = None;
        // A click is a fresh press: a second one confirms an armed command, and a list it opens
        // takes the next Enter (the guards are for a held, auto-repeating Enter).
        self.enter_released_since_arm = true;
        self.enter_released_since_list_opened = true;
        self.launch_selected(window, cx);
        self.enter_released_since_arm = true;
        self.enter_released_since_list_opened = true;
        cx.notify();
    }

    pub(super) fn launch_selected(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // Enter in the settings card isn't "open the app"; in the font
        // picker's filter it picks the first match.
        if self.is_settings_open {
            if self.is_font_picker_open {
                self.pick_first_font_match(window, cx);
            }
            return;
        }
        if self.finish_name_edit(true, cx) {
            return;
        }
        // Holding the Enter that opened the list auto-repeats it.
        let is_list_mode =
            self.is_clipboard_mode() || self.is_emoji_mode() || self.is_file_mode() || self.is_alias_mode();
        if is_list_mode && !self.enter_released_since_list_opened {
            return;
        }
        if self.is_alias_mode() {
            return self.start_alias_edit(cx);
        }
        if self.run_clip_action_from_menu(window, cx) {
            return;
        }
        if self.is_clipboard_mode() {
            return self.use_selected_clip(true, window, cx);
        }
        if self.is_emoji_mode() {
            return self.use_selected_emoji(true, window, cx);
        }
        if self.run_file_action_from_menu(window, cx) {
            return;
        }
        match self.results.get(self.selected_index) {
            Some(hit @ SearchHit::App(app)) => match open_path(&app.path) {
                Ok(()) => {
                    let hit = hit.clone();
                    self.remember_opened(&hit, cx);
                    self.hide_launcher(window, cx);
                }
                Err(error) => eprintln!("cast: could not open {}: {error}", app.path.display()),
            },
            Some(SearchHit::InstallPlugin(plugin)) => self.install_plugin(plugin.clone(), window, cx),
            Some(SearchHit::Update(update)) => self.install_update(&update.clone(), window, cx),
            Some(SearchHit::Plugin(cmd)) => {
                match crate::app_launcher::open_with(cmd.url(), &cmd.app.path) {
                    Ok(()) => self.hide_launcher(window, cx),
                    Err(error) => eprintln!("cast: could not open {}: {error}", cmd.app.path.display()),
                }
            }
            Some(&SearchHit::Command(command)) => self.run_command(command, window, cx),
            Some(SearchHit::Calculation(_) | SearchHit::Text(_)) => self.use_selected_answer(true, window, cx),
            Some(SearchHit::File(_)) => self.run_file_action(FileAction::Open, window, cx),
            Some(&SearchHit::Scope(scope)) => self.use_scope(scope, cx),
            Some(SearchHit::OpenUrl(url)) => self.open_web_page(url.clone(), window, cx),
            Some(SearchHit::WebSearch(query)) => {
                let url = self.web_search_target().search_url(query);
                self.open_web_page(url, window, cx);
            }
            None => {}
        }
    }

    /// Enter (`paste`) or ⌘Enter on the calculator's row: the answer as typed
    /// back, without `,` grouping (`1500`, not `1,500`). On a bookmarked
    /// text: the text.
    pub(super) fn use_selected_answer(&mut self, paste: bool, window: &mut Window, cx: &mut Context<Self>) {
        let text = match self.results.get(self.selected_index) {
            Some(SearchHit::Calculation(calc)) => calc.raw.clone(),
            Some(SearchHit::Text(text)) => text.clone(),
            _ => return,
        };
        self.put_text_then_paste(&text, paste, window, cx);
    }

    /// Esc: first closes a ⌘K menu, then clears the query, then takes away a
    /// prefix chip, then leaves the emoji picker, file search or the
    /// clipboard history (if opened from its command), then hides the launcher.
    pub(super) fn dismiss(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.finish_name_edit(false, cx) {
            return;
        }
        if self.back_out_of_file_action_menu(cx) || self.close_clip_action_menu(cx) {
            return;
        }
        if !self.query_input.read(cx).as_str().is_empty() {
            // The text only: the chip stays for the next search.
            self.query_input.update(cx, |input, cx| input.emplace("", cx));
        } else if self.scope.is_some() {
            self.remove_chip(cx);
        } else if self.mode == (LauncherMode::Clipboard { via_hotkey: false }) {
            self.close_clipboard_history(window, cx);
        } else if self.is_emoji_mode() {
            self.close_emoji_picker(window, cx);
        } else if self.is_file_mode() {
            self.close_file_search(window, cx);
        } else if self.is_alias_mode() {
            self.close_alias_manager(window, cx);
        } else {
            self.hide_launcher(window, cx);
        }
    }

    /// Back to the plain search from any other mode (each is left only if
    /// it is the one on), before another opens or the launcher hides.
    pub(super) fn leave_every_mode(&mut self, cx: &mut Context<Self>) {
        self.leave_clipboard_mode(cx);
        self.leave_emoji_mode(cx);
        self.leave_file_mode(cx);
        self.leave_alias_mode(cx);
    }

    /// Empty, chip included.
    pub(super) fn clear_query(&mut self, cx: &mut Context<Self>) {
        self.scope = None;
        self.name_edit = None;
        self.query_input.update(cx, |input, cx| input.emplace("", cx));
    }
}
