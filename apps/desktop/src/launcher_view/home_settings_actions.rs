//! Settings → Home: switching the home screen on/off, picking a layout,
//! hiding tiles and the weather city. Each change is saved at once.

use cast_home::TileId;
use gpui::{Context, Window};

use super::LauncherView;
use crate::home_screen::WeatherState;

impl LauncherView {
    pub(crate) fn set_home_enabled(&mut self, enabled: bool, cx: &mut Context<Self>) {
        self.settings.home.enabled = enabled;
        self.persist_settings();
        cx.notify();
    }

    /// `layout_key`: a preset key, or `"custom"` for the drawing in the file.
    pub(crate) fn set_home_layout(&mut self, layout_key: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.settings.home.layout = layout_key.to_owned();
        self.persist_settings();
        self.sync_card_glass(window, cx);
        cx.notify();
    }

    pub(crate) fn toggle_home_tile(&mut self, tile: TileId, cx: &mut Context<Self>) {
        let hidden = !self.settings.home.is_hidden(tile.key());
        self.settings.home.set_hidden(tile.key(), hidden);
        self.persist_settings();
        cx.notify();
    }

    /// Live as the user types; the refresh tick fetches for the new city a
    /// few seconds later, so typing doesn't fire a request per keystroke.
    pub(super) fn set_weather_city(&mut self, city: &str, cx: &mut Context<Self>) {
        let city = Some(city.trim()).filter(|city| !city.is_empty()).map(str::to_owned);
        if self.settings.home.weather_city != city {
            self.settings.home.weather_city = city;
            self.home_status.weather = WeatherState::NoCity;
            self.weather_fetch = None;
            self.persist_settings();
            cx.notify();
        }
    }
}
