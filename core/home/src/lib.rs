//! Home-screen tile catalog and ASCII grid-layout parser.
//!
//! A layout is an ASCII drawing: each non-empty line is a row and
//! whitespace-separated names are cells. Repeating a name across adjacent
//! cells makes the tile span them; `.` is an empty cell. `reflow_without`
//! hides tiles and lets the rest fill their room.

mod parser;
mod preset;
mod reflow;
mod tile;

pub use parser::{HomeLayout, LayoutError, MAX_COLUMNS, MAX_ROWS, PlacedTile, parse_layout};
pub use preset::LayoutPreset;
pub use reflow::reflow_without;
pub use tile::TileId;
