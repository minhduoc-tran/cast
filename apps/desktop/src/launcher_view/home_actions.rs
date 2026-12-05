//! Home screen behaviour: keeping the tiles' live values fresh while they're
//! on screen, and what pressing a tile does. Anything that blocks (shelling
//! out, IOBluetooth, the weather request) runs on the background executor.

use std::time::{Duration, Instant};

use cast_home::TileId;
use gpui::{Context, Task, Window};

use super::LauncherView;
use crate::home_layout_resolution::{ResolvedHome, resolve_home_layout};
use crate::home_screen::WeatherState;
use crate::launcher_layout::CardSurface;

/// How often the cheap readings (disk, memory, dark mode, the clock) refresh
/// while the tiles are shown. A tick only redraws if something changed.
const REFRESH_INTERVAL: Duration = Duration::from_secs(3);
/// Bluetooth, Wi-Fi and battery cost an IOBluetooth round trip or a helper
/// process each, so they're re-read this rarely (and right after a press).
const COSTLY_REFRESH_INTERVAL: Duration = Duration::from_secs(30);
const WEATHER_MAX_AGE: Duration = Duration::from_secs(30 * 60);
/// Shut down / restart must be pressed again within this to go ahead.
pub(super) const ARM_TIMEOUT: Duration = Duration::from_secs(3);

/// The last weather request: for which city, and when.
pub(super) struct WeatherFetch {
    city: String,
    at: Instant,
}

impl LauncherView {
    pub(super) fn home_layout(&self) -> ResolvedHome {
        resolve_home_layout(&self.settings.home)
    }

    /// Whether an empty query shows the tiles (rather than the bar alone).
    pub(super) fn is_home_enabled(&self) -> bool {
        self.settings.home.enabled && !self.home_layout().visible.tiles.is_empty()
    }

    /// Ticks forever; each tick refreshes only while the tiles are visible.
    /// The first tick runs at once, which also warms up IOBluetooth (its
    /// first read takes seconds) off the main thread.
    pub(super) fn start_home_refresh(cx: &mut Context<Self>) -> Task<()> {
        cx.spawn(async move |this, cx| {
            loop {
                if this.update(cx, |this, cx| this.refresh_home(cx)).is_err() {
                    return;
                }
                cx.background_executor().timer(REFRESH_INTERVAL).await;
            }
        })
    }

    fn refresh_home(&mut self, cx: &mut Context<Self>) {
        let is_first_tick = !self.home_snapshot_loaded && !self.home_snapshot_in_flight;
        if !is_first_tick && !(self.is_visible && self.card_surface() == CardSurface::Home) {
            return;
        }
        let costly_due = self.last_costly_read.is_none_or(|at| at.elapsed() >= COSTLY_REFRESH_INTERVAL);
        self.refresh_snapshot(costly_due, cx);
        self.refresh_weather(cx);
        // Redraw for the clock only when the minute it shows has changed.
        let minute = crate::local_clock::local_now().minute;
        if self.shown_clock_minute != Some(minute) {
            self.shown_clock_minute = Some(minute);
            cx.notify();
        }
    }

    fn refresh_snapshot(&mut self, include_costly: bool, cx: &mut Context<Self>) {
        if self.home_snapshot_in_flight {
            return;
        }
        self.home_snapshot_in_flight = true;
        if include_costly {
            self.last_costly_read = Some(Instant::now());
        }
        let previous = self.home_status.snapshot.clone();
        let read = cx
            .background_executor()
            .spawn(async move { cast_system::refresh_system_snapshot(&previous, include_costly) });
        cx.spawn(async move |this, cx| {
            let snapshot = read.await;
            let _ = this.update(cx, |this, cx| {
                this.home_snapshot_in_flight = false;
                this.home_snapshot_loaded = true;
                let keep_awake_on = this.keep_awake.is_on();
                // Most ticks change nothing: skip the redraw then.
                if this.home_status.snapshot != snapshot || this.home_status.keep_awake_on != keep_awake_on {
                    this.home_status.snapshot = snapshot;
                    this.home_status.keep_awake_on = keep_awake_on;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// Fetches when the city changed or the report is stale; nothing at all
    /// is sent while no city is set or the weather tile is hidden.
    fn refresh_weather(&mut self, cx: &mut Context<Self>) {
        let city = self.settings.home.weather_city.as_deref().map(str::trim).filter(|city| !city.is_empty());
        let shows_weather = self.home_layout().visible.tiles.iter().any(|tile| tile.id == TileId::Weather);
        let Some(city) = city.filter(|_| shows_weather).map(str::to_owned) else {
            self.home_status.weather = WeatherState::NoCity;
            return;
        };
        let is_fresh = self.weather_fetch.as_ref().is_some_and(|last| last.city == city && last.at.elapsed() < WEATHER_MAX_AGE);
        if is_fresh {
            return;
        }
        if !matches!(self.home_status.weather, WeatherState::Ready(_)) || self.weather_fetch.as_ref().is_some_and(|last| last.city != city) {
            self.home_status.weather = WeatherState::Loading;
        }
        self.weather_fetch = Some(WeatherFetch { city: city.clone(), at: Instant::now() });
        let fetch = cx.background_executor().spawn({
            let city = city.clone();
            async move { cast_system::fetch_weather(&city) }
        });
        cx.spawn(async move |this, cx| {
            let result = fetch.await;
            let _ = this.update(cx, |this, cx| {
                // Ignore a late answer for a city the user has since changed.
                if this.weather_fetch.as_ref().is_some_and(|last| last.city == city) {
                    this.home_status.weather = match result {
                        Ok(report) => WeatherState::Ready(report),
                        Err(error) => {
                            eprintln!("cast: weather for {city}: {error}");
                            WeatherState::Failed
                        }
                    };
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(crate) fn press_home_tile(&mut self, tile: TileId, window: &mut Window, cx: &mut Context<Self>) {
        let snapshot = &mut self.home_status.snapshot;
        match tile {
            TileId::Bluetooth => {
                let on = !snapshot.bluetooth_on.unwrap_or(false);
                snapshot.bluetooth_on = Some(on);
                self.run_system_action(move || cast_system::set_bluetooth(on), cx);
            }
            TileId::Wifi => {
                let on = !snapshot.wifi_on.unwrap_or(false);
                snapshot.wifi_on = Some(on);
                self.run_system_action(move || cast_system::set_wifi(on), cx);
            }
            TileId::Theme => {
                let dark = !snapshot.dark_mode.unwrap_or(false);
                snapshot.dark_mode = Some(dark);
                self.run_system_action(move || cast_system::set_dark_mode(dark), cx);
            }
            TileId::KeepAwake => {
                let on = !self.keep_awake.is_on();
                if let Err(error) = self.keep_awake.set(on) {
                    eprintln!("cast: keep awake: {error}");
                }
                self.home_status.keep_awake_on = self.keep_awake.is_on();
            }
            TileId::Restart | TileId::Shutdown => self.press_power_tile(tile, cx),
            // One press: locking loses nothing, and you unlock right back.
            TileId::Lock => {
                self.hide_launcher(window, cx);
                self.run_system_action(cast_system::lock_screen, cx);
            }
            _ => {}
        }
        cx.notify();
    }

    /// First press arms, a second press within `ARM_TIMEOUT` goes ahead.
    fn press_power_tile(&mut self, tile: TileId, cx: &mut Context<Self>) {
        if self.home_status.armed == Some(tile) {
            self.home_status.armed = None;
            let action = if tile == TileId::Shutdown { cast_system::shut_down } else { cast_system::restart };
            self.run_system_action(action, cx);
            return;
        }
        self.home_status.armed = Some(tile);
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(ARM_TIMEOUT).await;
            let _ = this.update(cx, |this, cx| {
                if this.home_status.armed == Some(tile) {
                    this.home_status.armed = None;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// Runs a blocking system call off the main thread, then re-reads the
    /// real state (which also undoes the optimistic flip if it failed).
    pub(super) fn run_system_action(&mut self, action: impl FnOnce() -> Result<(), String> + Send + 'static, cx: &mut Context<Self>) {
        let task = cx.background_executor().spawn(async move { action() });
        cx.spawn(async move |this, cx| {
            if let Err(error) = task.await {
                eprintln!("cast: system action failed: {error}");
            }
            let _ = this.update(cx, |this, cx| this.after_system_action(cx));
        })
        .detach();
    }

    /// Re-reads the real state after a system call (which also undoes an
    /// optimistic flip that failed).
    pub(super) fn after_system_action(&mut self, cx: &mut Context<Self>) {
        if self.is_visible {
            self.refresh_snapshot(true, cx);
        } else {
            // Hidden (a command ran): read it all on the next show.
            self.last_costly_read = None;
        }
    }
}
