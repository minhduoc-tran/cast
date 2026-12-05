//! Tile catalog: identifiers, config keys and minimum sizes.

/// Every tile that can appear on the home screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TileId {
    Clock,
    Bluetooth,
    Wifi,
    Theme,
    KeepAwake,
    Battery,
    Disk,
    Ram,
    Weather,
    Restart,
    Shutdown,
    Lock,
}

impl TileId {
    /// All tiles, in catalog order.
    pub const ALL: [TileId; 12] = [
        TileId::Clock,
        TileId::Bluetooth,
        TileId::Wifi,
        TileId::Theme,
        TileId::KeepAwake,
        TileId::Battery,
        TileId::Disk,
        TileId::Ram,
        TileId::Weather,
        TileId::Restart,
        TileId::Shutdown,
        TileId::Lock,
    ];

    /// Config/drawing name of the tile.
    pub fn key(self) -> &'static str {
        match self {
            TileId::Clock => "clock",
            TileId::Bluetooth => "bluetooth",
            TileId::Wifi => "wifi",
            TileId::Theme => "theme",
            TileId::KeepAwake => "keep-awake",
            TileId::Battery => "battery",
            TileId::Disk => "disk",
            TileId::Ram => "ram",
            TileId::Weather => "weather",
            TileId::Restart => "restart",
            TileId::Shutdown => "shutdown",
            TileId::Lock => "lock",
        }
    }

    /// Look a tile up by key; case-insensitive and whitespace-trimmed.
    pub fn from_key(key: &str) -> Option<TileId> {
        let key = key.trim().to_ascii_lowercase();
        Self::ALL.into_iter().find(|t| t.key() == key)
    }

    /// Smallest `(columns, rows)` the tile can be drawn in.
    pub fn min_span(self) -> (u8, u8) {
        match self {
            TileId::Clock => (2, 1),
            _ => (1, 1),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_round_trip() {
        for tile in TileId::ALL {
            assert_eq!(TileId::from_key(tile.key()), Some(tile));
        }
    }

    #[test]
    fn keys_are_unique() {
        for (i, a) in TileId::ALL.iter().enumerate() {
            for b in &TileId::ALL[i + 1..] {
                assert_ne!(a.key(), b.key());
            }
        }
    }

    #[test]
    fn from_key_is_case_insensitive_and_trims() {
        assert_eq!(TileId::from_key("  Keep-Awake "), Some(TileId::KeepAwake));
        assert_eq!(TileId::from_key("WIFI"), Some(TileId::Wifi));
    }

    #[test]
    fn from_key_rejects_unknown() {
        assert_eq!(TileId::from_key("nope"), None);
        assert_eq!(TileId::from_key(""), None);
        assert_eq!(TileId::from_key("."), None);
    }

    #[test]
    fn min_spans() {
        assert_eq!(TileId::Clock.min_span(), (2, 1));
        for tile in TileId::ALL.into_iter().filter(|t| *t != TileId::Clock) {
            assert_eq!(tile.min_span(), (1, 1));
        }
    }
}
