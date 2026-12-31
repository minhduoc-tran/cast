//! The launcher: search bar on top, then either the result panels or the
//! settings card. Behaviour is split across the child modules; they share
//! this struct's private fields.

mod ai_cleanup_actions;
mod alias_actions;
mod alias_manager_actions;
mod app_update_actions;
mod cast_update_render;
mod update_prompts;
mod appearance_actions;
mod background_app_actions;
mod bookmark_actions;
mod camera_actions;
mod camera_photo_actions;
mod card_glass_sync;
mod clip_action_run;
mod clip_capture;
#[cfg(target_os = "macos")]
mod clip_paste;
mod clipboard_actions;
mod clipboard_render;
mod command_actions;
mod emoji_actions;
mod emoji_render;
mod file_action_run;
mod file_preview_actions;
mod file_search_actions;
mod file_settings_actions;
mod font_picker_actions;
mod home_actions;
mod home_settings_actions;
mod icon_load_actions;
mod launcher_render;
mod notes_actions;
mod plugin_actions;
#[cfg(feature = "scroll-bench")]
mod notes_bench_start;
mod running_app_actions;
#[cfg(feature = "scroll-bench")]
mod scroll_bench;
mod search_actions;
mod search_kept_while_hidden;
mod search_scope_actions;
mod settings_actions;
mod settings_reload_actions;
#[cfg(feature = "scroll-bench")]
mod typing_bench;
mod web_search_actions;
mod welcome_actions;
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
use cast_engine::{SearchEngine, SearchHit, SearchScope};

pub use camera_actions::PhotoUse;

/// Key context of the launcher root, for the bindings in `main`.
pub const LAUNCHER_KEY_CONTEXT: &str = "Launcher";

actions!(cast, [
    /// ⌘, : open or close the settings card.
    ToggleSettings,
    /// ⌘Q : quit for real (Esc and clicking away only hide the launcher).
    QuitLauncher,
    /// ⌘Enter in the clipboard history, the emoji picker or on an answer:
    /// copy only, no paste. On a file: show it in Finder.
    CopyWithoutPasting,
    /// ⌃X in the clipboard history: forget the selected clip. On a file:
    /// move it to the Trash (pressed twice).
    DeleteClip,
    /// ⌘K on a file, folder, app or command: its actions (see `file_actions`).
    ToggleActions,
    /// ⌘O / ⌘⇧C / ⌘⇧F / ⌘T / ⌘Y on a file or folder.
    OpenWith,
    CopyPath,
    CopyFile,
    OpenInTerminal,
    QuickLook,
    /// ⌘⇧A on an app or command: type a short name that finds it first.
    SetAlias,
    /// ⌘D on an app, command, file or folder: bookmark it, or not any more.
    ToggleBookmark,
    /// ⌘⇧D: type the name its bookmark is found by (bookmarks it too).
    NameBookmark,
    /// ⌃⇧X in the clipboard history: forget every clip (pressed twice).
    DeleteAllClips,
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
    /// Files and folders only (from its command; Esc goes back to the search).
    Files,
    /// Apps and commands, to give them aliases (from its command; Esc goes
    /// back to the search).
    Aliases,
}

pub struct LauncherView {
    query_input: Entity<EditableTextState>,
    engine: SearchEngine,
    plugin_install: crate::plugin_install::InstallProgress,
    registry_status: crate::plugin_registry::Status,
    /// While a name is typed in the bar: ⌘⇧A's alias, ⌘⇧D's bookmark name
    /// (see `alias_actions`).
    name_edit: Option<alias_actions::NameEdit>,
    /// The row to select again once the list refreshes (after an alias or
    /// a bookmark changed), instead of the first.
    reselect: Option<SearchHit>,
    /// A prefix turned into a chip in the search bar (`@app ` → "Apps"):
    /// the query input then holds only what follows it.
    scope: Option<SearchScope>,
    /// The default browser's search engine, when `[web]` follows it and it
    /// could be read (see `web_search_actions`).
    browser_search: Option<cast_config::SearchTarget>,
    /// When the file index was last filled; whether a scan is running, and
    /// the number of the latest one started (see `file_search_actions`).
    files_scanned_at: Option<std::time::Instant>,
    is_scanning_files: bool,
    file_scan_generation: u64,
    /// From the last scan: folders macOS wouldn't let it read, and folders
    /// in the settings that no longer exist.
    unreadable_file_roots: Vec<PathBuf>,
    missing_file_folders: Vec<String>,
    /// The folder picker (Settings → Files) is up: losing focus to it must
    /// not hide the launcher.
    is_picking_folder: bool,
    /// What the last few selected files look like inside (the right card).
    file_previews: crate::file_preview::FilePreviewCache,
    /// `bookmarks.db` next to the config file; `None` if it couldn't be
    /// opened (bookmarks then can't be added).
    bookmark_store: Option<cast_storage::BookmarkStore>,
    /// Apps with a Dock icon, read each time the launcher shows.
    running_apps: crate::running_apps::RunningApps,
    /// The ⌘K menu of the selected row (file, app or command), while open.
    file_action_menu: Option<crate::file_actions::FileActionMenu>,
    /// The file the first ⌃X armed for the Trash, and whether ⌃X has been
    /// let go since (a held key repeats; a repeat is no second press).
    armed_trash: Option<PathBuf>,
    trash_key_released_since_arm: bool,
    /// Apps, built-in commands and files (or files only, in file search),
    /// best match first.
    results: Vec<SearchHit>,
    selected_index: usize,
    selection_motion: crate::selection_motion::SelectionMotion,
    /// Index of the first visible row in the result list.
    scroll_offset: usize,
    /// Wheel and trackpad scrolling over the list not yet worth a whole row.
    wheel_rows: crate::list_wheel_scroll::WheelRows,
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
    /// The focused field when the launcher was invoked from our own Notes window.
    notes_paste_target: Option<(gpui::WindowHandle<crate::notes_window::NotesWindow>, FocusHandle)>,
    /// `Open Camera`'s window, while open (see `camera_window`).
    camera_window: Option<gpui::WindowHandle<crate::camera_window::CameraWindow>>,
    /// The camera's events and photos (made on first use), and what each
    /// photo asked for is for, oldest first (see `camera_actions`).
    camera_events: Option<camera_actions::CameraEvents>,
    pending_photos: std::collections::VecDeque<camera_actions::PhotoUse>,
    /// ⌘M's choice and the camera last opened, kept while cast runs.
    camera_mirrored: bool,
    last_camera_id: Option<String>,
    /// The camera window's width when it last closed; until then, as wide
    /// as the launcher's cards, like Raycast's camera.
    camera_window_width: Option<f32>,
    /// `Notes`'s window, while open (see `notes_window`), and where it was
    /// when it last closed (it opens there again).
    notes_window: Option<gpui::WindowHandle<crate::notes_window::NotesWindow>>,
    notes_window_bounds: Option<gpui::Bounds<gpui::Pixels>>,
    /// Whether its navigation column was hidden, for the next time.
    notes_nav_collapsed: bool,
    notes_list_collapsed: bool,
    /// How the notes window showed its note when it last closed.
    notes_editor_mode: crate::notes_window::EditorMode,
    /// The notebooks folded in the notes window's tree, for this session.
    notes_collapsed_notebooks: std::collections::HashSet<i64>,
    /// The notes window's dragged list width, for this session.
    notes_list_width: Option<f32>,
    /// The selected clip's ⌘K menu, while open.
    clip_action_menu: Option<crate::clip_action_menu::ClipActionMenu>,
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
    /// First launch: the welcome window comes up in place of the launcher.
    is_welcome_pending: bool,
    #[cfg(target_os = "macos")]
    menu_bar: Option<crate::macos_menu_bar_item::MenuBarItem>,
    welcome_window: Option<gpui::WindowHandle<crate::welcome_window::WelcomeWindow>>,
    /// The "Clean Up" review window, while it is open.
    ai_cleanup_window: Option<gpui::WindowHandle<crate::ai_cleanup_window::AiCleanupWindow>>,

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
    /// The surface the glass was last laid out for, to tell a panel opening from the bar.
    #[cfg(target_os = "macos")]
    shown_surface: std::cell::Cell<crate::launcher_layout::CardSurface>,

    /// Live values of the home tiles, refreshed while they're on screen.
    home_status: HomeStatus,
    home_snapshot_in_flight: bool,
    home_snapshot_loaded: bool,
    last_costly_read: Option<std::time::Instant>,
    /// When the launcher was put away with its search kept (see `search_kept_while_hidden`).
    dismissed_at: Option<std::time::Instant>,
    /// The minute the clock tile last drew, to redraw once per minute.
    shown_clock_minute: Option<u32>,
    weather_fetch: Option<home_actions::WeatherFetch>,
    keep_awake: KeepAwake,
    /// Settings → Home → weather city.
    weather_city_input: Entity<EditableTextState>,
    _home_refresh: Task<()>,
    /// Newer releases found and the install in progress (see `app_update_actions`).
    app_update: app_update_actions::AppUpdate,
    prompts: update_prompts::Prompts,
    _update_checks: Task<()>,
    _plugin_checks: Task<()>,
    #[cfg(target_os = "macos")]
    _plugin_watch: Task<()>,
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
        let (mut settings, settings_path, file_notice) = settings_actions::load_startup_settings();
        // No config file yet: the first launch, which opens on the welcome window.
        let is_first_launch = settings_path.as_ref().is_some_and(|path| !path.exists());
        let (hotkey, hotkey_notice) = settings_actions::start_global_hotkeys(&mut settings);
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
            let _ = view.update(cx, |this, cx| {
                this.intercept_settings_keystroke(&event.keystroke, window, cx);
                this.intercept_chip_backspace(&event.keystroke, cx);
            });
        });

        // Synchronous scan (~60-120 ms for ~100 apps) before the first frame.
        let mut engine = search_scope_actions::startup_engine(settings_path.as_deref(), &settings);
        let bookmark_store = bookmark_actions::open_bookmark_store(settings_path.as_deref(), &mut engine);

        window.focus(&query_input.focus_handle(cx), cx);
        Self::read_browser_search(settings.web.follows_browser(), cx);

        Self {
            query_input,
            engine,
            plugin_install: Default::default(),
            registry_status: Default::default(),
            bookmark_store,
            // Read in `show_launcher`, which runs right after.
            running_apps: Default::default(),
            name_edit: None,
            reselect: None,
            scope: None,
            browser_search: None,
            // Filled in the background, once needed (see `file_search_actions`).
            files_scanned_at: None,
            is_scanning_files: false,
            file_scan_generation: 0,
            unreadable_file_roots: Vec::new(),
            missing_file_folders: Vec::new(),
            is_picking_folder: false,
            file_previews: Default::default(),
            file_action_menu: None,
            armed_trash: None,
            trash_key_released_since_arm: false,
            results: Vec::new(),
            selected_index: 0,
            selection_motion: Default::default(),
            scroll_offset: 0,
            wheel_rows: Default::default(),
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
            notes_paste_target: None,
            camera_window: None,
            camera_events: None,
            pending_photos: Default::default(),
            camera_mirrored: true,
            last_camera_id: None,
            camera_window_width: None,
            notes_window: None,
            notes_window_bounds: None,
            notes_nav_collapsed: false,
            notes_list_collapsed: false,
            notes_editor_mode: Default::default(),
            notes_collapsed_notebooks: std::collections::HashSet::new(),
            notes_list_width: None,
            clip_action_menu: None,
            emoji_picker: None,
            recent_emojis: RecentEmojis::default(),
            settings,
            prompts: update_prompts::Prompts::load(settings_path.as_deref()),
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
            is_welcome_pending: is_first_launch,
            #[cfg(target_os = "macos")]
            menu_bar: None,
            welcome_window: None,
            ai_cleanup_window: None,
            is_visible: true,
            has_been_active_since_show: false,
            #[cfg(target_os = "macos")]
            full_window_frame: None,
            #[cfg(target_os = "macos")]
            glass_cards: None,
            #[cfg(target_os = "macos")]
            shown_surface: std::cell::Cell::new(crate::launcher_layout::CardSurface::BarOnly),
            home_status: HomeStatus::default(),
            home_snapshot_in_flight: false,
            home_snapshot_loaded: false,
            last_costly_read: None,
            dismissed_at: None,
            shown_clock_minute: None,
            weather_fetch: None,
            keep_awake: KeepAwake::new(),
            weather_city_input,
            _home_refresh: Self::start_home_refresh(cx),
            app_update: Default::default(),
            _update_checks: Self::start_update_checks(window, cx),
            _plugin_checks: Self::start_plugin_checks(window, cx),
            #[cfg(target_os = "macos")]
            _plugin_watch: Self::watch_plugins(window, cx),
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
        visible_row_count(theme.font_size, theme.inner_gap, &theme.geometry)
    }
}
