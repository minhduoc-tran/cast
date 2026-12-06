//! A look inside the selected file, for the right card (like look's preview
//! pane): the head of a text or source file, what a folder holds, or Quick
//! Look's picture of anything else (photos, PDFs, Office and iWork files,
//! videos). Loaded off the main thread; kept for a few files so going back
//! and forth reads nothing twice.

use std::collections::{HashSet, VecDeque};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant, SystemTime};

use cast_indexing::FileEntry;
use gpui::RenderImage;

use crate::app_icon_cache::decode_png_to_render_image;

/// Text files: only this much of the start is read…
const TEXT_BYTES: u64 = 32 * 1024;
/// …and shown, in lines of at most `LINE_CHARS`.
const TEXT_LINES: usize = 120;
const LINE_CHARS: usize = 240;
/// A folder lists this many of its entries.
const FOLDER_ITEMS: usize = 40;
/// Quick Look's picture: its longer side, in pixels (the card at 2x).
const THUMBNAIL_PIXELS: &str = "720";
/// `qlmanage` stuck on a strange file is given up on.
const THUMBNAIL_TIMEOUT: Duration = Duration::from_secs(4);
/// Previews kept; pictures are ~1 MB each.
const CACHE_LIMIT: usize = 16;

/// Shown as text in place; anything else goes to Quick Look.
const TEXT_EXTENSIONS: [&str; 62] = [
    "txt", "md", "markdown", "rst", "log", "csv", "tsv", "json", "jsonc", "yaml", "yml", "toml", "ini", "conf", "cfg",
    "env", "xml", "html", "htm", "css", "scss", "sass", "less", "js", "mjs", "cjs", "ts", "tsx", "jsx", "py", "rb",
    "go", "rs", "swift", "c", "cc", "cpp", "h", "hpp", "m", "mm", "java", "kt", "kts", "scala", "sh", "bash", "zsh",
    "fish", "sql", "lua", "php", "pl", "r", "ex", "exs", "hs", "dart", "vue", "svelte", "gradle", "lock",
];

#[derive(Clone)]
pub enum FilePreview {
    Text { text: String, is_cut: bool },
    Folder { items: Vec<FolderItem>, total: usize },
    Picture(Arc<RenderImage>),
    /// Nothing to show beyond the details (unreadable, empty, no thumbnail).
    Nothing,
}

#[derive(Clone)]
pub struct FolderItem {
    pub name: String,
    pub is_folder: bool,
}

/// Reads what `file` previews as. Blocking: run it off the main thread.
pub fn load_preview(file: &FileEntry) -> FilePreview {
    if file.is_folder {
        return folder_preview(&file.path);
    }
    if is_text_name(&file.name)
        && let Some(preview) = text_preview(&file.path)
    {
        return preview;
    }
    quick_look_picture(&file.path).map_or(FilePreview::Nothing, FilePreview::Picture)
}

fn is_text_name(name: &str) -> bool {
    match Path::new(name).extension().and_then(|ext| ext.to_str()) {
        Some(ext) => TEXT_EXTENSIONS.iter().any(|text| text.eq_ignore_ascii_case(ext)),
        // Makefile, LICENSE, Dockerfile…: tried as text, binary ones fall through.
        None => true,
    }
}

/// `None` for a binary file (a zero byte in the head).
fn text_preview(path: &Path) -> Option<FilePreview> {
    let mut head = Vec::new();
    fs::File::open(path).ok()?.take(TEXT_BYTES).read_to_end(&mut head).ok()?;
    if head.contains(&0) {
        return None;
    }
    let text = String::from_utf8_lossy(&head);
    let mut is_cut = head.len() as u64 == TEXT_BYTES;
    let mut lines = Vec::new();
    for line in text.lines() {
        if lines.len() == TEXT_LINES {
            is_cut = true;
            break;
        }
        let line = line.replace('\t', "    ");
        lines.push(match line.char_indices().nth(LINE_CHARS) {
            Some((cut, _)) => format!("{}…", &line[..cut]),
            None => line,
        });
    }
    Some(FilePreview::Text { text: lines.join("\n"), is_cut })
}

/// Folders first, then by name; hidden entries left out.
fn folder_preview(path: &Path) -> FilePreview {
    let Ok(entries) = fs::read_dir(path) else {
        return FilePreview::Nothing;
    };
    let mut items: Vec<FolderItem> = entries
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            let is_folder = entry.file_type().is_ok_and(|kind| kind.is_dir());
            (!name.starts_with('.')).then_some(FolderItem { name, is_folder })
        })
        .collect();
    items.sort_by(|a, b| b.is_folder.cmp(&a.is_folder).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase())));
    let total = items.len();
    items.truncate(FOLDER_ITEMS);
    FilePreview::Folder { items, total }
}

/// `qlmanage -t`: the picture Finder's Quick Look shows, as a PNG in a
/// scratch folder, decoded and the folder removed.
fn quick_look_picture(path: &Path) -> Option<Arc<RenderImage>> {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let scratch = std::env::temp_dir()
        .join(format!("cast-preview-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
    fs::create_dir_all(&scratch).ok()?;
    let picture = run_quick_look(path, &scratch).and_then(|png| decode_png_to_render_image(&png));
    let _ = fs::remove_dir_all(&scratch);
    picture
}

fn run_quick_look(path: &Path, scratch: &Path) -> Option<Vec<u8>> {
    let mut child = Command::new("/usr/bin/qlmanage")
        .args(["-t", "-s", THUMBNAIL_PIXELS, "-o"])
        .arg(scratch)
        .arg(path)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if started.elapsed() < THUMBNAIL_TIMEOUT => std::thread::sleep(Duration::from_millis(20)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    }
    let png = fs::read_dir(scratch).ok()?.flatten().find(|entry| entry.path().extension().is_some_and(|ext| ext == "png"))?;
    fs::read(png.path()).ok()
}

/// The previews kept, newest last, by file and its modification time (an
/// edited file previews anew), plus the ones being loaded.
#[derive(Default)]
pub struct FilePreviewCache {
    previews: VecDeque<((PathBuf, Option<SystemTime>), FilePreview)>,
    loading: HashSet<PathBuf>,
}

impl FilePreviewCache {
    pub fn get(&self, file: &FileEntry) -> Option<&FilePreview> {
        self.previews.iter().find(|((path, modified), _)| *path == file.path && *modified == file.modified).map(|(_, preview)| preview)
    }

    /// Whether `file` still needs a load started (marks it as loading).
    pub fn begin_load(&mut self, file: &FileEntry) -> bool {
        self.get(file).is_none() && self.loading.insert(file.path.clone())
    }

    /// The load ended; `preview` is `None` when it was abandoned.
    pub fn finish_load(&mut self, file: &FileEntry, preview: Option<FilePreview>) {
        self.loading.remove(&file.path);
        if let Some(preview) = preview {
            self.previews.retain(|((path, _), _)| *path != file.path);
            self.previews.push_back(((file.path.clone(), file.modified), preview));
            if self.previews.len() > CACHE_LIMIT {
                self.previews.pop_front();
            }
        }
    }

    /// Empties it, handing back the pictures so their GPU textures go too.
    pub fn take_pictures(&mut self) -> Vec<Arc<RenderImage>> {
        self.previews
            .drain(..)
            .filter_map(|(_, preview)| match preview {
                FilePreview::Picture(picture) => Some(picture),
                _ => None,
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(label: &str) -> PathBuf {
        let unique = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_nanos();
        let dir = std::env::temp_dir().join(format!("cast-preview-test-{label}-{}-{unique}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn entry(path: &Path, is_folder: bool) -> FileEntry {
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        FileEntry { name, path: path.to_path_buf(), is_folder, is_package: false, size: 0, modified: None }
    }

    #[test]
    fn text_files_show_their_first_lines() {
        let dir = temp_dir("text");
        let file = dir.join("notes.md");
        let body: String = (1..=200).map(|n| format!("line {n}\tend\n")).collect();
        fs::write(&file, body).unwrap();
        let FilePreview::Text { text, is_cut } = load_preview(&entry(&file, false)) else { panic!("text expected") };
        assert!(text.starts_with("line 1    end\nline 2"));
        assert_eq!(text.lines().count(), TEXT_LINES);
        assert!(is_cut);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn binary_files_are_not_text() {
        let dir = temp_dir("binary");
        let file = dir.join("blob");
        fs::write(&file, [0x7f, b'E', b'L', b'F', 0, 1, 2]).unwrap();
        assert!(text_preview(&file).is_none());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn folders_list_subfolders_first_without_hidden_files() {
        let dir = temp_dir("folder");
        fs::write(dir.join("b.txt"), "").unwrap();
        fs::write(dir.join(".hidden"), "").unwrap();
        fs::create_dir(dir.join("zeta")).unwrap();
        let FilePreview::Folder { items, total } = load_preview(&entry(&dir, true)) else { panic!("folder expected") };
        let names: Vec<_> = items.iter().map(|item| item.name.as_str()).collect();
        assert_eq!((names, total), (vec!["zeta", "b.txt"], 2));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn the_cache_keeps_the_newest_and_forgets_edited_files() {
        let mut cache = FilePreviewCache::default();
        let file = entry(Path::new("/tmp/a.txt"), false);
        assert!(cache.begin_load(&file));
        assert!(!cache.begin_load(&file), "already loading");
        cache.finish_load(&file, Some(FilePreview::Nothing));
        assert!(cache.get(&file).is_some());
        let edited = FileEntry { modified: Some(SystemTime::now()), ..file };
        assert!(cache.get(&edited).is_none());
    }
}
