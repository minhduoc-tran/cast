//! Which home layout to draw, from `[home]` in the settings: a built-in
//! preset, or the user's own drawing. A drawing that can't be used never
//! blanks the home screen: it falls back to the default preset and says why.

use cast_config::{CUSTOM_HOME_LAYOUT, HomeSettings};
use cast_home::{HomeLayout, LayoutPreset, parse_layout, reflow_without};

pub struct ResolvedHome {
    /// Every tile of the chosen layout (Settings lists these to switch on/off).
    pub full: HomeLayout,
    /// What the home screen draws: `full` without the hidden tiles, the
    /// rest stretched over the room they left.
    pub visible: HomeLayout,
    /// Why the custom drawing was (partly) ignored, for the Settings card.
    pub issue: Option<String>,
}

pub fn resolve_home_layout(home: &HomeSettings) -> ResolvedHome {
    let (full, issue) = if home.layout.eq_ignore_ascii_case(CUSTOM_HOME_LAYOUT) {
        match home.custom_layout.as_deref().map(parse_layout) {
            Some(Ok(layout)) => {
                let issue = (!layout.warnings.is_empty()).then(|| layout.warnings.join("; "));
                (layout, issue)
            }
            Some(Err(error)) => (LayoutPreset::Classic.layout(), Some(error.to_string())),
            None => (LayoutPreset::Classic.layout(), Some("custom_layout is missing".into())),
        }
    } else {
        let preset = LayoutPreset::from_key(&home.layout).unwrap_or(LayoutPreset::Classic);
        (preset.layout(), None)
    };

    // Hidden tiles leave no holes: the others grow into their room.
    let visible = reflow_without(&full, |tile| home.is_hidden(tile.key()));
    ResolvedHome { full, visible, issue }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cast_home::TileId;

    #[test]
    fn default_settings_draw_the_classic_preset() {
        let resolved = resolve_home_layout(&HomeSettings::default());
        assert_eq!(resolved.full, LayoutPreset::Classic.layout());
        assert!(resolved.issue.is_none());
    }

    #[test]
    fn hidden_tiles_leave_the_visible_layout_only() {
        let mut home = HomeSettings::default();
        home.set_hidden("weather", true);
        let resolved = resolve_home_layout(&home);
        assert!(resolved.full.tiles.iter().any(|tile| tile.id == TileId::Weather));
        assert!(resolved.visible.tiles.iter().all(|tile| tile.id != TileId::Weather));
    }

    #[test]
    fn a_broken_custom_drawing_falls_back_and_explains() {
        let home = HomeSettings {
            layout: CUSTOM_HOME_LAYOUT.into(),
            custom_layout: Some("clock wifi\nclock".into()),
            ..Default::default()
        };
        let resolved = resolve_home_layout(&home);
        assert_eq!(resolved.full, LayoutPreset::Classic.layout());
        assert!(resolved.issue.is_some());
    }

    #[test]
    fn a_custom_drawing_is_used_when_valid() {
        let home = HomeSettings {
            layout: CUSTOM_HOME_LAYOUT.into(),
            custom_layout: Some("clock clock wifi\nclock clock disk".into()),
            ..Default::default()
        };
        let resolved = resolve_home_layout(&home);
        assert_eq!(resolved.full.columns, 3);
        assert_eq!(resolved.visible.tiles.len(), 3);
    }
}
