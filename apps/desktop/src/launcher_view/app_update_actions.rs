//! Background checks for a newer Cast, `Check for Updates`, and installing
//! what was found once its row is picked (see `update_prompts`).

use std::time::{Duration, SystemTime};

use cast_system::AppRelease;
use gpui::{Context, Task, Window};

use super::LauncherView;
use crate::app_update_strings::{AppUpdateStrings, with_version};

/// After launch, once the launcher has settled.
const FIRST_CHECK_DELAY: Duration = Duration::from_secs(10);
const CHECK_INTERVAL: Duration = Duration::from_secs(60 * 60);
/// Opening the launcher looks again after this long, so a new version shows up by itself.
const FRESH_FOR: Duration = Duration::from_secs(10 * 60);
/// The running Cast's version (the workspace's).
pub(super) const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Default)]
pub(super) struct AppUpdate {
    /// A release newer than this Cast, once a check found one.
    pub(super) available: Option<AppRelease>,
    is_checking: bool,
    /// When the last check that worked began; wall time, as timers stop while the Mac sleeps.
    checked_at: Option<SystemTime>,
    pub(super) review_requested: bool,
    check_failed: bool,
    pub(super) is_installing: bool,
}

impl AppUpdate {
    fn is_stale(&self, now: SystemTime) -> bool {
        // A clock set back counts as stale too.
        !self.checked_at.is_some_and(|at| now.duration_since(at).is_ok_and(|age| age < FRESH_FOR))
    }
}

impl LauncherView {
    pub(super) fn start_update_checks(window: &mut Window, cx: &mut Context<Self>) -> Task<()> {
        cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(FIRST_CHECK_DELAY).await;
            loop {
                if this.update_in(cx, |this, window, cx| this.check_for_updates(window, cx)).is_err() {
                    return;
                }
                cx.background_executor().timer(CHECK_INTERVAL).await;
            }
        })
    }

    /// `Check for Updates`: looks for both kinds, then lists what is newer,
    /// postponed ones too.
    pub(super) fn review_updates(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.app_update.is_installing || self.plugin_install.is_busy() {
            return;
        }
        self.close_settings(window, cx);
        self.leave_every_mode(cx);
        self.clear_query(cx);
        self.app_update.review_requested = true;
        self.show_hud(self.update_strings().checking, cx);
        self.refresh_registry(window, cx);
        self.check_for_updates(window, cx);
    }

    /// The launcher opened: what is found is listed right then, if nothing is typed.
    pub(super) fn check_for_updates_if_stale(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.app_update.is_stale(SystemTime::now()) || self.app_update.is_checking || self.plugin_install.is_busy() {
            return;
        }
        self.refresh_registry(window, cx);
        self.check_for_updates(window, cx);
    }

    fn check_for_updates(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.app_update.is_checking || self.app_update.is_installing {
            return;
        }
        self.app_update.is_checking = true;
        let began = SystemTime::now();
        let task = cx.background_executor().spawn(async { cast_system::fetch_latest_release() });
        cx.spawn_in(window, async move |this, cx| {
            let result = task.await;
            let _ = this.update_in(cx, |this, window, cx| {
                this.app_update.is_checking = false;
                this.app_update.check_failed = result.is_err();
                match result {
                    Ok(release) => {
                        this.app_update.checked_at = Some(began);
                        this.app_update.available =
                            cast_system::is_newer_version(&release.version, CURRENT_VERSION).then_some(release);
                    }
                    Err(error) => eprintln!("cast: update check: {error}"),
                }
                this.sync_menu_bar_update();
                this.update_check_finished(window, cx);
            });
        })
        .detach();
    }

    /// Manual checks cover both feeds, even when one was already refreshing.
    pub(super) fn update_check_finished(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        use crate::plugin_registry::Status;
        if self.app_update.review_requested {
            if self.app_update.is_checking || self.registry_status == Status::Refreshing {
                return;
            }
            self.app_update.review_requested = false;
            if !self.present_updates(true, window, cx) {
                let strings = self.update_strings();
                if self.app_update.check_failed || self.registry_status == Status::Offline {
                    self.show_hud(strings.check_failed, cx);
                } else {
                    self.show_hud(&with_version(strings.up_to_date, CURRENT_VERSION), cx);
                }
            }
        } else {
            self.present_updates(false, window, cx);
        }
        cx.notify();
    }

    /// Downloads and installs the newer release, then quits; the new Cast
    /// opens once this one has exited. On failure the old app stays.
    pub(super) fn install_available_update(&mut self, cx: &mut Context<Self>) {
        if self.app_update.is_installing {
            return;
        }
        let Some(release) = self.app_update.available.clone() else {
            return;
        };
        let Some(app) = cast_system::running_app_bundle() else {
            // A `cargo run` build has no Cast.app to replace: show the release.
            if let Err(error) = crate::app_launcher::open_url(&release.page_url) {
                eprintln!("cast: open release page: {error}");
            }
            return;
        };
        self.app_update.is_installing = true;
        self.show_hud(&with_version(self.update_strings().downloading, &release.version), cx);
        self.sync_menu_bar_update();
        cx.notify();

        // Outer error: nothing changed on disk. Inner: installed, but the
        // relaunch couldn't be scheduled.
        let task = cx.background_executor().spawn(async move {
            cast_system::install_update(&release, &app)?;
            Ok::<_, String>(cast_system::relaunch_when_exited(&app))
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| match result {
                Ok(Ok(())) => cx.quit(),
                Ok(Err(error)) => {
                    // The new version is on disk; this one keeps running
                    // (still "installing", so nothing installs it again).
                    eprintln!("cast: updated, but no relaunch: {error}");
                    this.show_hud(this.update_strings().reopen_needed, cx);
                }
                Err(error) => {
                    eprintln!("cast: update failed: {error}");
                    // Its row stays, to try again.
                    this.app_update.is_installing = false;
                    this.show_hud(this.update_strings().install_failed, cx);
                    this.sync_menu_bar_update();
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// The menu bar row: check, "Update to Cast X…", or installing.
    pub(super) fn sync_menu_bar_update(&self) {
        #[cfg(target_os = "macos")]
        if let Some(item) = &self.menu_bar {
            let strings = self.update_strings();
            let title = match &self.app_update.available {
                _ if self.app_update.is_installing => strings.menu_installing.to_owned(),
                Some(release) => with_version(strings.menu_update, &release.version),
                None => strings.menu_check.to_owned(),
            };
            item.set_update_title(&title);
        }
    }

    pub(super) fn update_strings(&self) -> &'static AppUpdateStrings {
        AppUpdateStrings::for_language(self.settings.language)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opening_looks_again_once_the_last_check_is_old() {
        let at = SystemTime::now();
        let mut update = AppUpdate::default();
        assert!(update.is_stale(at));
        update.checked_at = Some(at);
        assert!(!update.is_stale(at + FRESH_FOR / 2));
        assert!(update.is_stale(at + FRESH_FOR));
        assert!(update.is_stale(at - Duration::from_secs(1)));
    }
}
