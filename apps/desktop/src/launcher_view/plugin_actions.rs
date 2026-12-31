//! Installing, updating, opening and uninstalling extensions, from the search results
//! or Settings → Extensions.

use cast_engine::{PluginOffer, SearchHit};
use gpui::{Context, Task, Window};
use cast_storage::{BookmarkKey, BookmarkKind};
use std::path::Path;
use std::time::Duration;

use super::{LauncherMode, LauncherView};
use crate::app_launcher::open_path;
use crate::default_extensions;
use crate::extension_strings::ExtensionStrings;
use crate::plugin_install::{self, InstallProgress, InstallState, installed_offer};
use crate::settings_extensions_tab::ExtensionRow;
use crate::settings_panel::SettingsTab;

/// The extension a row stands for, installed or not.
fn offer_of(hit: &SearchHit) -> Option<PluginOffer> {
    match hit {
        SearchHit::InstallPlugin(offer) => Some(offer.clone()),
        _ => installed_offer(hit),
    }
}

impl LauncherView {
    pub(super) fn start_plugin_checks(window: &mut Window, cx: &mut Context<Self>) -> Task<()> {
        cx.spawn_in(window, async move |this, cx| {
            loop {
                if this.update_in(cx, |this, window, cx| this.refresh_registry(window, cx)).is_err() {
                    return;
                }
                cx.background_executor().timer(Duration::from_secs(6 * 3600)).await;
            }
        })
    }

    /// What comes with Cast is installed at the first start that has it (see `default_extensions`).
    pub(super) fn install_default_extensions(settings_path: Option<&Path>, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(source), Some(root)) = (default_extensions::bundled(), cast_indexing::plugin_directory()) else { return };
        let Some(folder) = settings_path.and_then(Path::parent).map(Path::to_owned) else { return };
        let task = cx.background_executor().spawn(async move { (default_extensions::install_missing(&source, &root, &folder), root) });
        cx.spawn_in(window, async move |this, cx| {
            let (result, root) = task.await;
            let added = match result {
                Ok(added) if added.is_empty() => return,
                Ok(added) => added,
                Err(error) => return eprintln!("cast: default extensions: {error}"),
            };
            let _ = this.update_in(cx, |this, window, cx| {
                this.engine.refresh_plugins(&root);
                if added.iter().any(|id| id == default_extensions::QUICK_NOTES) {
                    this.move_notes_bookmark(&root.join("Quick Notes.app"));
                }
                this.sync_menu_bar_extensions();
                this.registry_changed(window, cx);
            });
        })
        .detach();
    }

    /// Notes was a command of Cast's until 0.1.56: a bookmark of it becomes one of the extension.
    fn move_notes_bookmark(&mut self, app: &Path) {
        let Some(store) = &self.bookmark_store else { return };
        let old = BookmarkKey { kind: BookmarkKind::Command, target: "OpenNotes".into() };
        let new = BookmarkKey { kind: BookmarkKind::App, target: app.to_string_lossy().into_owned() };
        match store.retarget(&old, &new).and_then(|()| store.list()) {
            Ok(saved) => self.engine.set_bookmarks(&saved),
            Err(error) => eprintln!("cast: could not move the Notes bookmark: {error}"),
        }
    }

    #[cfg(target_os = "macos")]
    pub(super) fn watch_plugins(window: &mut Window, cx: &mut Context<Self>) -> Task<()> {
        cx.spawn_in(window, async move |this, cx| {
            use notify::{RecursiveMode, Watcher};
            let Some(root) = cast_indexing::plugin_directory() else { return };
            let (tx, rx) = async_channel::bounded(1);
            let Ok(mut watcher) = notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
                if event.is_ok() { let _ = tx.try_send(()); }
            }) else { return };
            if std::fs::create_dir_all(&root).is_err() || watcher.watch(&root, RecursiveMode::Recursive).is_err() {
                return; // Opening the launcher also checks for changes.
            }
            while rx.recv().await.is_ok() {
                cx.background_executor().timer(Duration::from_millis(250)).await;
                let _ = rx.try_recv();
                let updated = this.update_in(cx, |this, window, cx| {
                    if !this.plugin_install.is_busy() && this.engine.refresh_plugins(&root) {
                        this.sync_menu_bar_extensions();
                        this.registry_changed(window, cx);
                        this.present_updates(false, window, cx);
                    }
                });
                if updated.is_err() { break; }
            }
        })
    }

    fn registry_changed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_visible && self.mode == LauncherMode::Search && self.name_edit.is_none()
            && self.file_action_menu.is_none() && !self.is_settings_open
        {
            let selected = self.results.get(self.selected_index).cloned();
            let query = self.query_input.read(cx).as_str().to_owned();
            self.on_query_changed(&query, window, cx);
            if let Some(index) = self.results.iter().position(|hit| Some(hit) == selected.as_ref()) {
                self.selected_index = index;
                self.scroll_offset = crate::result_list_panel::scroll_offset_to_show(index, 0, self.visible_rows());
            }
        }
        cx.notify();
    }

    pub(crate) fn refresh_registry(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        use crate::plugin_registry::{self, Status};
        if self.registry_status == Status::Refreshing { return; }
        self.registry_status = Status::Refreshing;
        cx.notify();
        let task = cx.background_executor().spawn(async { plugin_registry::refresh() });
        cx.spawn_in(window, async move |this, cx| {
            let result = task.await;
            let _ = this.update_in(cx, |this, window, cx| {
                this.registry_status = match result {
                    Ok(offers) => {
                        this.engine.set_plugin_catalog(offers);
                        this.registry_changed(window, cx);
                        Status::Ready
                    }
                    Err(err) => {
                        eprintln!("cast: registry: {err}");
                        Status::Offline
                    }
                };
                this.update_check_finished(window, cx);
                cx.notify();
            });
        }).detach();
    }

    pub(crate) fn install_plugin(&mut self, plugin: PluginOffer, window: &mut Window, cx: &mut Context<Self>) {
        if self.plugin_install.is_busy() || self.app_update.is_installing {
            return;
        }
        let Some(root) = cast_indexing::plugin_directory() else { return };
        self.plugin_install = InstallProgress::new(&plugin, InstallState::Installing);
        cx.notify();
        let item = plugin.clone();
        let task = cx.background_executor().spawn(async move { (plugin_install::install(&item, &root), root) });
        cx.spawn_in(window, async move |this, cx| {
            let (result, root) = task.await;
            let _ = this.update_in(cx, |this, window, cx| {
                this.engine.refresh_plugins(&root);
                this.plugin_install = match result {
                    Ok(()) => InstallProgress::default(),
                    Err(error) => {
                        eprintln!("cast: install {}: {error}", plugin.name);
                        if this.is_visible {
                            let strings = ExtensionStrings::for_language(this.settings.language);
                            let message = match error.kind() {
                                std::io::ErrorKind::AlreadyExists => strings.install_exists,
                                _ => strings.install_failed,
                            };
                            this.show_hud(message, cx);
                        }
                        InstallProgress::new(&plugin, InstallState::Failed)
                    }
                };
                this.refresh_extension_results(plugin, window, cx);
            });
        })
        .detach();
    }

    /// ⌃X (or its ⌘K row) on an installed extension: the first press arms, a
    /// second one uninstalls. Does nothing on any other row.
    pub(super) fn uninstall_selected_extension(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let offer = self.selected_hit_to_name().filter(|_| !self.is_alias_mode()).as_ref().and_then(installed_offer);
        if let Some(offer) = offer {
            self.uninstall_extension(offer, window, cx);
        }
    }

    /// Settings' button: each click is a separate press.
    pub(crate) fn click_uninstall_extension(&mut self, offer: PluginOffer, window: &mut Window, cx: &mut Context<Self>) {
        self.trash_key_released_since_arm = true;
        self.uninstall_extension(offer, window, cx);
        self.trash_key_released_since_arm = true;
    }

    fn uninstall_extension(&mut self, offer: PluginOffer, window: &mut Window, cx: &mut Context<Self>) {
        if self.plugin_install.is_busy() || self.app_update.is_installing {
            return;
        }
        let Some(path) = self.engine.installed_plugin(&offer).map(|app| app.path.clone()) else { return };
        if !self.confirm_removal(&path, cx) {
            return;
        }
        self.close_file_action_menu(cx);
        self.plugin_install = InstallProgress::new(&offer, InstallState::Removing);
        cx.notify();
        // In the background: a running extension gets a moment to quit.
        let item = offer.clone();
        let task = cx.background_executor().spawn(async move { (plugin_install::uninstall(&item, &path), path) });
        cx.spawn_in(window, async move |this, cx| {
            let (result, path) = task.await;
            let _ = this.update_in(cx, |this, window, cx| {
                let strings = ExtensionStrings::for_language(this.settings.language);
                this.plugin_install = InstallProgress::default();
                match result {
                    Ok(()) => {
                        this.engine.forget_app(&path);
                        this.show_hud(strings.hud_uninstalled, cx);
                    }
                    Err(error) => {
                        eprintln!("cast: uninstall {}: {error}", offer.name);
                        this.show_hud(strings.hud_uninstall_failed, cx);
                    }
                }
                this.refresh_extension_results(offer, window, cx);
                this.present_updates(false, window, cx);
            });
        })
        .detach();
    }

    /// From an update row, or Settings' Update button.
    pub(crate) fn update_extension(&mut self, offer: PluginOffer, window: &mut Window, cx: &mut Context<Self>) {
        if self.plugin_install.is_busy() || self.app_update.is_installing {
            return;
        }
        let Some(path) = self.engine.installed_plugin(&offer).map(|app| app.path.clone()) else { return };
        self.plugin_install = InstallProgress::new(&offer, InstallState::Updating);
        cx.notify();
        let item = offer.clone();
        let task = cx.background_executor().spawn(async move { (plugin_install::update(&item, &path), path) });
        cx.spawn_in(window, async move |this, cx| {
            let (result, path) = task.await;
            let _ = this.update_in(cx, |this, window, cx| {
                let strings = ExtensionStrings::for_language(this.settings.language);
                this.plugin_install = InstallProgress::default();
                if let Some(root) = path.parent() {
                    this.engine.refresh_plugins(root);
                }
                let message = match result {
                    Ok(()) => strings.hud_updated,
                    Err(error) => {
                        eprintln!("cast: update {}: {error}", offer.name);
                        strings.hud_update_failed
                    }
                };
                this.show_hud(message, cx);
                this.refresh_extension_results(offer, window, cx);
                this.present_updates(false, window, cx);
            });
        })
        .detach();
    }

    pub(crate) fn open_extension(&mut self, offer: PluginOffer, window: &mut Window, cx: &mut Context<Self>) {
        if self.plugin_install.is_busy() || self.app_update.is_installing {
            return;
        }
        let Some(app) = self.engine.installed_plugin(&offer).cloned() else { return };
        let opened = open_path(&app.path);
        self.hide_after(opened, &app.path, window, cx);
    }

    /// The rows of Settings → Extensions (none while another tab is up).
    pub(super) fn extension_rows(&mut self, icon_size: f32, cx: &mut Context<Self>) -> Vec<ExtensionRow> {
        let offers = if self.settings_tab == SettingsTab::Extensions { self.engine.plugin_catalog() } else { &[] };
        let hits: Vec<_> = offers
            .iter()
            .map(|offer| {
                let hit = self.engine.installed_plugin(offer).cloned().map(SearchHit::App)
                    .unwrap_or_else(|| SearchHit::InstallPlugin(offer.clone()));
                (offer.clone(), hit)
            })
            .collect();
        let missing = self.icon_cache.start_missing(hits.iter().map(|(_, hit)| hit));
        self.load_missing_icons(missing, cx);
        let row = |(offer, hit): (_, SearchHit)| ExtensionRow {
            offer,
            icon: self.icon_cache.get(&hit, icon_size),
            installed: hit.as_app().cloned(),
        };
        hits.into_iter().map(row).collect()
    }

    /// Updates the menu bar after `plugin` came or went, and searches again if the list shows it. The
    /// user may have typed on, changed modes or hidden Cast meanwhile.
    fn refresh_extension_results(&mut self, plugin: PluginOffer, window: &mut Window, cx: &mut Context<Self>) {
        self.sync_menu_bar_extensions();
        let matches_offer = |hit: &SearchHit| offer_of(hit).is_some_and(|item| item.bundle_id == plugin.bundle_id);
        let shows_it = self.results.iter().any(|hit| match hit {
            SearchHit::Plugin(command) => command.app.bundle_id.as_deref() == Some(plugin.bundle_id.as_str()),
            _ => matches_offer(hit),
        });
        if self.is_visible && self.mode == LauncherMode::Search && self.name_edit.is_none() && shows_it {
            let selected = self.results.get(self.selected_index).cloned();
            let query = self.query_input.read(cx).as_str().to_owned();
            self.on_query_changed(&query, window, cx);
            // The same row, or the extension's own under its new state.
            let index = self.results.iter().position(|hit| {
                Some(hit) == selected.as_ref()
                    || (matches_offer(hit) && selected.as_ref().is_some_and(matches_offer))
            });
            if let Some(index) = index {
                self.selected_index = index;
                self.scroll_offset = crate::result_list_panel::scroll_offset_to_show(index, 0, self.visible_rows());
            }
        }
        cx.notify();
    }
}
