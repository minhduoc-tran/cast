//! File search text per language (the results and Settings → Files), plus
//! how a file's path, size, kind and date are written out (kept apart from
//! `ui_strings`, which is long enough).

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use cast_config::Language;
use cast_indexing::{FileEntry, FolderProblem, tilde_path};

use crate::local_clock::local_time_at;

pub struct FileSearchStrings {
    pub placeholder: &'static str,
    pub no_match: &'static str,
    pub scanning: &'static str,
    pub kind_file: &'static str,
    pub kind_folder: &'static str,
    pub detail_kind: &'static str,
    pub detail_where: &'static str,
    pub detail_size: &'static str,
    pub detail_modified: &'static str,
    /// After a folder preview's last entry: "+12 mục khác".
    pub preview_more: &'static str,
    pub settings_tab: &'static str,
    pub settings_always: &'static str,
    pub settings_extra: &'static str,
    pub settings_skipped: &'static str,
    pub settings_depth: &'static str,
    pub settings_depth_unit: &'static str,
    pub settings_add: &'static str,
    pub settings_none: &'static str,
    pub settings_missing: &'static str,
    pub settings_not_scanned: &'static str,
    pub picker_prompt: &'static str,
    language: Language,
}

const ENGLISH_MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

impl FileSearchStrings {
    pub fn for_language(language: Language) -> &'static Self {
        match language {
            Language::Vi => &VIETNAMESE,
            Language::En => &ENGLISH,
        }
    }

    /// The row label and detail badge: "File" / "Folder".
    pub fn kind(&self, file: &FileEntry) -> &'static str {
        if file.is_folder { self.kind_folder } else { self.kind_file }
    }

    /// "PDF file" / "Tệp PDF" from the extension; "Folder" for a folder.
    pub fn kind_detail(&self, file: &FileEntry) -> String {
        let extension = Path::new(&file.name).extension().and_then(|ext| ext.to_str());
        match (file.is_folder, extension, self.language) {
            (true, _, _) => self.kind_folder.to_owned(),
            (false, None, _) => self.kind_file.to_owned(),
            (false, Some(ext), Language::Vi) => format!("Tệp {}", ext.to_uppercase()),
            (false, Some(ext), Language::En) => format!("{} file", ext.to_uppercase()),
        }
    }

    /// Like Finder: powers of 1000, one decimal below 10 ("1,2 MB" / "1.2 MB").
    pub fn size(&self, bytes: u64) -> String {
        const UNITS: [&str; 4] = ["KB", "MB", "GB", "TB"];
        if bytes < 1000 {
            return match self.language {
                Language::Vi => format!("{bytes} byte"),
                Language::En if bytes == 1 => "1 byte".to_owned(),
                Language::En => format!("{bytes} bytes"),
            };
        }
        let (mut value, mut unit) = (bytes as f64 / 1000., 0);
        while value >= 999.95 && unit < UNITS.len() - 1 {
            value /= 1000.;
            unit += 1;
        }
        let number = if value < 9.95 { format!("{value:.1}") } else { format!("{value:.0}") };
        let number = if self.language == Language::Vi { number.replace('.', ",") } else { number };
        format!("{number} {}", UNITS[unit])
    }

    /// Local time: "06/12/2026 13:45" / "Dec 6, 2026 13:45". `None` before
    /// 1970 (broken metadata, e.g. from some zip files).
    pub fn date(&self, time: SystemTime) -> Option<String> {
        let seconds = time.duration_since(UNIX_EPOCH).ok()?.as_secs() as i64;
        let local = local_time_at(seconds);
        let clock = format!("{:02}:{:02}", local.hour, local.minute);
        Some(match self.language {
            Language::Vi => format!("{:02}/{:02}/{} {clock}", local.day, local.month, local.year),
            Language::En => {
                let month = ENGLISH_MONTHS[(local.month as usize).saturating_sub(1) % 12];
                format!("{month} {}, {} {clock}", local.day, local.year)
            }
        })
    }

    /// macOS didn't let cast read `folder` (Privacy & Security → Files and Folders).
    pub fn no_access(&self, folder: &Path) -> String {
        match self.language {
            Language::Vi => format!(
                "Chưa có quyền đọc {}: cấp trong Cài đặt hệ thống › Quyền riêng tư & Bảo mật › Tệp và thư mục",
                tilde_path(folder)
            ),
            Language::En => format!(
                "No access to {}: allow it in System Settings › Privacy & Security › Files and Folders",
                tilde_path(folder)
            ),
        }
    }

    /// Settings → Files status: "Đã quét 591 mục" / "591 items indexed".
    pub fn indexed(&self, count: usize) -> String {
        match self.language {
            Language::Vi => format!("Đã quét {count} mục"),
            Language::En if count == 1 => "1 item indexed".to_owned(),
            Language::En => format!("{count} items indexed"),
        }
    }

    /// Why a picked folder wasn't added.
    pub fn folder_problem(&self, problem: FolderProblem) -> &'static str {
        match (self.language, problem) {
            (Language::Vi, FolderProblem::NotAFolder) => "Hãy chọn một thư mục",
            (Language::Vi, FolderProblem::SystemFolder) => "Thư mục hệ thống này quá lớn để quét",
            (Language::Vi, FolderProblem::AlreadyScanned) => {
                "Thư mục này đã nằm trong vùng quét, hoặc chứa một thư mục đang quét"
            }
            (Language::En, FolderProblem::NotAFolder) => "Please choose a folder",
            (Language::En, FolderProblem::SystemFolder) => "That system folder is too big to scan",
            (Language::En, FolderProblem::AlreadyScanned) => "That folder is already scanned, or holds one that is",
        }
    }
}

/// The folder a file is in, with the home folder written `~`.
pub fn parent_folder(path: &Path) -> String {
    tilde_path(path.parent().unwrap_or(path))
}

const VIETNAMESE: FileSearchStrings = FileSearchStrings {
    placeholder: "Tìm tệp và thư mục…",
    no_match: "Không có tệp nào khớp",
    scanning: "Đang quét thư mục…",
    kind_file: "Tệp",
    kind_folder: "Thư mục",
    detail_kind: "Loại",
    detail_where: "Nằm trong",
    detail_size: "Dung lượng",
    detail_modified: "Sửa lúc",
    preview_more: "mục khác",
    settings_tab: "Tệp",
    settings_always: "Luôn quét",
    settings_extra: "Quét thêm",
    settings_skipped: "Bỏ qua",
    settings_depth: "Độ sâu",
    settings_depth_unit: "cấp thư mục",
    settings_add: "+ Thêm…",
    settings_none: "Chưa có",
    settings_missing: "không tìm thấy",
    settings_not_scanned: "Chưa quét",
    picker_prompt: "Chọn",
    language: Language::Vi,
};

const ENGLISH: FileSearchStrings = FileSearchStrings {
    placeholder: "Search files and folders…",
    no_match: "No matching files",
    scanning: "Scanning folders…",
    kind_file: "File",
    kind_folder: "Folder",
    detail_kind: "Kind",
    detail_where: "Where",
    detail_size: "Size",
    detail_modified: "Modified",
    preview_more: "more",
    settings_tab: "Files",
    settings_always: "Always scanned",
    settings_extra: "Also scan",
    settings_skipped: "Skip",
    settings_depth: "Depth",
    settings_depth_unit: "folder levels",
    settings_add: "+ Add…",
    settings_none: "None",
    settings_missing: "not found",
    settings_not_scanned: "Not scanned yet",
    picker_prompt: "Choose",
    language: Language::En,
};

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn entry(name: &str, is_folder: bool) -> FileEntry {
        FileEntry { name: name.into(), path: PathBuf::from(name), is_folder, is_package: false, size: 0, modified: None }
    }

    #[test]
    fn sizes_read_like_finder() {
        let (vi, en) = (FileSearchStrings::for_language(Language::Vi), FileSearchStrings::for_language(Language::En));
        assert_eq!(en.size(1), "1 byte");
        assert_eq!(en.size(999), "999 bytes");
        assert_eq!(en.size(1_000), "1.0 KB");
        assert_eq!(en.size(1_234_567), "1.2 MB");
        assert_eq!(vi.size(1_234_567), "1,2 MB");
        assert_eq!(en.size(45_600_000), "46 MB");
        assert_eq!(en.size(999_999), "1.0 MB");
        assert_eq!(en.size(3_000_000_000_000_000), "3000 TB");
    }

    #[test]
    fn kinds_come_from_the_extension() {
        let (vi, en) = (FileSearchStrings::for_language(Language::Vi), FileSearchStrings::for_language(Language::En));
        assert_eq!(en.kind_detail(&entry("Report.pdf", false)), "PDF file");
        assert_eq!(vi.kind_detail(&entry("Báo cáo.xlsx", false)), "Tệp XLSX");
        assert_eq!(en.kind_detail(&entry("Makefile", false)), "File");
        assert_eq!(vi.kind_detail(&entry("Projects", true)), "Thư mục");
    }

    #[test]
    fn dates_before_1970_are_unknown() {
        let en = FileSearchStrings::for_language(Language::En);
        assert_eq!(en.date(UNIX_EPOCH - std::time::Duration::from_secs(60)), None);
        assert!(en.date(UNIX_EPOCH + std::time::Duration::from_secs(1_781_524_800)).unwrap().starts_with("Jun 15, 2026"));
    }

    #[test]
    fn parent_folder_uses_tilde_for_home() {
        let home = PathBuf::from(std::env::var_os("HOME").unwrap());
        assert_eq!(parent_folder(&home.join("Documents/a.txt")), "~/Documents");
        assert_eq!(parent_folder(&home.join("a.txt")), "~");
        assert_eq!(parent_folder(Path::new("/tmp/x/a.txt")), "/tmp/x");
    }
}
