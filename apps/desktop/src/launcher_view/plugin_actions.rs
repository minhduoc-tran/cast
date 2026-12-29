//! Installing, updating, opening and uninstalling extensions, from the search results
//! or Settings → Extensions.

use cast_config::Language;
use cast_engine::{PluginOffer, SearchHit};
use gpui::{Context, Window};

use super::{LauncherMode, LauncherView};
use crate::app_launcher::open_path;
use crate::extension_strings::ExtensionStrings;
use crate::plugin_install::{self, CATALOG, InstallState, installed_offer};
use crate::settings_extensions_tab::ExtensionRow;
use crate::settings_panel::SettingsTab;

/// The extension a row stands for, installed or not.
fn offer_of(hit: &SearchHit) -> Option<PluginOffer> {
    match hit {
        SearchHit::InstallPlugin(offer) => Some(*offer),
        _ => installed_offer(hit),
    }
}

impl LauncherView {
    pub(crate) fn install_plugin(&mut self, plugin: PluginOffer, window: &mut Window, cx: &mut Context<Self>) {
        if self.plugin_install.is_busy() {
            return;
        }
        let Some(root) = cast_indexing::plugin_directory() else { return };
        self.plugin_install = InstallState::Installing;
        cx.notify();
        let task = cx.background_executor().spawn(async move { (plugin_install::install(plugin, &root), root) });
        cx.spawn_in(window, async move |this, cx| {
            let (result, root) = task.await;
            let _ = this.update_in(cx, |this, window, cx| {
                this.engine.refresh_plugin(&root, plugin);
                this.plugin_install = match result {
                    Ok(()) => InstallState::Ready,
                    Err(error) => {
                        eprintln!("cast: install {}: {error}", plugin.name);
                        if this.is_visible {
                            let message = match (error.kind(), this.settings.language) {
                                (std::io::ErrorKind::AlreadyExists, Language::Vi) => {
                                    "Color Picker.app đã tồn tại trong Cast Plugins"
                                }
                                (std::io::ErrorKind::AlreadyExists, Language::En) => {
                                    "Color Picker.app already exists in Cast Plugins"
                                }
                                (_, Language::Vi) => "Không thể cài Color Picker",
                                (_, Language::En) => "Could not install Color Picker",
                            };
                            this.show_hud(message, cx);
                        }
                        InstallState::Failed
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
        if self.plugin_install.is_busy() {
            return;
        }
        let Some(path) = self.engine.installed_plugin(offer).map(|app| app.path.clone()) else { return };
        if !self.confirm_removal(&path, cx) {
            return;
        }
        self.close_file_action_menu(cx);
        self.plugin_install = InstallState::Removing;
        cx.notify();
        // In the background: a running extension gets a moment to quit.
        let task = cx.background_executor().spawn(async move { (plugin_install::uninstall(offer, &path), path) });
        cx.spawn_in(window, async move |this, cx| {
            let (result, path) = task.await;
            let _ = this.update_in(cx, |this, window, cx| {
                let strings = ExtensionStrings::for_language(this.settings.language);
                this.plugin_install = InstallState::Ready;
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
            });
        })
        .detach();
    }

    /// Settings' Update button: replaces the installed extension with the newer one Cast ships.
    pub(crate) fn update_extension(&mut self, offer: PluginOffer, window: &mut Window, cx: &mut Context<Self>) {
        if self.plugin_install.is_busy() {
            return;
        }
        let Some(path) = self.engine.installed_plugin(offer).map(|app| app.path.clone()) else { return };
        self.plugin_install = InstallState::Updating;
        cx.notify();
        let task = cx.background_executor().spawn(async move { (plugin_install::update(offer, &path), path) });
        cx.spawn_in(window, async move |this, cx| {
            let (result, path) = task.await;
            let _ = this.update_in(cx, |this, window, cx| {
                let strings = ExtensionStrings::for_language(this.settings.language);
                this.plugin_install = InstallState::Ready;
                if let Some(root) = path.parent() {
                    this.engine.refresh_plugin(root, offer);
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
            });
        })
        .detach();
    }

    pub(crate) fn open_extension(&mut self, offer: PluginOffer, window: &mut Window, cx: &mut Context<Self>) {
        if self.plugin_install.is_busy() {
            return;
        }
        let Some(app) = self.engine.installed_plugin(offer).cloned() else { return };
        let opened = open_path(&app.path);
        self.hide_after(opened, &app.path, window, cx);
    }

    /// The rows of Settings → Extensions (none while another tab is up).
    pub(super) fn extension_rows(&mut self, icon_size: f32, cx: &mut Context<Self>) -> Vec<ExtensionRow> {
        let offers = if self.settings_tab == SettingsTab::Extensions { CATALOG } else { &[] };
        let hits: Vec<_> = offers
            .iter()
            .map(|&offer| (offer, self.engine.installed_plugin(offer).cloned()))
            .map(|(offer, app)| (offer, app.map_or(SearchHit::InstallPlugin(offer), SearchHit::App)))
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
        let shows_it = self.results.iter().any(|hit| match hit {
            SearchHit::Plugin(command) => command.app.bundle_id.as_deref() == Some(plugin.bundle_id),
            _ => offer_of(hit) == Some(plugin),
        });
        if self.is_visible && self.mode == LauncherMode::Search && self.name_edit.is_none() && shows_it {
            let selected = self.results.get(self.selected_index).cloned();
            let query = self.query_input.read(cx).as_str().to_owned();
            self.on_query_changed(&query, window, cx);
            // The same row, or the extension's own under its new state.
            let index = self.results.iter().position(|hit| {
                Some(hit) == selected.as_ref()
                    || (offer_of(hit) == Some(plugin) && selected.as_ref().and_then(offer_of) == Some(plugin))
            });
            if let Some(index) = index {
                self.selected_index = index;
                self.scroll_offset = crate::result_list_panel::scroll_offset_to_show(index, 0, self.visible_rows());
            }
        }
        cx.notify();
    }
}
