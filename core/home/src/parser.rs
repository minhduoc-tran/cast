//! ASCII drawing -> placed tiles.

use std::fmt;

use crate::tile::TileId;

/// Maximum number of rows in a layout.
pub const MAX_ROWS: usize = 4;
/// Maximum number of columns in a layout.
pub const MAX_COLUMNS: usize = 6;

/// Cell marker for an empty grid slot.
const GAP: &str = ".";

/// A tile positioned on the grid (zero-based col/row).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlacedTile {
    pub id: TileId,
    pub col: u8,
    pub row: u8,
    pub col_span: u8,
    pub row_span: u8,
}

/// A parsed home-screen layout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HomeLayout {
    pub columns: u8,
    pub rows: u8,
    pub tiles: Vec<PlacedTile>,
    /// Human-readable reasons tiles were dropped.
    pub warnings: Vec<String>,
}

/// Structural problems that make the whole drawing unusable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LayoutError {
    Empty,
    TooManyRows { rows: usize, max: usize },
    TooManyColumns { columns: usize, max: usize },
    RaggedRows { row: usize, expected: usize, found: usize },
}

impl fmt::Display for LayoutError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LayoutError::Empty => write!(f, "layout has no rows"),
            LayoutError::TooManyRows { rows, max } => {
                write!(f, "layout has {rows} rows, at most {max} allowed")
            }
            LayoutError::TooManyColumns { columns, max } => {
                write!(f, "layout has {columns} columns, at most {max} allowed")
            }
            LayoutError::RaggedRows { row, expected, found } => write!(
                f,
                "row {} has {found} cells, expected {expected}",
                row + 1
            ),
        }
    }
}

impl std::error::Error for LayoutError {}

/// Split a drawing into rows of lowercase cell names, validating the shape.
fn read_grid(drawing: &str) -> Result<Vec<Vec<String>>, LayoutError> {
    let grid: Vec<Vec<String>> = drawing
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| line.split_whitespace().map(str::to_lowercase).collect())
        .collect();

    if grid.is_empty() {
        return Err(LayoutError::Empty);
    }
    if grid.len() > MAX_ROWS {
        return Err(LayoutError::TooManyRows { rows: grid.len(), max: MAX_ROWS });
    }
    let expected = grid[0].len();
    if let Some((row, cells)) = grid.iter().enumerate().find(|(_, c)| c.len() != expected) {
        return Err(LayoutError::RaggedRows { row, expected, found: cells.len() });
    }
    if expected > MAX_COLUMNS {
        return Err(LayoutError::TooManyColumns { columns: expected, max: MAX_COLUMNS });
    }
    Ok(grid)
}

/// Distinct non-gap names with all their `(row, col)` cells, in first-seen order.
fn group_cells(grid: &[Vec<String>]) -> Vec<(&str, Vec<(usize, usize)>)> {
    let mut groups: Vec<(&str, Vec<(usize, usize)>)> = Vec::new();
    for (row, cells) in grid.iter().enumerate() {
        for (col, name) in cells.iter().enumerate() {
            if name == GAP {
                continue;
            }
            match groups.iter_mut().find(|(n, _)| *n == name) {
                Some((_, positions)) => positions.push((row, col)),
                None => groups.push((name, vec![(row, col)])),
            }
        }
    }
    groups
}

/// Turn one name's cells into a placed tile, or explain why it can't be.
fn place(name: &str, cells: &[(usize, usize)]) -> Result<PlacedTile, String> {
    let id = TileId::from_key(name).ok_or_else(|| format!("unknown tile '{name}' dropped"))?;

    let min_row = cells.iter().map(|c| c.0).min().unwrap_or(0);
    let max_row = cells.iter().map(|c| c.0).max().unwrap_or(0);
    let min_col = cells.iter().map(|c| c.1).min().unwrap_or(0);
    let max_col = cells.iter().map(|c| c.1).max().unwrap_or(0);
    let (rows, cols) = (max_row - min_row + 1, max_col - min_col + 1);

    // Cells are distinct, so a full bounding box has exactly rows*cols of them.
    if cells.len() != rows * cols {
        return Err(format!("tile '{name}' is not a filled rectangle, dropped"));
    }
    let (min_cols, min_rows) = id.min_span();
    if cols < usize::from(min_cols) || rows < usize::from(min_rows) {
        return Err(format!(
            "tile '{name}' spans {cols}x{rows} but needs at least {min_cols}x{min_rows}, dropped"
        ));
    }
    // Bounds are guaranteed by MAX_ROWS/MAX_COLUMNS, so narrowing is lossless.
    Ok(PlacedTile {
        id,
        col: min_col as u8,
        row: min_row as u8,
        col_span: cols as u8,
        row_span: rows as u8,
    })
}

/// Parse an ASCII drawing into a [`HomeLayout`].
///
/// Structural problems return [`LayoutError`]; per-tile problems (unknown
/// name, non-rectangular shape, too small) drop the tile and add a warning.
pub fn parse_layout(drawing: &str) -> Result<HomeLayout, LayoutError> {
    let grid = read_grid(drawing)?;
    let mut tiles = Vec::new();
    let mut warnings = Vec::new();

    for (name, cells) in group_cells(&grid) {
        match place(name, &cells) {
            Ok(tile) => tiles.push(tile),
            Err(warning) => warnings.push(warning),
        }
    }
    tiles.sort_by_key(|t| (t.row, t.col));

    Ok(HomeLayout {
        columns: grid[0].len() as u8,
        rows: grid.len() as u8,
        tiles,
        warnings,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tile(id: TileId, col: u8, row: u8, col_span: u8, row_span: u8) -> PlacedTile {
        PlacedTile { id, col, row, col_span, row_span }
    }

    #[test]
    fn simple_row_sorted_output() {
        let l = parse_layout("wifi ram theme").unwrap();
        assert_eq!((l.columns, l.rows), (3, 1));
        assert!(l.warnings.is_empty());
        assert_eq!(
            l.tiles,
            vec![
                tile(TileId::Wifi, 0, 0, 1, 1),
                tile(TileId::Ram, 1, 0, 1, 1),
                tile(TileId::Theme, 2, 0, 1, 1),
            ]
        );
    }

    #[test]
    fn output_sorted_by_row_then_col() {
        let l = parse_layout("disk ram\nwifi theme").unwrap();
        let order: Vec<_> = l.tiles.iter().map(|t| t.id).collect();
        assert_eq!(order, [TileId::Disk, TileId::Ram, TileId::Wifi, TileId::Theme]);
    }

    #[test]
    fn gaps_are_skipped() {
        let l = parse_layout("clock clock . wifi\n. . . .").unwrap();
        assert_eq!((l.columns, l.rows), (4, 2));
        assert!(l.warnings.is_empty());
        assert_eq!(l.tiles, vec![tile(TileId::Clock, 0, 0, 2, 1), tile(TileId::Wifi, 3, 0, 1, 1)]);
    }

    #[test]
    fn unknown_name_dropped_with_warning() {
        let l = parse_layout("wifi bogus").unwrap();
        assert_eq!(l.tiles, vec![tile(TileId::Wifi, 0, 0, 1, 1)]);
        assert_eq!(l.warnings.len(), 1);
        assert!(l.warnings[0].contains("bogus"));
    }

    #[test]
    fn l_shape_dropped() {
        let l = parse_layout("ram ram\nram wifi").unwrap();
        assert_eq!(l.tiles, vec![tile(TileId::Wifi, 1, 1, 1, 1)]);
        assert_eq!(l.warnings.len(), 1);
        assert!(l.warnings[0].contains("ram"));
    }

    #[test]
    fn split_duplicates_dropped() {
        let l = parse_layout("disk wifi disk").unwrap();
        assert_eq!(l.tiles, vec![tile(TileId::Wifi, 1, 0, 1, 1)]);
        assert_eq!(l.warnings.len(), 1);
    }

    #[test]
    fn split_duplicates_across_rows_dropped() {
        let l = parse_layout("disk\nwifi\ndisk").unwrap();
        assert_eq!(l.tiles, vec![tile(TileId::Wifi, 0, 1, 1, 1)]);
        assert_eq!(l.warnings.len(), 1);
    }

    #[test]
    fn clock_one_by_one_dropped() {
        let l = parse_layout("clock wifi").unwrap();
        assert_eq!(l.tiles, vec![tile(TileId::Wifi, 1, 0, 1, 1)]);
        assert_eq!(l.warnings.len(), 1);
        assert!(l.warnings[0].contains("clock"));
    }

    #[test]
    fn clock_one_wide_two_tall_dropped() {
        let l = parse_layout("clock wifi\nclock theme").unwrap();
        assert!(l.tiles.iter().all(|t| t.id != TileId::Clock));
        assert_eq!(l.warnings.len(), 1);
    }

    #[test]
    fn clock_two_by_one_kept() {
        let l = parse_layout("clock clock").unwrap();
        assert_eq!(l.tiles, vec![tile(TileId::Clock, 0, 0, 2, 1)]);
    }

    #[test]
    fn ragged_rows() {
        let err = parse_layout("wifi ram\ntheme").unwrap_err();
        assert_eq!(err, LayoutError::RaggedRows { row: 1, expected: 2, found: 1 });
        assert!(err.to_string().contains("row 2"));
    }

    #[test]
    fn too_many_rows() {
        let err = parse_layout("wifi\nwifi\nwifi\nwifi\nwifi").unwrap_err();
        assert_eq!(err, LayoutError::TooManyRows { rows: 5, max: MAX_ROWS });
    }

    #[test]
    fn max_rows_ok() {
        let l = parse_layout("wifi\nwifi\nwifi\nwifi").unwrap();
        assert_eq!(l.tiles, vec![tile(TileId::Wifi, 0, 0, 1, 4)]);
    }

    #[test]
    fn too_many_columns() {
        let err = parse_layout("wifi ram disk theme battery weather restart").unwrap_err();
        assert_eq!(err, LayoutError::TooManyColumns { columns: 7, max: MAX_COLUMNS });
    }

    #[test]
    fn max_columns_ok() {
        assert!(parse_layout("wifi ram disk theme battery weather").is_ok());
    }

    #[test]
    fn empty_inputs() {
        assert_eq!(parse_layout(""), Err(LayoutError::Empty));
        assert_eq!(parse_layout("  \n\t\n   "), Err(LayoutError::Empty));
    }

    #[test]
    fn names_are_case_insensitive() {
        let l = parse_layout("CLOCK Clock Keep-Awake").unwrap();
        assert!(l.warnings.is_empty());
        assert_eq!(
            l.tiles,
            vec![tile(TileId::Clock, 0, 0, 2, 1), tile(TileId::KeepAwake, 2, 0, 1, 1)]
        );
    }

    #[test]
    fn extra_whitespace_and_blank_lines() {
        let l = parse_layout("\n\n   wifi \t  ram   \n\n  theme   disk\t\n\n").unwrap();
        assert_eq!((l.columns, l.rows), (2, 2));
        assert_eq!(l.tiles.len(), 4);
        assert!(l.warnings.is_empty());
    }

    #[test]
    fn crlf_line_endings() {
        let l = parse_layout("wifi ram\r\ntheme disk\r\n").unwrap();
        assert_eq!(l.tiles.len(), 4);
    }

    #[test]
    fn error_display() {
        assert_eq!(LayoutError::Empty.to_string(), "layout has no rows");
        let e: Box<dyn std::error::Error> = Box::new(LayoutError::Empty);
        assert!(!e.to_string().is_empty());
    }
}
