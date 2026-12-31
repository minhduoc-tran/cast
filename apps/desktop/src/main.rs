mod ai_cleanup_panel;
mod ai_cleanup_strings;
mod ai_cleanup_window;
mod alias_strings;
mod app_icon_cache;
mod app_launcher;
mod app_update_strings;
mod bookmark_strings;
mod browser_search_engine;
mod calculation_detail_view;
mod camera_capture;
mod camera_panel;
mod camera_shutter_geometry;
mod camera_strings;
mod camera_window;
mod clip_action_menu;
mod clip_image_processing;
mod clip_thumbnail_cache;
mod clipboard_detail_panel;
mod clipboard_list_panel;
mod clipboard_strings;
mod command_hud_text;
mod command_icons;
mod emoji_grid_layout;
mod emoji_grid_panel;
mod emoji_strings;
mod extension_strings;
mod file_action_menu_view;
mod file_actions;
mod file_preview;
mod file_preview_view;
mod file_search_strings;
mod firefox_search_engine;
mod font_picker;
mod appearance_sliders;
mod global_hotkey_registration;
mod home_layout_resolution;
mod home_screen;
mod home_strings;
mod home_tile_clock_weather;
mod home_tile_icons;
mod home_tile_views;
mod hotkey_accelerator;
mod keycap_hint;
mod launcher_chrome;
mod launcher_layout;
mod launcher_theme;
mod launcher_theme_presets;
mod launcher_view;
mod list_wheel_scroll;
mod local_clock;
mod memory_relief;
mod motion;
mod notes_strings;
mod notes_window;
#[cfg(target_os = "macos")]
mod macos_app_icon;
#[cfg(target_os = "macos")]
mod macos_camera_devices;
#[cfg(target_os = "macos")]
mod macos_camera_frame_grabber;
#[cfg(target_os = "macos")]
mod macos_camera_preview;
#[cfg(target_os = "macos")]
mod macos_camera_session_setup;
#[cfg(target_os = "macos")]
mod macos_file_operations;
#[cfg(target_os = "macos")]
mod macos_folder_bookmark;
#[cfg(target_os = "macos")]
mod macos_open_with;
#[cfg(target_os = "macos")]
mod macos_glass_backdrop;
#[cfg(target_os = "macos")]
mod macos_window_glass;
#[cfg(target_os = "macos")]
mod macos_window_motion;
#[cfg(target_os = "macos")]
mod macos_hud_panel;
#[cfg(target_os = "macos")]
mod macos_login_item;
#[cfg(target_os = "macos")]
mod macos_menu_bar_item;
#[cfg(target_os = "macos")]
mod macos_native_window;
#[cfg(target_os = "macos")]
mod macos_reopen_events;
#[cfg(target_os = "macos")]
mod macos_paste_keystroke;
#[cfg(target_os = "macos")]
mod macos_pasteboard;
#[cfg(target_os = "macos")]
mod macos_running_apps;
mod plugin_install;
mod plugin_registry;
mod result_detail_panel;
mod result_icon;
mod result_list_panel;
mod result_row;
mod update_detail_view;
mod selection_motion;
mod running_app_strip;
mod running_apps;
mod search_bar;
mod search_scope_strings;
mod web_search_strings;
mod settings_appearance_tab;
mod settings_extensions_tab;
mod settings_files_tab;
mod settings_general_tab;
mod settings_home_tab;
mod settings_panel;
mod settings_slider;
mod system_permissions;
mod text_tooltip;
mod ui_strings;
mod welcome_panel;
mod welcome_strings;
mod welcome_window;

use gpui::{
    App, Bounds, KeyBinding, QuitMode, WindowBounds, WindowHandle, WindowKind, WindowOptions, prelude::*, px, size,
};
use gpui_ce_elements::editable_text::actions::{DEFAULT_INPUT_CONTEXT, default_bindings};

use launcher_layout::LauncherGeometry;
use launcher_view::{
    CopyFile, CopyPath, CopyWithoutPasting, DeleteAllClips, DeleteClip, LAUNCHER_KEY_CONTEXT, LauncherView,
    OpenInTerminal, OpenWith, NameBookmark, QuickLook, QuitLauncher, SetAlias, ToggleActions, ToggleBookmark,
    ToggleSettings,
};

fn main() {
    let app = gpui_platform::application().with_quit_mode(QuitMode::LastWindowClosed);
    app.run(|cx| {
        // gpui_ce_macos 0.3.0 deadlocks if open_window runs inside this callback.
        cx.spawn(async move |cx| cx.update(open_launcher_window)).detach();
    });
}

fn open_launcher_window(cx: &mut App) {
    #[cfg(target_os = "macos")]
    cx.set_reduce_motion(macos_native_window::reduce_motion());
    cx.bind_keys(default_bindings().as_keybindings(Some(DEFAULT_INPUT_CONTEXT)));
    cx.bind_keys([
        KeyBinding::new("cmd-,", ToggleSettings, Some(LAUNCHER_KEY_CONTEXT)),
        KeyBinding::new("cmd-q", QuitLauncher, Some(LAUNCHER_KEY_CONTEXT)),
        KeyBinding::new("cmd-enter", CopyWithoutPasting, Some(LAUNCHER_KEY_CONTEXT)),
        KeyBinding::new("ctrl-x", DeleteClip, Some(LAUNCHER_KEY_CONTEXT)),
        KeyBinding::new("ctrl-shift-x", DeleteAllClips, Some(LAUNCHER_KEY_CONTEXT)),
        KeyBinding::new("cmd-k", ToggleActions, Some(LAUNCHER_KEY_CONTEXT)),
        KeyBinding::new("cmd-o", OpenWith, Some(LAUNCHER_KEY_CONTEXT)),
        KeyBinding::new("cmd-shift-c", CopyPath, Some(LAUNCHER_KEY_CONTEXT)),
        KeyBinding::new("cmd-shift-f", CopyFile, Some(LAUNCHER_KEY_CONTEXT)),
        KeyBinding::new("cmd-t", OpenInTerminal, Some(LAUNCHER_KEY_CONTEXT)),
        KeyBinding::new("cmd-y", QuickLook, Some(LAUNCHER_KEY_CONTEXT)),
        KeyBinding::new("cmd-shift-a", SetAlias, Some(LAUNCHER_KEY_CONTEXT)),
        KeyBinding::new("cmd-d", ToggleBookmark, Some(LAUNCHER_KEY_CONTEXT)),
        KeyBinding::new("cmd-shift-d", NameBookmark, Some(LAUNCHER_KEY_CONTEXT)),
    ]);
    cx.bind_keys(camera_window::camera_key_bindings());
    cx.bind_keys(notes_window::notes_key_bindings());

    // Always full size: with an empty query only the bar is drawn and the rest
    // of the transparent window shows nothing, so typing never resizes it.
    let bounds = Bounds::centered(
        None,
        size(px(LauncherGeometry::MEDIUM.width), px(LauncherGeometry::MEDIUM.height)),
        cx,
    );

    #[allow(unused_mut)]
    let mut options = WindowOptions {
        show: !cfg!(target_os = "macos"),
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        titlebar: None,
        // A non-activating panel on every Space, like Spotlight's: it comes up
        // over a full-screen app (a video) instead of switching Spaces.
        kind: WindowKind::PopUp,
        is_resizable: false,
        is_minimizable: false,
        ..Default::default()
    };
    // No window background at all: only the cards (and their glass) are visible.
    #[cfg(target_os = "macos")]
    {
        options.macos_window_background = gpui::MacosWindowBackground::Transparent;
    }

    let window_handle = match cx.open_window(options, |window, cx| {
        cx.new(|cx| LauncherView::new(window, cx))
    }) {
        Ok(handle) => handle,
        Err(error) => {
            eprintln!("cast: failed to open launcher window: {error:?}");
            cx.quit();
            return;
        }
    };

    #[cfg(target_os = "macos")]
    let _ = window_handle.update(cx, |view, window, _| setup_native_window(view, window));

    listen_for_hotkey(window_handle, cx);
    #[cfg(target_os = "macos")]
    start_menu_bar(window_handle, cx);
    #[cfg(target_os = "macos")]
    listen_for_reopen(window_handle, cx);
    // Activates the app *and* makes the window key (after the activation
    // policy change above), so the first hotkey press already hides it.
    let _ = window_handle.update(cx, |view, window, cx| view.show_launcher_or_welcome(window, cx));
    #[cfg(feature = "scroll-bench")]
    let _ = window_handle.update(cx, |view, window, cx| view.start_scroll_bench(window, cx));
    #[cfg(feature = "scroll-bench")]
    let _ = window_handle.update(cx, |view, window, cx| view.start_typing_bench(window, cx));
    #[cfg(feature = "scroll-bench")]
    let _ = window_handle.update(cx, |view, window, cx| view.start_notes_bench(window, cx));
}

/// Frameless window, glass under the cards, theme appearance, and no Dock
/// icon once the global hotkey can bring the launcher back.
#[cfg(target_os = "macos")]
fn setup_native_window(view: &mut LauncherView, window: &mut gpui::Window) {
    if let Err(error) = macos_native_window::set_app_icon() {
        eprintln!("cast: could not set the app icon: {error}");
    }
    if let Err(error) = macos_native_window::make_borderless(window) {
        eprintln!("cast: could not remove window frame: {error}");
    }
    if let Err(error) = macos_native_window::limit_drawable_count(window) {
        eprintln!("cast: could not limit drawables: {error}");
    }
    // On every Space already (a pop-up panel): only lowered from GPUI's
    // pop-up menu level, so that dialogs can come over it.
    if let Err(error) = macos_native_window::float_above_other_apps(window) {
        eprintln!("cast: could not float the launcher: {error}");
    }
    // Older macOS (< 26) has no NSGlassEffectView: cards stay plain translucent.
    if macos_glass_backdrop::is_liquid_glass_supported() {
        let tint = view.theme().glass_tint;
        match macos_glass_backdrop::GlassCards::install(window, tint) {
            Ok(glass_cards) => view.attach_glass_cards(glass_cards),
            Err(error) => eprintln!("cast: liquid glass unavailable: {error}"),
        }
    }
    view.apply_native_theme(window);
    if view.has_global_hotkey()
        && let Err(error) = macos_native_window::use_accessory_activation_policy()
    {
        eprintln!("cast: could not hide the Dock icon: {error}");
    }
}

/// Cast's icon in the menu bar; its menu's clicks go to the launcher.
#[cfg(target_os = "macos")]
fn start_menu_bar(window_handle: WindowHandle<LauncherView>, cx: &mut App) {
    let (sender, clicks) = async_channel::unbounded();
    let _ = window_handle.update(cx, |view, _, _| {
        match macos_menu_bar_item::MenuBarItem::install(sender, view.settings().language) {
            Ok(item) => {
                view.attach_menu_bar(item);
                // Reachable from the menu bar: no Dock icon, even without a hotkey.
                if let Err(error) = macos_native_window::use_accessory_activation_policy() {
                    eprintln!("cast: could not hide the Dock icon: {error}");
                }
            }
            Err(error) => eprintln!("cast: no menu bar icon: {error}"),
        }
    });
    cx.spawn(async move |cx| {
        while let Ok(click) = clicks.recv().await {
            let _ = window_handle.update(cx, |view, window, cx| view.on_menu_bar_click(click, window, cx));
        }
    })
    .detach();
}

/// Cast.app opened again while it runs in the background (Finder, Spotlight,
/// Launchpad): the launcher comes up, like Raycast.
#[cfg(target_os = "macos")]
fn listen_for_reopen(window_handle: WindowHandle<LauncherView>, cx: &mut App) {
    let (sender, reopened) = async_channel::unbounded();
    match macos_reopen_events::listen_for_reopen(sender) {
        // Needed for as long as the app runs.
        Ok(handler) => std::mem::forget(handler),
        Err(error) => {
            eprintln!("cast: reopening will not show the launcher: {error}");
            return;
        }
    }
    cx.spawn(async move |cx| {
        while reopened.recv().await.is_ok() {
            let _ = window_handle.update(cx, |view, window, cx| view.on_reopen(window, cx));
        }
    })
    .detach();
}

/// Global hotkey presses: show/hide the launcher, or open the clipboard history.
fn listen_for_hotkey(window_handle: WindowHandle<LauncherView>, cx: &mut App) {
    let presses = global_hotkey_registration::hotkey_presses();
    cx.spawn(async move |cx| {
        while let Ok(id) = presses.recv().await {
            let _ = window_handle.update(cx, |view, window, cx| view.on_global_hotkey(id, window, cx));
        }
    })
    .detach();
}
