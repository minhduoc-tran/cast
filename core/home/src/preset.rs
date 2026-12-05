//! Built-in layout presets.

use crate::parser::{HomeLayout, parse_layout};

/// Named, built-in home-screen layouts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayoutPreset {
    Classic,
    System,
    Compact,
}

const CLASSIC: &str = "\
clock clock bluetooth disk     ram weather
clock clock theme     shutdown ram weather
";

const SYSTEM: &str = "\
clock clock bluetooth  wifi theme battery
clock clock keep-awake disk ram   shutdown
";

const COMPACT: &str = "\
clock clock bluetooth wifi theme weather
";

impl LayoutPreset {
    /// All presets.
    pub const ALL: [LayoutPreset; 3] = [LayoutPreset::Classic, LayoutPreset::System, LayoutPreset::Compact];

    /// Config name of the preset.
    pub fn key(self) -> &'static str {
        match self {
            LayoutPreset::Classic => "classic",
            LayoutPreset::System => "system",
            LayoutPreset::Compact => "compact",
        }
    }

    /// Look a preset up by key; case-insensitive and whitespace-trimmed.
    pub fn from_key(key: &str) -> Option<Self> {
        let key = key.trim().to_ascii_lowercase();
        Self::ALL.into_iter().find(|p| p.key() == key)
    }

    /// The ASCII drawing of this preset.
    pub fn drawing(self) -> &'static str {
        match self {
            LayoutPreset::Classic => CLASSIC,
            LayoutPreset::System => SYSTEM,
            LayoutPreset::Compact => COMPACT,
        }
    }

    /// Parsed layout. Presets are static and validated by tests, so parsing
    /// cannot fail; an (unreachable) failure degrades to an empty layout.
    pub fn layout(self) -> HomeLayout {
        parse_layout(self.drawing()).unwrap_or(HomeLayout {
            columns: 0,
            rows: 0,
            tiles: Vec::new(),
            warnings: vec![format!("preset '{}' failed to parse", self.key())],
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tile::TileId;

    fn find(layout: &HomeLayout, id: TileId) -> (u8, u8, u8, u8) {
        let t = layout.tiles.iter().find(|t| t.id == id).expect("tile present");
        (t.col, t.row, t.col_span, t.row_span)
    }

    #[test]
    fn every_preset_parses_cleanly() {
        for preset in LayoutPreset::ALL {
            let layout = parse_layout(preset.drawing()).expect("preset must parse");
            assert!(layout.warnings.is_empty(), "{}: {:?}", preset.key(), layout.warnings);
            assert!(!layout.tiles.is_empty());
            assert_eq!(layout, preset.layout());
        }
    }

    #[test]
    fn classic_placements() {
        let l = LayoutPreset::Classic.layout();
        assert_eq!((l.columns, l.rows), (6, 2));
        assert_eq!(l.tiles.len(), 7);
        assert_eq!(find(&l, TileId::Clock), (0, 0, 2, 2));
        assert_eq!(find(&l, TileId::Ram), (4, 0, 1, 2));
        assert_eq!(find(&l, TileId::Weather), (5, 0, 1, 2));
        assert_eq!(find(&l, TileId::Bluetooth), (2, 0, 1, 1));
        assert_eq!(find(&l, TileId::Shutdown), (3, 1, 1, 1));
    }

    #[test]
    fn system_placements() {
        let l = LayoutPreset::System.layout();
        assert_eq!((l.columns, l.rows), (6, 2));
        assert_eq!(l.tiles.len(), 9);
        assert_eq!(find(&l, TileId::KeepAwake), (2, 1, 1, 1));
        assert_eq!(find(&l, TileId::Battery), (5, 0, 1, 1));
    }

    #[test]
    fn compact_placements() {
        let l = LayoutPreset::Compact.layout();
        assert_eq!((l.columns, l.rows), (6, 1));
        assert_eq!(find(&l, TileId::Clock), (0, 0, 2, 1));
        assert_eq!(find(&l, TileId::Weather), (5, 0, 1, 1));
    }

    #[test]
    fn keys_round_trip() {
        for p in LayoutPreset::ALL {
            assert_eq!(LayoutPreset::from_key(p.key()), Some(p));
        }
        assert_eq!(LayoutPreset::from_key(" Classic "), Some(LayoutPreset::Classic));
        assert_eq!(LayoutPreset::from_key("x"), None);
    }
}
