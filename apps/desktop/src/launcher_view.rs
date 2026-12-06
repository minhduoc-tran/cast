//! The launcher: search bar on top, then either the result panels or the
//! settings card. Behaviour is split across the child modules; they share
//! this struct's private fields.

mod appearance_actions;
mod card_glass_sync;
mod clip_capture;
#[cfg(target_os = "macos")]
mod clip_paste;
mod clipboard_actions;
mod clipboard_render;
mod command_actions;
mod emoji_actions;
mod emoji_render;
mod font_picker_actions;
mod home_actions;
mod home_settings_actions;
mod launcher_render;
#[cfg(feature = "scroll-bench")]
mod scroll_bench;
mod search_actions;
mod settings_actions;
mod window_visibility;

use std::path::PathBuf;
#[cfg(target_os = "macos")]
use std::rc::Rc;

use cast_config::LauncherSettings;
use cast_system::KeepAwake;
use gpui::{Context, Entity, FocusHandle, Focusable, SharedString, Subscription, Task, Window, actions, prelude::*};
use gpui_ce_elements::editable_text::{EditableTextState, StringStorage, TextChanged};

use crate::app_icon_cache::AppIconCache;
use crate::clip_thumbnail_cache::ClipThumbnailCache;
use crate::global_hotkey_registration::{GlobalHotkeys, HotkeyTarget};
use crate::home_screen::HomeStatus;
use crate::appearance_sliders::AppearanceSlider;
use crate::launcher_theme::LauncherTheme;
#[cfg(target_os = "macos")]
use crate::macos_glass_backdrop::GlassCards;
use crate::result_list_panel::visible_row_count;
use crate::settings_panel::{SettingsNotice, SettingsTab};
use cast_clipboard::{ClipId, ClipboardHistory};
use cast_commands::CommandId;
use cast_emoji::RecentEmojis;
use cast_engine::{SearchEngine, SearchHit};

/// Key context of the launcher root, for the bindings in `main`.
pub const LAUNCHER_KEY_CONTEXT: &str = "Launcher";

actions!(cast, [
    /// ⌘, : open or close the settings card.
    ToggleSettings,
    /// ⌘Q : quit for real (Esc and clicking away only hide the launcher).
    QuitLauncher,
    /// ⌘Enter in the clipboard history, the emoji picker or on an answer:
    /// copy only, no paste.
    CopyWithoutPasting,
    /// ⌃X in the clipboard history: forget the selected clip.
    DeleteClip,
]);

/// What the bar searches and the panels list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LauncherMode {
    /// Apps and built-in commands.
    Search,
    /// The clipboard history. Opened by its hotkey, Esc hides the launcher;
    /// opened from the command, Esc goes back to the search.
    Clipboard { via_hotkey: bool },
    /// The emoji picker (from its command; Esc goes back to the search).
    Emoji,
}

pub struct LauncherView {
    query_input: Entity<EditableTextState>,
    engine: SearchEngine,
    /// Apps and built-in commands, best match first.
    results: Vec<SearchHit>,
    selected_index: usize,
    /// Index of the first visible row in the result list.
    scroll_offset: usize,
    /// A command that needs a second Enter to run (see `command_actions`),
    /// whether Enter has been let go since it armed, and the timer that
    /// disarms it.
    armed_command: Option<CommandId>,
    enter_released_since_arm: bool,
    /// `false` from the Enter that opened the clipboard history or emoji
    /// picker until it is let go: its key repeats must not paste.
    enter_released_since_list_opened: bool,
    _disarm_timer: Option<Task<()>>,
    /// The "Wi-Fi: On" pill after a command, made on first use, and the
    /// timer that hides it.
    #[cfg(target_os = "macos")]
    hud: Option<crate::macos_hud_panel::HudPanel>,
    _hud_timer: Option<Task<()>>,
    icon_cache: AppIconCache,
    /// `false` = bar only (empty query), `true` = bar + result panels.
    is_expanded: bool,
    mode: LauncherMode,
    /// Everything copied while cast runs (memory only), the clips matching
    /// the query, and the decoded previews of image clips on screen.
    clip_history: ClipboardHistory,
    clip_results: Vec<ClipId>,
    clip_thumbnails: ClipThumbnailCache,
    /// The pasteboard's change count when last read (see `clipboard_actions`).
    last_pasteboard_change: Option<isize>,
    _clipboard_watch: Task<()>,
    /// Waits for the previous app to come back, then types ⌘V.
    _paste_task: Option<Task<()>>,
    /// Only while the emoji picker is open.
    emoji_picker: Option<emoji_actions::EmojiPicker>,
    recent_emojis: RecentEmojis,

    settings: LauncherSettings,
    /// `None` when there is nowhere to save (no `$HOME`); changes still apply.
    settings_path: Option<PathBuf>,
    /// `None` if the OS refused to create the hotkey manager.
    hotkey: Option<GlobalHotkeys>,
    is_settings_open: bool,
    settings_tab: SettingsTab,
    /// The Appearance slider being dragged (previewed, saved on release).
    dragging_slider: Option<AppearanceSlider>,
    /// Settings → Appearance → Font: the picker's filter field, whether the
    /// picker is open, installed families (loaded on first open) and the
    /// families matching the filter.
    font_filter_input: Entity<EditableTextState>,
    is_font_picker_open: bool,
    font_families: Option<Vec<SharedString>>,
    font_matches: Vec<SharedString>,
    /// While recording, the old hotkey is unregistered and kept here.
    recording_hotkey: Option<RecordingHotkey>,
    settings_notice: Option<SettingsNotice>,
    /// Focused while settings are open, so typing doesn't edit the query.
    settings_focus: FocusHandle,

    /// `false` after Esc / launching / clicking away hid the app.
    is_visible: bool,
    /// Whether the window has had focus since it was last shown.
    has_been_active_since_show: bool,
    /// The window's real frame while it is shrunk away for being hidden.
    #[cfg(target_os = "macos")]
    full_window_frame: Option<objc2_foundation::NSRect>,
    /// Native glass under each card.
    #[cfg(target_os = "macos")]
    glass_cards: Option<Rc<GlassCards>>,

    /// Live values of the home tiles, refreshed while they're on screen.
    home_status: HomeStatus,
    home_snapshot_in_flight: bool,
    home_snapshot_loaded: bool,
    last_costly_read: Option<std::time::Instant>,
    /// The minute the clock tile last drew, to redraw once per minute.
    shown_clock_minute: Option<u32>,
    weather_fetch: Option<home_actions::WeatherFetch>,
    keep_awake: KeepAwake,
    /// Settings → Home → weather city.
    weather_city_input: Entity<EditableTextState>,
    _home_refresh: Task<()>,
    _subscriptions: Vec<Subscription>,
}

/// The hotkey freed while the settings card waits for a new chord.
struct RecordingHotkey {
    target: HotkeyTarget,
    suspended: Option<global_hotkey::hotkey::HotKey>,
}

impl LauncherView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let query_input = cx.new(|cx| EditableTextState::new(StringStorage::default(), cx));
        let (settings, settings_path, file_notice) = settings_actions::load_startup_settings();
        let (hotkey, hotkey_notice) = settings_actions::start_global_hotkeys(&settings);
        let settings_notice = file_notice.or(hotkey_notice);
        let font_filter_input = cx.new(|cx| EditableTextState::new(StringStorage::default(), cx));
        let weather_city = settings.home.weather_city.clone().unwrap_or_default();
        let weather_city_input = cx.new(|cx| {
            let mut input = EditableTextState::new(StringStorage::default(), cx);
            input.emplace(weather_city.as_str(), cx);
            input
        });
        let on_weather_city_changed = cx.subscribe(&weather_city_input, |this, input, _: &TextChanged, cx| {
            let city = input.read(cx).as_str().to_owned();
            this.set_weather_city(&city, cx);
        });

        let on_query_changed = cx.subscribe_in(&query_input, window, |this, input, _: &TextChanged, window, cx| {
            let query = input.read(cx).as_str().to_owned();
            this.on_query_changed(&query, window, cx);
        });
        let on_font_filter_changed = cx.subscribe(&font_filter_input, |this, _, _: &TextChanged, cx| {
            this.refresh_font_matches(cx);
            cx.notify();
        });
        // Clicking another app hides the launcher (see `on_window_activation_changed`).
        let hide_when_inactive =
            cx.observe_window_activation(window, |this, window, cx| this.on_window_activation_changed(window, cx));
        // Runs before key bindings, so the hotkey recorder sees chords like ⌘Q.
        let view = cx.weak_entity();
        let settings_keys = cx.intercept_keystrokes(move |event, window, cx| {
            let _ = view.update(cx, |this, cx| this.intercept_settings_keystroke(&event.keystroke, window, cx));
        });

        window.focus(&query_input.focus_handle(cx), cx);

        Self {
            query_input,
            // Synchronous scan (~60-120 ms for ~100 apps) before the first frame.
            engine: SearchEngine::from_installed_apps(),
            results: Vec::new(),
            selected_index: 0,
            scroll_offset: 0,
            armed_command: None,
            enter_released_since_arm: false,
            enter_released_since_list_opened: true,
            _disarm_timer: None,
            #[cfg(target_os = "macos")]
            hud: None,
            _hud_timer: None,
            icon_cache: AppIconCache::default(),
            is_expanded: false,
            mode: LauncherMode::Search,
            clip_history: ClipboardHistory::default(),
            clip_results: Vec::new(),
            clip_thumbnails: ClipThumbnailCache::default(),
            last_pasteboard_change: None,
            _clipboard_watch: Self::start_clipboard_watch(cx),
            _paste_task: None,
            emoji_picker: None,
            recent_emojis: RecentEmojis::default(),
            settings,
            settings_path,
            hotkey,
            is_settings_open: false,
            settings_tab: SettingsTab::default(),
            dragging_slider: None,
            font_filter_input,
            is_font_picker_open: false,
            font_families: None,
            font_matches: Vec::new(),
            recording_hotkey: None,
            settings_notice,
            settings_focus: cx.focus_handle(),
            is_visible: true,
            has_been_active_since_show: false,
            #[cfg(target_os = "macos")]
            full_window_frame: None,
            #[cfg(target_os = "macos")]
            glass_cards: None,
            home_status: HomeStatus::default(),
            home_snapshot_in_flight: false,
            home_snapshot_loaded: false,
            last_costly_read: None,
            shown_clock_minute: None,
            weather_fetch: None,
            keep_awake: KeepAwake::new(),
            weather_city_input,
            _home_refresh: Self::start_home_refresh(cx),
            _subscriptions: vec![
                on_query_changed,
                on_font_filter_changed,
                on_weather_city_changed,
                hide_when_inactive,
                settings_keys,
            ],
        }
    }

    /// The theme on screen: the preset plus the user's appearance overrides.
    pub fn theme(&self) -> LauncherTheme {
        LauncherTheme::resolve(&self.settings)
    }

    /// Result rows that fit with the current text size and card gap.
    fn visible_rows(&self) -> usize {
        let theme = self.theme();
        visible_row_count(theme.font_size, theme.inner_gap)
    }
}
