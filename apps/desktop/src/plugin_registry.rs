//! Only the Cast project's release can supply a catalog. Entries contain
//! checksums, never executable URLs or shell commands.
use cast_engine::{PluginListing, PluginOffer};
use std::{collections::HashSet, io, path::PathBuf};

const MAX_INDEX: u64 = 8 * 1024 * 1024;
pub const PREFIX: &str = "io.github.minhduoc-tran.cast.";

pub fn valid_name(name: &str) -> bool {
    (1..=80).contains(&name.len())
        && name.trim() == name
        && name.starts_with(|c: char| c.is_ascii_alphanumeric())
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || b" ._-".contains(&b))
}

pub fn valid_id(id: &str) -> bool {
    id.strip_prefix(PREFIX).is_some_and(|slug| {
        (1..=64).contains(&slug.len())
            && slug.starts_with(|c: char| c.is_ascii_alphanumeric())
            && slug.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    })
}

pub fn valid(item: &PluginListing) -> bool {
    valid_name(&item.name)
        && valid_id(&item.bundle_id)
        && item.version.split('.').count() == 3
        && item.version.split('.').all(|x| x.parse::<u32>().is_ok_and(|n| n.to_string() == x))
        && item.sha256.len() == 64
        && item.sha256.bytes().all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
        && item.icon.len() <= 100_000
        && [&item.changes, &item.changes_vi].iter().all(|s| s.len() <= 4096 && !s.contains(|c: char| c.is_control() && c != '\n'))
        && [&item.description, &item.description_vi].iter().all(|s| s.len() <= 800 && !s.contains(char::is_control))
}

#[derive(serde::Deserialize)]
struct Registry {
    schema: u32,
    plugins: Vec<serde_json::Value>,
}

pub fn parse(data: &[u8]) -> io::Result<Vec<PluginOffer>> {
    let index: Registry = serde_json::from_slice(data)?;
    if index.schema != 1 || index.plugins.len() > 512 {
        return Err(io::Error::other("unsupported plugin registry"));
    }
    let mut names = HashSet::new();
    let mut ids = HashSet::new();
    let mut offers = Vec::new();
    for entry in index.plugins {
        let Ok(item) = serde_json::from_value::<PluginListing>(entry) else { continue };
        let name = item.name.to_ascii_lowercase();
        if !valid(&item) || names.contains(&name) || ids.contains(&item.bundle_id) {
            continue;
        }
        names.insert(name);
        ids.insert(item.bundle_id.clone());
        offers.push(item.into());
    }
    if offers.is_empty() {
        return Err(io::Error::other("no valid extensions"));
    }
    Ok(offers)
}

#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
mod mac {
    use super::*;
    use std::{fs, io::Write, path::Path, process::Command};

    const RELEASE: &str = "https://github.com/minhduoc-tran/cast/releases/download/cast-plugins";

    // A debug-only mirror for testing without publishing. Never seed the release cache from it.
    fn mirror() -> Option<PathBuf> {
        if cfg!(debug_assertions) {
            return std::env::var_os("CAST_PLUGIN_MIRROR").map(PathBuf::from);
        }
        None
    }

    fn cache() -> io::Result<PathBuf> {
        let home = std::env::var_os("HOME").ok_or_else(|| io::Error::other("missing home"))?;
        Ok(PathBuf::from(home).join("Library/Caches/io.github.minhduoc-tran.cast/plugins"))
    }

    fn read(path: &Path, limit: u64) -> io::Result<Vec<u8>> {
        if fs::metadata(path)?.len() > limit {
            return Err(io::Error::other("plugin download too large"));
        }
        fs::read(path)
    }

    pub fn cached() -> Vec<PluginOffer> {
        let Some(root) = mirror().or_else(|| cache().ok()) else { return Vec::new() };
        read(&root.join("registry.json"), MAX_INDEX).and_then(|data| parse(&data)).unwrap_or_default()
    }

    fn download(file: &str, limit: u64, timeout: &str) -> io::Result<Vec<u8>> {
        if let Some(root) = mirror() {
            return read(&root.join(file), limit);
        }
        let tmp = tempfile::NamedTempFile::new()?;
        let status = Command::new("/usr/bin/curl")
            .args([
                "-q",
                "-fsSL",
                "--proto",
                "=https",
                "--proto-redir",
                "=https",
                "--max-redirs",
                "4",
                "--connect-timeout",
                "8",
                "--max-time",
                timeout,
                "--max-filesize",
                &limit.to_string(),
                "-o",
            ])
            .arg(tmp.path())
            .arg(format!("{RELEASE}/{file}"))
            .status()?;
        if !status.success() {
            return Err(io::Error::other(format!("download {file}: {status}")));
        }
        read(tmp.path(), limit)
    }

    pub fn refresh() -> io::Result<Vec<PluginOffer>> {
        let data = download("registry.json", MAX_INDEX, "20")?;
        let catalog = parse(&data)?;
        if mirror().is_none() {
            let dir = cache()?;
            fs::create_dir_all(&dir)?;
            let mut tmp = tempfile::NamedTempFile::new_in(&dir)?;
            tmp.write_all(&data)?;
            tmp.persist(dir.join("registry.json"))?;
        }
        Ok(catalog)
    }

    pub fn archive(item: &PluginListing) -> io::Result<Vec<u8>> {
        if !valid(item) {
            return Err(io::Error::other("invalid plugin"));
        }
        download(&format!("{}.zip", item.sha256), 100 * 1024 * 1024, "120")
    }
}

#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
pub use mac::*;
#[cfg(not(all(target_os = "macos", target_arch = "aarch64")))]
pub fn cached() -> Vec<PluginOffer> {
    Vec::new()
}
#[cfg(not(all(target_os = "macos", target_arch = "aarch64")))]
pub fn refresh() -> io::Result<Vec<PluginOffer>> {
    Ok(Vec::new())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bad_entries_cannot_hide_another_plugin_or_select_paths() {
        let good = serde_json::json!({"name":"First", "bundle_id":format!("{PREFIX}first"),
            "version":"1.2.0", "description":"Test", "sha256":"a".repeat(64), "icon":""});
        let mut broken = good.clone();
        broken["name"] = "../Other".into();
        let data = serde_json::json!({"schema":1,"plugins":[null, broken, good, good]});
        let items = parse(data.to_string().as_bytes()).unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].name, "First");
        assert!(items[0].changes.is_empty());
        assert_eq!(items[0].size, 0);
        let mut newer = good.clone();
        newer["changes_vi"] = "Dòng một\nDòng hai".into();
        newer["impact"] = "minor".into();
        newer["size"] = 980_000.into();
        let updated = serde_json::json!({"schema":1, "plugins":[newer]});
        let parsed = parse(updated.to_string().as_bytes()).unwrap();
        assert_eq!(parsed[0].changes_vi, "Dòng một\nDòng hai");
        assert_eq!(parsed[0].impact, "minor");
        assert_eq!(parsed[0].size, 980_000);
        assert!(!valid_id("com.apple.Finder"));
        assert!(!valid_name("/outside"));
        assert!(parse(br#"{"schema":2,"plugins":[]}"#).is_err());
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Status {
    #[default]
    Ready,
    Refreshing,
    Offline,
}
