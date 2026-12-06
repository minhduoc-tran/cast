//! The emoji picker's grid as lines: section headers ("Smileys & Emotion")
//! and rows of up to `EMOJI_COLUMNS` emojis, one gpui `list` item each.
//! Moving the selection with the arrows works on these lines.

use cast_emoji::{EmojiCatalog, EmojiGroup, RecentEmojis};

pub const EMOJI_COLUMNS: usize = 10;
/// Line heights in points; every line is followed by `LINE_GAP` (also the
/// gap between tiles).
pub const HEADER_HEIGHT: f32 = 26.;
pub const ROW_HEIGHT: f32 = 62.;
pub const LINE_GAP: f32 = 4.;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmojiSection {
    Recent,
    Group(EmojiGroup),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GridLine {
    Header(EmojiSection),
    /// Cells `first..first + len`.
    Row {
        first: usize,
        len: usize,
    },
}

#[derive(Debug, Default)]
pub struct EmojiGrid {
    /// Catalog index of each cell, in reading order. An emoji can be in two
    /// cells: once under "Recent", once in its own group.
    pub cells: Vec<usize>,
    pub lines: Vec<GridLine>,
    /// The line each cell sits on.
    cell_lines: Vec<usize>,
}

impl EmojiGrid {
    /// Nothing typed: the recent emojis, then every group with its header.
    pub fn browse(catalog: &EmojiCatalog, recent: &RecentEmojis) -> Self {
        let mut grid = Self::default();
        let recent: Vec<usize> = recent.iter().filter_map(|emoji| catalog.find(emoji)).collect();
        grid.push_section(Some(EmojiSection::Recent), &recent);
        let mut start = 0;
        while let Some(group) = catalog.get(start).map(|entry| entry.group()) {
            let len = (start..catalog.len())
                .take_while(|&index| catalog.get(index).is_some_and(|e| e.group() == group))
                .count();
            grid.push_section(Some(EmojiSection::Group(group)), &(start..start + len).collect::<Vec<_>>());
            start += len;
        }
        grid
    }

    /// Search results: rows only, best match first.
    pub fn results(matches: &[usize]) -> Self {
        let mut grid = Self::default();
        grid.push_section(None, matches);
        grid
    }

    fn push_section(&mut self, header: Option<EmojiSection>, cells: &[usize]) {
        if cells.is_empty() {
            return;
        }
        if let Some(section) = header {
            self.lines.push(GridLine::Header(section));
        }
        for chunk in cells.chunks(EMOJI_COLUMNS) {
            let row = GridLine::Row { first: self.cells.len(), len: chunk.len() };
            self.cell_lines.extend(std::iter::repeat_n(self.lines.len(), chunk.len()));
            self.cells.extend_from_slice(chunk);
            self.lines.push(row);
        }
    }

    pub fn line_of(&self, cell: usize) -> usize {
        self.cell_lines.get(cell).copied().unwrap_or(0)
    }

    /// ← / →: the previous or next cell, across rows; stops at the ends.
    pub fn step(&self, cell: usize, delta: isize) -> usize {
        cell.saturating_add_signed(delta).min(self.cells.len().saturating_sub(1))
    }

    /// ↑ / ↓: the same column one row up or down (skipping headers), or the
    /// last cell of a shorter row. Stays put at the top or bottom row.
    pub fn step_row(&self, cell: usize, delta: isize) -> usize {
        let Some(&GridLine::Row { first, .. }) = self.lines.get(self.line_of(cell)) else {
            return cell;
        };
        let column = cell - first;
        let mut line = self.line_of(cell);
        loop {
            line = match line.checked_add_signed(delta.signum()) {
                Some(next) if next < self.lines.len() => next,
                _ => return cell,
            };
            if let GridLine::Row { first, len } = self.lines[line] {
                return first + column.min(len - 1);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 23 results: rows of 10, 10 and 3.
    fn results() -> EmojiGrid {
        EmojiGrid::results(&(0..23).collect::<Vec<_>>())
    }

    #[test]
    fn browse_starts_with_recent_then_every_group() {
        let catalog = EmojiCatalog::load();
        let mut recent = RecentEmojis::default();
        recent.record("🔥");
        let grid = EmojiGrid::browse(&catalog, &recent);
        assert_eq!(grid.lines[0], GridLine::Header(EmojiSection::Recent));
        assert_eq!(grid.cells[0], catalog.find("🔥").unwrap());
        let headers = grid.lines.iter().filter(|line| matches!(line, GridLine::Header(_))).count();
        assert_eq!(headers, 1 + EmojiGroup::iter().count());
        assert_eq!(grid.cells.len(), catalog.len() + 1);
    }

    #[test]
    fn no_recent_section_until_something_was_picked() {
        let grid = EmojiGrid::browse(&EmojiCatalog::load(), &RecentEmojis::default());
        assert!(matches!(grid.lines[0], GridLine::Header(EmojiSection::Group(EmojiGroup::SmileysAndEmotion))));
    }

    #[test]
    fn left_and_right_wrap_rows_and_stop_at_the_ends() {
        let grid = results();
        assert_eq!(grid.step(9, 1), 10);
        assert_eq!(grid.step(10, -1), 9);
        assert_eq!(grid.step(0, -1), 0);
        assert_eq!(grid.step(22, 1), 22);
    }

    #[test]
    fn up_and_down_keep_the_column() {
        let grid = results();
        assert_eq!(grid.step_row(4, 1), 14);
        assert_eq!(grid.step_row(14, -1), 4);
        // The last row has 3 cells: column 7 lands on its last one.
        assert_eq!(grid.step_row(17, 1), 22);
        assert_eq!(grid.step_row(22, 1), 22);
        assert_eq!(grid.step_row(3, -1), 3);
    }

    #[test]
    fn up_and_down_skip_section_headers() {
        let catalog = EmojiCatalog::load();
        let mut recent = RecentEmojis::default();
        recent.record("🔥");
        let grid = EmojiGrid::browse(&catalog, &recent);
        // From the only recent emoji down to the first smiley, and back.
        assert_eq!(grid.step_row(0, 1), 1);
        assert_eq!(grid.step_row(1, -1), 0);
    }
}
