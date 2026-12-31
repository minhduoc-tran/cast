//! What was opened from cast lately (apps, files, folders), newest first,
//! for `@recent`. Kept across restarts as text, one `<unix seconds>\t<path>`
//! line each: the UI saves `RecentItems::to_text` and hands the file back to
//! `SearchEngine::restore_recent`, which looks every path up again.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use crate::SearchHit;

/// Remembered at most; the oldest is forgotten first.
const RECENT_LIMIT: usize = 50;

#[derive(Default)]
pub(crate) struct RecentItems {
    /// Apps and files only; newest first, one per path.
    items: Vec<(SearchHit, SystemTime)>,
}

impl RecentItems {
    /// `hit` was opened at `at`: to the front, once. Commands, answers and
    /// prefix rows have no path and are not remembered.
    pub(crate) fn record(&mut self, hit: &SearchHit, at: SystemTime) {
        let Some(path) = hit_path(hit) else {
            return;
        };
        self.forget(path);
        self.items.insert(0, (hit.clone(), at));
        self.items.truncate(RECENT_LIMIT);
    }

    pub(crate) fn forget(&mut self, path: &Path) {
        self.items.retain(|(item, _)| hit_path(item) != Some(path));
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = &(SearchHit, SystemTime)> {
        self.items.iter()
    }

    pub(crate) fn to_text(&self) -> String {
        self.items
            .iter()
            .filter_map(|(hit, at)| {
                let seconds = at.duration_since(SystemTime::UNIX_EPOCH).ok()?.as_secs();
                Some(format!("{seconds}\t{}\n", hit_path(hit)?.display()))
            })
            .collect()
    }
}

/// The lines `to_text` wrote, newest first; broken lines are skipped.
pub(crate) fn parse_recent(text: &str) -> Vec<(PathBuf, SystemTime)> {
    text.lines()
        .filter_map(|line| {
            let (seconds, path) = line.split_once('\t')?;
            let at = SystemTime::UNIX_EPOCH + Duration::from_secs(seconds.trim().parse().ok()?);
            (!path.is_empty()).then(|| (PathBuf::from(path), at))
        })
        .take(RECENT_LIMIT)
        .collect()
}

pub(crate) fn hit_path(hit: &SearchHit) -> Option<&Path> {
    match hit {
        SearchHit::App(app) => Some(&app.path),
        SearchHit::File(file) => Some(&file.path),
        SearchHit::Command(_) | SearchHit::Plugin(_) | SearchHit::InstallPlugin(_) | SearchHit::Update(_) | SearchHit::Calculation(_) | SearchHit::Scope(_) | SearchHit::OpenUrl(_) | SearchHit::WebSearch(_) | SearchHit::Text(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cast_commands::CommandId;
    use cast_indexing::FileEntry;

    fn file(path: &str) -> SearchHit {
        let name = Path::new(path).file_name().unwrap().to_string_lossy().into_owned();
        let path = PathBuf::from(path);
        SearchHit::File(FileEntry { name, path, is_folder: false, is_package: false, size: 0, modified: None })
    }

    fn at(seconds: u64) -> SystemTime {
        SystemTime::UNIX_EPOCH + Duration::from_secs(seconds)
    }

    #[test]
    fn opening_again_moves_it_to_the_front_once() {
        let mut recent = RecentItems::default();
        recent.record(&file("/a.txt"), at(1));
        recent.record(&file("/b.txt"), at(2));
        recent.record(&file("/a.txt"), at(3));
        recent.record(&SearchHit::Command(CommandId::LockScreen), at(4));
        assert_eq!(recent.to_text(), "3\t/a.txt\n2\t/b.txt\n");
    }

    #[test]
    fn the_list_is_capped() {
        let mut recent = RecentItems::default();
        for n in 0..(RECENT_LIMIT as u64 + 10) {
            recent.record(&file(&format!("/{n}.txt")), at(n));
        }
        assert_eq!(recent.iter().count(), RECENT_LIMIT);
        assert_eq!(hit_path(&recent.iter().next().unwrap().0), Some(Path::new("/59.txt")));
    }

    #[test]
    fn saved_text_reads_back_and_broken_lines_are_skipped() {
        let parsed = parse_recent("3\t/Users/me/Báo cáo.xlsx\nnonsense\nx\t/bad\n2\t/Applications/Notes.app\n");
        assert_eq!(parsed, vec![
            (PathBuf::from("/Users/me/Báo cáo.xlsx"), at(3)),
            (PathBuf::from("/Applications/Notes.app"), at(2)),
        ]);
    }
}
