//! Hiding tiles without leaving holes: the remaining tiles take the room.
//!
//! 1. Columns and rows nobody covers any more are dropped (the grid always
//!    fills the window width, so the other columns simply get wider).
//! 2. Each remaining empty cell is taken by a neighbour that can grow into it
//!    while staying a rectangle: the tile on its left grows right, else the one
//!    above grows down, else the one on its right grows left, else the one below
//!    grows up. Repeated until no tile can grow.
//!
//! A hole can survive only in drawings no neighbour can stretch over as a
//! rectangle; the built-in presets always fill (see the tests).

use crate::{HomeLayout, PlacedTile, TileId};

/// `layout` without the tiles `is_hidden` picks, re-packed to leave no gaps.
pub fn reflow_without(layout: &HomeLayout, is_hidden: impl Fn(TileId) -> bool) -> HomeLayout {
    let mut tiles: Vec<PlacedTile> = layout.tiles.iter().copied().filter(|tile| !is_hidden(tile.id)).collect();
    let (mut columns, mut rows) = (layout.columns, layout.rows);
    if !tiles.is_empty() {
        drop_uncovered_lines(&mut tiles, &mut columns, Axis::Column);
        drop_uncovered_lines(&mut tiles, &mut rows, Axis::Row);
        grow_into_free_cells(&mut tiles, columns, rows);
    }
    tiles.sort_by_key(|tile| (tile.row, tile.col));
    HomeLayout { columns, rows, tiles, warnings: layout.warnings.clone() }
}

#[derive(Clone, Copy)]
enum Axis {
    Column,
    Row,
}

/// `(start, span)` of a tile along `axis`.
fn extent(tile: &PlacedTile, axis: Axis) -> (u8, u8) {
    match axis {
        Axis::Column => (tile.col, tile.col_span),
        Axis::Row => (tile.row, tile.row_span),
    }
}

fn drop_uncovered_lines(tiles: &mut [PlacedTile], count: &mut u8, axis: Axis) {
    for line in (0..*count).rev() {
        let covered = tiles.iter().any(|tile| {
            let (start, span) = extent(tile, axis);
            (start..start + span).contains(&line)
        });
        if covered {
            continue;
        }
        for tile in tiles.iter_mut().filter(|tile| extent(tile, axis).0 > line) {
            match axis {
                Axis::Column => tile.col -= 1,
                Axis::Row => tile.row -= 1,
            }
        }
        *count -= 1;
    }
}

/// Which tile covers each cell, row-major.
fn occupancy(tiles: &[PlacedTile], columns: u8, rows: u8) -> Vec<Option<usize>> {
    let mut cells = vec![None; usize::from(columns) * usize::from(rows)];
    for (index, tile) in tiles.iter().enumerate() {
        for row in tile.row..tile.row + tile.row_span {
            for col in tile.col..tile.col + tile.col_span {
                cells[usize::from(row) * usize::from(columns) + usize::from(col)] = Some(index);
            }
        }
    }
    cells
}

fn grow_into_free_cells(tiles: &mut [PlacedTile], columns: u8, rows: u8) {
    // Every growth fills at least one cell, so this ends.
    'grow: loop {
        let cells = occupancy(tiles, columns, rows);
        let is_free = |row: u8, col: u8| cells[usize::from(row) * usize::from(columns) + usize::from(col)].is_none();
        for row in 0..rows {
            for col in 0..columns {
                if !is_free(row, col) {
                    continue;
                }
                let rows_of = |tile: &PlacedTile| tile.row..tile.row + tile.row_span;
                let cols_of = |tile: &PlacedTile| tile.col..tile.col + tile.col_span;
                let grown = tiles.iter().position(|tile| {
                    // Left neighbour grows right.
                    tile.col + tile.col_span == col && rows_of(tile).contains(&row) && rows_of(tile).all(|r| is_free(r, col))
                }).map(|index| (index, Growth::Right)).or_else(|| tiles.iter().position(|tile| {
                    // Neighbour above grows down.
                    tile.row + tile.row_span == row && cols_of(tile).contains(&col) && cols_of(tile).all(|c| is_free(row, c))
                }).map(|index| (index, Growth::Down))).or_else(|| tiles.iter().position(|tile| {
                    // Right neighbour grows left.
                    tile.col == col + 1 && rows_of(tile).contains(&row) && rows_of(tile).all(|r| is_free(r, col))
                }).map(|index| (index, Growth::Left))).or_else(|| tiles.iter().position(|tile| {
                    // Neighbour below grows up.
                    tile.row == row + 1 && cols_of(tile).contains(&col) && cols_of(tile).all(|c| is_free(row, c))
                }).map(|index| (index, Growth::Up)));

                if let Some((index, growth)) = grown {
                    let tile = &mut tiles[index];
                    match growth {
                        Growth::Right => tile.col_span += 1,
                        Growth::Down => tile.row_span += 1,
                        Growth::Left => {
                            tile.col -= 1;
                            tile.col_span += 1;
                        }
                        Growth::Up => {
                            tile.row -= 1;
                            tile.row_span += 1;
                        }
                    }
                    continue 'grow;
                }
            }
        }
        return;
    }
}

enum Growth {
    Right,
    Down,
    Left,
    Up,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{LayoutPreset, parse_layout};

    fn covers_every_cell(layout: &HomeLayout) -> bool {
        occupancy(&layout.tiles, layout.columns, layout.rows).iter().all(Option::is_some)
    }

    fn find(layout: &HomeLayout, id: TileId) -> PlacedTile {
        *layout.tiles.iter().find(|tile| tile.id == id).expect("tile present")
    }

    #[test]
    fn hiding_nothing_changes_nothing() {
        let classic = LayoutPreset::Classic.layout();
        assert_eq!(reflow_without(&classic, |_| false), classic);
    }

    #[test]
    fn a_hidden_full_height_column_is_dropped() {
        let layout = reflow_without(&LayoutPreset::Classic.layout(), |id| id == TileId::Weather);
        assert_eq!(layout.columns, 5);
        assert!(covers_every_cell(&layout));
    }

    #[test]
    fn hiding_the_clock_drops_both_of_its_columns() {
        let layout = reflow_without(&LayoutPreset::Classic.layout(), |id| id == TileId::Clock);
        assert_eq!(layout.columns, 4);
        assert_eq!(find(&layout, TileId::Bluetooth).col, 0);
    }

    #[test]
    fn the_left_neighbour_grows_into_a_hole() {
        // Classic: hiding disk (row 0, col 3) lets bluetooth (col 2) grow right.
        let layout = reflow_without(&LayoutPreset::Classic.layout(), |id| id == TileId::Disk);
        let bluetooth = find(&layout, TileId::Bluetooth);
        assert_eq!((bluetooth.col, bluetooth.col_span), (2, 2));
        assert!(covers_every_cell(&layout));
    }

    #[test]
    fn the_right_neighbour_grows_left_when_the_left_one_cannot() {
        // Hiding bluetooth (row 0, col 2): the 2-row clock can't grow into one
        // cell, nothing is above, so disk on the right grows left.
        let layout = reflow_without(&LayoutPreset::Classic.layout(), |id| id == TileId::Bluetooth);
        let disk = find(&layout, TileId::Disk);
        assert_eq!((disk.col, disk.col_span), (2, 2));
        assert!(covers_every_cell(&layout));
    }

    #[test]
    fn every_preset_fills_with_any_one_or_two_tiles_hidden() {
        for preset in LayoutPreset::ALL {
            let layout = preset.layout();
            let ids: Vec<TileId> = layout.tiles.iter().map(|tile| tile.id).collect();
            for &first in &ids {
                for &second in &ids {
                    let reflowed = reflow_without(&layout, |id| id == first || id == second);
                    assert!(covers_every_cell(&reflowed), "{preset:?} without {first:?} and {second:?}");
                }
            }
        }
    }

    #[test]
    fn hiding_everything_leaves_no_tiles() {
        let layout = reflow_without(&LayoutPreset::System.layout(), |_| true);
        assert!(layout.tiles.is_empty());
    }

    #[test]
    fn a_hole_below_a_wide_tile_is_filled_from_the_side() {
        let layout = parse_layout("clock clock wifi\nbattery . disk").unwrap();
        let reflowed = reflow_without(&layout, |_| false);
        assert!(covers_every_cell(&reflowed));
        assert_eq!(find(&reflowed, TileId::Battery).col_span, 2);
    }
}
