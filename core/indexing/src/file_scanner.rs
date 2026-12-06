//! Files and folders under the folders file search covers: the user's home
//! folder always (`$HOME`, like Raycast; `~/Library` is skipped), plus extra
//! ones (another drive), minus the ones they skip. Walked breadth first:
//! shallow entries are the likelier targets, so they get in before the cap.
//!
//! Skipped: hidden entries, `.app` bundles (apps are indexed on their own)
//! and dependency or build output folders (`node_modules`, `target`…). A
//! package such as `.pages` or `.photoslibrary` is one file to the user: it
//! is listed, never entered. Symlinks are listed but not followed.

use std::collections::VecDeque;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// One file or folder found on disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileEntry {
    /// The file name, e.g. "Báo cáo Q3.pdf".
    pub name: String,
    pub path: PathBuf,
    pub is_folder: bool,
    /// A folder on disk that is one document (`.pages`); its size is unknown.
    pub is_package: bool,
    /// Bytes; 0 for folders and packages.
    pub size: u64,
    pub modified: Option<SystemTime>,
}

/// What a scan found, and the folders macOS refused to let it read (no
/// access granted under Privacy & Security → Files and Folders).
#[derive(Debug, Default)]
pub struct FileScan {
    pub entries: Vec<FileEntry>,
    pub unreadable_roots: Vec<PathBuf>,
}

/// Always scanned: the whole home folder of whoever runs cast.
pub const DEFAULT_FILE_FOLDERS: [&str; 1] = ["~"];
/// Caps the walk (and the memory, ~300 bytes an entry) when a folder is
/// huge. A developer's home folder 12 levels deep is ~35,000 entries.
pub const MAX_FILE_ENTRIES: usize = 60_000;

/// Never entered nor listed (compared lowercase). Only names no one gives a
/// folder of their own; anything else can be skipped in the settings.
const SKIPPED_FOLDER_NAMES: [&str; 8] =
    ["node_modules", "target", "deriveddata", "pods", "__pycache__", "venv", "site-packages", "library"];
/// Folders that are documents: listed as one file, never entered.
const PACKAGE_EXTENSIONS: [&str; 29] = [
    "bundle", "framework", "photoslibrary", "musiclibrary", "imovielibrary", "fcpbundle", "xcodeproj", "xcworkspace",
    "xcarchive", "dsym", "playground", "pkg", "mpkg", "rtfd", "pages", "numbers", "key", "logicx", "band", "plugin",
    "kext", "appex", "prefpane", "saver", "workflow", "scptd", "mlmodelc", "sparsebundle", "download",
];
/// Too big or too live to walk (as look refuses them).
const SYSTEM_FOLDERS: [&str; 5] = ["/", "/System", "/Library", "/private", "/Users"];

pub struct FileScanOptions {
    pub roots: Vec<PathBuf>,
    /// Not entered, nor listed, anywhere below the roots.
    pub skipped: Vec<PathBuf>,
    /// Levels below each root: entries right inside it are level 1.
    pub max_depth: usize,
    pub max_entries: usize,
}

impl FileScanOptions {
    /// The default folders plus `extra`, minus `skipped` (paths as absolute
    /// or `~/…` text; others are dropped), walked `depth` levels deep.
    pub fn new(extra: &[String], skipped: &[String], depth: usize) -> Self {
        let expand = |folders: &[String]| -> Vec<PathBuf> { folders.iter().filter_map(|f| expand_home(f)).collect() };
        let mut roots = default_roots();
        roots.extend(expand(extra));
        Self { roots, skipped: expand(skipped), max_depth: depth, max_entries: MAX_FILE_ENTRIES }
    }
}

/// [`DEFAULT_FILE_FOLDERS`] as paths.
pub fn default_roots() -> Vec<PathBuf> {
    DEFAULT_FILE_FOLDERS.iter().filter_map(|folder| expand_home(folder)).collect()
}

/// `~` and `~/x` become paths under `$HOME`; other paths must be absolute.
pub fn expand_home(folder: &str) -> Option<PathBuf> {
    let folder = folder.trim();
    let home = || std::env::var_os("HOME").map(PathBuf::from);
    match folder.strip_prefix('~') {
        Some("") => home(),
        Some(rest) => rest.strip_prefix('/').and_then(|rest| home().map(|home| home.join(rest))),
        None => Some(PathBuf::from(folder)).filter(|path| path.is_absolute()),
    }
}

/// The other way round: a path under `$HOME` written `~/…`, for the settings.
pub fn tilde_path(path: &Path) -> String {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    match home.as_deref().and_then(|home| path.strip_prefix(home).ok()) {
        Some(rest) if rest.as_os_str().is_empty() => "~".to_owned(),
        Some(rest) => format!("~/{}", rest.display()),
        None => path.display().to_string(),
    }
}

/// Why a folder can't be added to the scanned ones.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FolderProblem {
    NotAFolder,
    /// `/`, `/System`… : far too much to walk.
    SystemFolder,
    /// Inside a folder already scanned, or holding one: its files would be
    /// walked twice and spend the cap twice.
    AlreadyScanned,
}

/// Whether `folder` may join `scanned` (the default and extra folders).
pub fn check_new_folder(folder: &Path, scanned: &[PathBuf]) -> Result<(), FolderProblem> {
    if !folder.is_dir() {
        return Err(FolderProblem::NotAFolder);
    }
    let folder = canonical(folder);
    if SYSTEM_FOLDERS.iter().any(|system| folder == canonical(Path::new(system))) {
        return Err(FolderProblem::SystemFolder);
    }
    let overlaps = |root: &PathBuf| {
        let root = canonical(root);
        folder.starts_with(&root) || root.starts_with(&folder)
    };
    if scanned.iter().any(overlaps) {
        return Err(FolderProblem::AlreadyScanned);
    }
    Ok(())
}

/// Everything under `options.roots`, shallowest first. Unreadable folders are
/// skipped, never fatal. A root inside another root is walked only once.
pub fn scan_files(options: &FileScanOptions) -> FileScan {
    let skipped: Vec<PathBuf> = options.skipped.iter().map(|path| canonical(path)).collect();
    let is_skipped = |path: &Path| skipped.iter().any(|skip| path.starts_with(skip));
    let roots = distinct_roots(&options.roots).into_iter().filter(|root| !is_skipped(root));
    let mut queue: VecDeque<(PathBuf, usize)> = roots.map(|root| (root, 1)).collect();
    let mut scan = FileScan::default();
    while let Some((folder, depth)) = queue.pop_front() {
        let entries = match fs::read_dir(&folder) {
            Ok(entries) => entries,
            Err(error) => {
                // A root, or a folder right in one (`~/Desktop` under `~`):
                // macOS asks for access to those, and the user can grant it.
                if depth <= 2 && error.kind() == ErrorKind::PermissionDenied {
                    scan.unreadable_roots.push(folder);
                }
                continue;
            }
        };
        for entry in entries.flatten() {
            if scan.entries.len() >= options.max_entries {
                return scan;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            if is_skipped_name(&name) {
                continue;
            }
            let path = entry.path();
            let Ok(file_type) = entry.file_type() else {
                continue;
            };
            // `fs::metadata` follows a symlink to say what it points at.
            let Ok(metadata) = (if file_type.is_symlink() { fs::metadata(&path) } else { entry.metadata() }) else {
                continue;
            };
            let entry = entry_from_metadata(name, path, &metadata);
            if entry.is_folder && (is_skipped_folder(&entry.name) || is_skipped(&entry.path)) {
                continue;
            }
            if entry.is_folder && !file_type.is_symlink() && depth < options.max_depth {
                queue.push_back((entry.path.clone(), depth + 1));
            }
            scan.entries.push(entry);
        }
    }
    scan
}

/// The file or folder at `path` as a scan would list it; `None` when it is
/// gone. For one remembered path (`@recent`), not for walking folders.
pub fn file_entry_at(path: &Path) -> Option<FileEntry> {
    let metadata = fs::metadata(path).ok()?;
    let name = path.file_name()?.to_string_lossy().into_owned();
    Some(entry_from_metadata(name, path.to_path_buf(), &metadata))
}

fn entry_from_metadata(name: String, path: PathBuf, metadata: &fs::Metadata) -> FileEntry {
    let is_package = metadata.is_dir() && is_package_name(&name);
    let is_folder = metadata.is_dir() && !is_package;
    let size = if metadata.is_file() { metadata.len() } else { 0 };
    FileEntry { name, path, is_folder, is_package, size, modified: metadata.modified().ok() }
}

/// The real path (`~/documents` → `/Users/me/Documents`, symlinks resolved),
/// or the path as given when it doesn't exist.
fn canonical(path: &Path) -> PathBuf {
    fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

/// Real paths, without duplicates and without roots nested in another root.
fn distinct_roots(roots: &[PathBuf]) -> Vec<PathBuf> {
    let mut roots: Vec<PathBuf> = roots.iter().map(|root| canonical(root)).collect();
    roots.sort();
    roots.dedup();
    let nested = |root: &Path, all: &[PathBuf]| all.iter().any(|other| other != root && root.starts_with(other));
    roots.iter().filter(|root| !nested(root, &roots)).cloned().collect()
}

/// Hidden files, `.app` bundles, and Finder's `Icon\r` (a folder's custom icon).
fn is_skipped_name(name: &str) -> bool {
    name.starts_with('.') || name == "Icon\r" || extension_of(name).is_some_and(|ext| ext.eq_ignore_ascii_case("app"))
}

fn is_skipped_folder(name: &str) -> bool {
    let lower = name.to_lowercase();
    SKIPPED_FOLDER_NAMES.contains(&lower.as_str())
}

fn is_package_name(name: &str) -> bool {
    extension_of(name).is_some_and(|ext| PACKAGE_EXTENSIONS.iter().any(|package| package.eq_ignore_ascii_case(ext)))
}

fn extension_of(name: &str) -> Option<&str> {
    Path::new(name).extension().and_then(|ext| ext.to_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fresh folder under the system temp dir, removed when dropped.
    struct TempTree(PathBuf);

    impl TempTree {
        fn new(label: &str) -> Self {
            let unique = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_nanos();
            let root = std::env::temp_dir().join(format!("cast-file-scan-{label}-{}-{unique}", std::process::id()));
            fs::create_dir_all(&root).unwrap();
            Self(root)
        }

        fn file(&self, relative: &str) -> &Self {
            let path = self.0.join(relative);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, b"hello").unwrap();
            self
        }

        fn folder(&self, relative: &str) -> &Self {
            fs::create_dir_all(self.0.join(relative)).unwrap();
            self
        }

        fn scan(&self, max_depth: usize, max_entries: usize) -> Vec<FileEntry> {
            let options = FileScanOptions { roots: vec![self.0.clone()], skipped: Vec::new(), max_depth, max_entries };
            scan_files(&options).entries
        }
    }

    impl Drop for TempTree {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn names(entries: &[FileEntry]) -> Vec<&str> {
        let mut names: Vec<&str> = entries.iter().map(|entry| entry.name.as_str()).collect();
        names.sort();
        names
    }

    #[test]
    fn lists_files_and_folders_with_their_size() {
        let tree = TempTree::new("basic");
        tree.file("notes.txt").file("Projects/plan.md");
        let found = tree.scan(4, MAX_FILE_ENTRIES);
        assert_eq!(names(&found), ["Projects", "notes.txt", "plan.md"]);
        let notes = found.iter().find(|entry| entry.name == "notes.txt").unwrap();
        assert!(!notes.is_folder);
        assert_eq!(notes.size, 5);
        assert!(notes.modified.is_some());
        assert!(found.iter().find(|entry| entry.name == "Projects").unwrap().is_folder);
    }

    #[test]
    fn skips_hidden_apps_and_build_folders() {
        let tree = TempTree::new("skips");
        tree.file(".secret").file(".git/config").file("node_modules/lib.js").file("Target/out.o");
        // A folder someone named "Build" is theirs: kept.
        tree.file("Build/notes.txt");
        tree.folder("Tool.app/Contents").file("keep.txt");
        assert_eq!(names(&tree.scan(4, MAX_FILE_ENTRIES)), ["Build", "keep.txt", "notes.txt"]);
    }

    #[test]
    fn packages_are_one_file() {
        let tree = TempTree::new("packages");
        tree.file("Report.pages/Index.zip");
        let found = tree.scan(4, MAX_FILE_ENTRIES);
        assert_eq!(names(&found), ["Report.pages"]);
        assert!(!found[0].is_folder && found[0].is_package);
    }

    #[test]
    fn depth_counts_levels_below_the_root() {
        let tree = TempTree::new("depth");
        tree.file("a/b/c/deep.txt");
        assert_eq!(names(&tree.scan(2, MAX_FILE_ENTRIES)), ["a", "b"]);
        assert_eq!(names(&tree.scan(4, MAX_FILE_ENTRIES)), ["a", "b", "c", "deep.txt"]);
    }

    #[test]
    fn the_cap_keeps_the_shallowest_entries() {
        let tree = TempTree::new("cap");
        tree.file("top.txt").file("sub/inner.txt");
        assert_eq!(names(&tree.scan(4, 2)), ["sub", "top.txt"]);
    }

    #[test]
    fn nested_roots_are_walked_once() {
        let tree = TempTree::new("nested");
        tree.file("sub/inner.txt");
        let options = FileScanOptions {
            roots: vec![tree.0.join("sub"), tree.0.clone(), tree.0.clone()],
            skipped: Vec::new(),
            max_depth: 4,
            max_entries: MAX_FILE_ENTRIES,
        };
        assert_eq!(names(&scan_files(&options).entries), ["inner.txt", "sub"]);
    }

    #[test]
    fn missing_roots_are_not_fatal() {
        let options = FileScanOptions {
            roots: vec![PathBuf::from("/definitely/not/here")],
            skipped: Vec::new(),
            max_depth: 4,
            max_entries: MAX_FILE_ENTRIES,
        };
        let scan = scan_files(&options);
        assert!(scan.entries.is_empty() && scan.unreadable_roots.is_empty());
    }

    #[test]
    fn skipped_folders_are_left_out() {
        let tree = TempTree::new("skipped");
        tree.file("keep/a.txt").file("private/b.txt");
        let options = FileScanOptions {
            roots: vec![tree.0.clone()],
            skipped: vec![tree.0.join("private")],
            max_depth: 4,
            max_entries: MAX_FILE_ENTRIES,
        };
        assert_eq!(names(&scan_files(&options).entries), ["a.txt", "keep"]);
    }

    #[test]
    fn new_folders_must_not_overlap_the_scanned_ones() {
        let tree = TempTree::new("check");
        tree.folder("docs/inner").folder("other").file("file.txt");
        let scanned = [tree.0.join("docs")];
        assert_eq!(check_new_folder(&tree.0.join("other"), &scanned), Ok(()));
        assert_eq!(check_new_folder(&tree.0.join("docs/inner"), &scanned), Err(FolderProblem::AlreadyScanned));
        assert_eq!(check_new_folder(&tree.0, &scanned), Err(FolderProblem::AlreadyScanned));
        assert_eq!(check_new_folder(&tree.0.join("file.txt"), &scanned), Err(FolderProblem::NotAFolder));
        assert_eq!(check_new_folder(Path::new("/"), &scanned), Err(FolderProblem::SystemFolder));
        assert_eq!(check_new_folder(Path::new("/System"), &scanned), Err(FolderProblem::SystemFolder));
    }

    #[test]
    fn home_paths_are_written_with_a_tilde() {
        let home = PathBuf::from(std::env::var_os("HOME").unwrap());
        assert_eq!(tilde_path(&home.join("working")), "~/working");
        assert_eq!(tilde_path(&home), "~");
        assert_eq!(tilde_path(Path::new("/Volumes/Data")), "/Volumes/Data");
    }

    #[test]
    fn home_is_expanded() {
        let home = PathBuf::from(std::env::var_os("HOME").unwrap());
        assert_eq!(expand_home("~"), Some(home.clone()));
        assert_eq!(expand_home("~/Documents"), Some(home.join("Documents")));
        assert_eq!(expand_home("/tmp"), Some(PathBuf::from("/tmp")));
        assert_eq!(expand_home("relative/path"), None);
        assert_eq!(expand_home("~other/x"), None);
    }
}
