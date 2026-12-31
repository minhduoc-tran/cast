//! The updates listed under the empty search bar, Cast's own and the installed
//! extensions': Enter installs one, ⌘K postpones it. Reminders use wall time,
//! so quitting Cast or sleeping the Mac does not reset the chosen delay.

use std::{
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
    sync::Arc,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use cast_engine::{SearchHit, UpdateOffer};
use gpui::{Context, Task, Window};

use super::{LauncherMode, LauncherView, app_update_actions::CURRENT_VERSION};
use crate::file_actions::FileAction;
use crate::plugin_install::available_update;
use crate::result_list_panel::scroll_offset_to_show;

type Update = Arc<UpdateOffer>;

const CAST_ID: &str = "cast";

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()
}

#[derive(Default)]
pub(super) struct Prompts {
    path: Option<PathBuf>,
    /// Update id → the postponed version, and when it is due again.
    reminders: BTreeMap<String, (String, u64)>,
    timer: Option<Task<()>>,
    items: Vec<Update>,
    /// `Check for Updates` ran: postponed ones too, until the launcher hides.
    manual: bool,
}

impl Prompts {
    pub fn load(settings: Option<&Path>) -> Self {
        let path = settings.map(|p| p.with_file_name("update-reminders.json"));
        let reminders = path
            .as_ref()
            .and_then(|p| fs::read(p).ok())
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        Self { path, reminders, ..Default::default() }
    }

    /// Cast's own comes alone (it fills the card, see `cast_update_render`);
    /// the extensions' follow once it is installed or postponed.
    pub fn rows(&self) -> Vec<SearchHit> {
        let count = if self.items.first().is_some_and(|first| first.plugin.is_none()) { 1 } else { self.items.len() };
        self.items.iter().take(count).cloned().map(SearchHit::Update).collect()
    }

    fn due(&self, update: &UpdateOffer, at: u64) -> bool {
        self.reminders
            .get(&update.id)
            .is_none_or(|(version, deadline)| *version != update.version || *deadline <= at)
    }

    fn postpone(&mut self, update: &UpdateOffer, at: u64, hours: u64) -> io::Result<()> {
        self.manual = false;
        self.reminders.retain(|_, (_, deadline)| *deadline > at);
        self.reminders.insert(update.id.clone(), (update.version.clone(), at + hours * 3600));
        let Some(path) = &self.path else { return Err(io::Error::other("no settings path")) };
        let dir = path.parent().unwrap_or(Path::new("."));
        fs::create_dir_all(dir)?;
        let tmp = tempfile::NamedTempFile::new_in(dir)?;
        serde_json::to_writer(tmp.as_file(), &self.reminders)?;
        tmp.persist(path)?;
        Ok(())
    }

    fn refresh(&mut self, mut items: Vec<Update>, manual: bool, at: u64) {
        self.manual |= manual;
        if !self.manual {
            items.retain(|item| self.due(item, at));
        }
        self.items = items;
    }

    fn clear(&mut self) {
        self.timer = None;
        self.items.clear();
        self.manual = false;
    }
}

impl LauncherView {
    /// Everything newer than what is installed, Cast first.
    fn updates(&self) -> Vec<Update> {
        let cast = self.app_update.available.iter().map(|release| UpdateOffer {
            id: CAST_ID.into(),
            name: "Cast".into(),
            installed: CURRENT_VERSION.into(),
            version: release.version.clone(),
            size: release.size,
            notes: release.notes.clone(),
            page_url: release.page_url.clone(),
            app: cast_system::running_app_bundle(),
            ..Default::default()
        });
        let extensions = self.engine.plugin_catalog().iter().filter_map(|offer| {
            let installed = self.engine.installed_plugin(offer)?;
            available_update(offer, installed)?;
            let slug = offer.bundle_id.strip_prefix(crate::plugin_registry::PREFIX)?;
            Some(UpdateOffer {
                id: offer.bundle_id.clone(),
                name: offer.name.clone(),
                installed: installed.version.clone()?,
                version: offer.version.clone(),
                size: offer.size,
                impact: offer.impact.clone(),
                notes: offer.changes.clone(),
                notes_vi: offer.changes_vi.clone(),
                page_url: format!("https://github.com/minhduoc-tran/cast/commits/main/plugins/{slug}"),
                app: Some(installed.path.clone()),
                plugin: Some(offer.clone()),
            })
        });
        cast.chain(extensions).map(Arc::new).collect()
    }

    /// The launcher hides: the next opening looks again.
    pub(super) fn cancel_review(&mut self) {
        self.app_update.review_requested = false;
        self.prompts.clear();
    }

    /// The plain search with nothing typed.
    pub(super) fn is_root_search(&self, cx: &Context<Self>) -> bool {
        self.mode == LauncherMode::Search
            && self.scope.is_none()
            && self.name_edit.is_none()
            && self.query_input.read(cx).as_str().trim().is_empty()
    }

    pub(super) fn lists_updates(&self) -> bool {
        self.mode == LauncherMode::Search && matches!(self.results.first(), Some(SearchHit::Update(_)))
    }

    /// Cast's own update, while it fills the card under the empty bar.
    pub(super) fn cast_update(&self) -> Option<&Update> {
        match self.results.first()? {
            SearchHit::Update(update) if self.lists_updates() && update.plugin.is_none() => Some(update),
            _ => None,
        }
    }

    /// Looks for due updates (`manual`: postponed ones too) and lists them.
    /// Whether there are any.
    pub(super) fn present_updates(&mut self, manual: bool, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if !self.is_visible {
            return false;
        }
        let at = now();
        self.prompts.refresh(self.updates(), manual, at);
        // While hidden, the next launcher opening will re-evaluate all deadlines.
        let next = self.prompts.reminders.values().map(|(_, time)| *time).filter(|&time| time > at).min();
        self.prompts.timer = next.map(|time| {
            cx.spawn_in(window, async move |this, cx| {
                cx.background_executor().timer(Duration::from_secs(time - at)).await;
                let _ = this.update_in(cx, |this, window, cx| {
                    this.present_updates(false, window, cx);
                });
            })
        });
        self.list_updates(window, cx);
        !self.prompts.items.is_empty()
    }

    /// Puts the updates under the empty bar, or takes them away; does nothing
    /// while something is typed or another mode is on.
    pub(super) fn list_updates(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.is_root_search(cx) {
            return;
        }
        let surface = self.card_surface();
        let rows = self.prompts.rows();
        if rows != self.results {
            // The same update stays selected, and its ⌘K menu open.
            let selected = self.selected_update().map(|update| update.id.clone());
            let kept = selected.and_then(|id| {
                rows.iter().position(|row| matches!(row, SearchHit::Update(update) if update.id == id))
            });
            if kept.is_none() {
                self.file_action_menu = None;
            }
            self.selection_motion.reset();
            self.results = rows;
            self.selected_index = kept.unwrap_or(0);
            self.scroll_offset = scroll_offset_to_show(self.selected_index, 0, self.visible_rows());
        }
        self.is_expanded = !self.results.is_empty();
        if self.card_surface() != surface {
            self.sync_card_glass(window, cx);
        }
        cx.notify();
    }

    fn selected_update(&self) -> Option<&Update> {
        match self.results.get(self.selected_index)? {
            SearchHit::Update(update) => Some(update),
            _ => None,
        }
    }

    /// ⌘K on an update's row: takes it away for `hours`.
    pub(super) fn remind_later(&mut self, hours: u64, window: &mut Window, cx: &mut Context<Self>) {
        let Some(update) = self.selected_update().cloned() else { return };
        self.file_action_menu = None;
        let message = match self.prompts.postpone(&update, now(), hours) {
            Ok(()) => match hours {
                1 => FileAction::RemindInHour,
                24 => FileAction::RemindTomorrow,
                _ => FileAction::RemindInThreeDays,
            }
            .label(self.settings.language),
            Err(error) => {
                eprintln!("cast: save update reminder: {error}");
                self.update_strings().reminder_not_saved
            }
        };
        self.show_hud(message, cx);
        self.present_updates(false, window, cx);
    }

    /// Enter or a click on an update's row.
    pub(super) fn install_update(&mut self, update: &Update, window: &mut Window, cx: &mut Context<Self>) {
        if self.plugin_install.is_busy() || self.app_update.is_installing {
            return;
        }
        // A registry refresh or a local install may have changed it since it was drawn.
        if !self.updates().contains(update) {
            self.present_updates(false, window, cx);
            return;
        }
        match &update.plugin {
            Some(offer) => self.update_extension(offer.clone(), window, cx),
            None => self.install_available_update(cx),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn update(id: &str, version: &str) -> Update {
        let plugin = (id != CAST_ID).then(Default::default);
        UpdateOffer { id: id.into(), version: version.into(), plugin, ..Default::default() }.into()
    }

    #[test]
    fn reminders_survive_restart_and_only_delay_that_version() {
        let dir = tempfile::tempdir().unwrap();
        let config = dir.path().join("config.toml");
        let (a, b) = (update("a", "1.1.0"), update("b", "1.1.0"));
        Prompts::load(Some(&config)).postpone(&a, 100, 1).unwrap();
        let mut prompts = Prompts::load(Some(&config));
        assert!(!prompts.due(&a, 3699));
        assert!(prompts.due(&a, 3700));
        assert!(prompts.due(&update("a", "1.2.0"), 105));
        prompts.refresh(vec![a.clone(), b.clone()], false, 105);
        assert_eq!(prompts.items, [b]);
    }

    #[test]
    fn checking_by_hand_lists_postponed_ones_until_hidden_or_postponed_again() {
        let dir = tempfile::tempdir().unwrap();
        let mut prompts = Prompts::load(Some(&dir.path().join("config.toml")));
        let (a, b) = (update("a", "1.1.0"), update("b", "1.1.0"));
        let both = || vec![a.clone(), b.clone()];
        prompts.postpone(&a, 100, 1).unwrap();
        prompts.refresh(both(), true, 105);
        prompts.refresh(both(), false, 106);
        assert_eq!(prompts.items, both());
        prompts.postpone(&b, 107, 1).unwrap();
        prompts.refresh(both(), false, 107);
        assert!(prompts.rows().is_empty());
        prompts.refresh(both(), true, 108);
        prompts.clear();
        prompts.refresh(both(), false, 109);
        assert!(prompts.rows().is_empty());
    }

    #[test]
    fn cast_and_an_extension_have_separate_reminders() {
        let dir = tempfile::tempdir().unwrap();
        let mut prompts = Prompts::load(Some(&dir.path().join("cast.toml")));
        let (cast, extension) = (update(CAST_ID, "2.0.0"), update("example", "2.0.0"));
        prompts.postpone(&cast, 10, 72).unwrap();
        assert!(prompts.due(&extension, 10));
        prompts.postpone(&extension, 10, 24).unwrap();
        assert!(prompts.due(&extension, 10 + 86400));
        assert!(!prompts.due(&cast, 10 + 86400));
        assert!(prompts.due(&cast, 10 + 3 * 86400));
    }
    #[test]
    fn cast_comes_alone_before_the_extensions() {
        let (cast, a, b) = (update(CAST_ID, "2.0.0"), update("a", "2.0.0"), update("b", "2.0.0"));
        let mut prompts = Prompts::default();
        prompts.refresh(vec![cast.clone(), a.clone(), b.clone()], false, 10);
        assert_eq!(prompts.rows(), [SearchHit::Update(cast.clone())]);
        let _ = prompts.postpone(&cast, 10, 1);
        prompts.refresh(vec![cast, a.clone(), b.clone()], false, 10);
        assert_eq!(prompts.rows(), [SearchHit::Update(a), SearchHit::Update(b)]);
    }
}
