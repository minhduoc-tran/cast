//! Only explicit Install and Update actions may download an extension.
use crate::plugin_registry;
use cast_config::Language;
use cast_engine::{PluginListing, PluginOffer, SearchHit, UpdateOffer};
use cast_indexing::AppEntry;
use std::{io, path::Path};

/// What is being done, and to which extension: one at a time.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct InstallProgress {
    offer: Option<PluginOffer>,
    state: InstallState,
    /// Cast itself is being updated.
    pub updates_cast: bool,
}

impl InstallProgress {
    pub fn new(offer: &PluginOffer, state: InstallState) -> Self {
        Self { offer: Some(offer.clone()), state, updates_cast: false }
    }

    /// Another install, update or uninstall must wait.
    pub fn is_busy(&self) -> bool {
        matches!(self.state, InstallState::Installing | InstallState::Updating | InstallState::Removing)
    }

    pub fn of(&self, offer: &PluginOffer) -> InstallState {
        if self.offer.as_ref().is_some_and(|item| item.bundle_id == offer.bundle_id) {
            self.state
        } else {
            InstallState::Ready
        }
    }

    pub fn updating_cast(self, updates_cast: bool) -> Self {
        Self { updates_cast, ..self }
    }

    /// The button on an update's row.
    pub fn update_label(&self, update: &UpdateOffer, language: Language) -> &'static str {
        let is_updating = match &update.plugin {
            Some(offer) => self.of(offer) == InstallState::Updating,
            None => self.updates_cast,
        };
        if is_updating {
            InstallState::Updating.label(language)
        } else {
            crate::extension_strings::ExtensionStrings::for_language(language).update
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum InstallState {
    #[default]
    Ready,
    Installing,
    Updating,
    Removing,
    Failed,
}

impl InstallState {
    pub fn label(self, language: Language) -> &'static str {
        match (self, language) {
            (Self::Ready, Language::En) => "Install",
            (Self::Ready, Language::Vi) => "Cài đặt",
            (Self::Installing, Language::En) => "Installing…",
            (Self::Installing, Language::Vi) => "Đang cài…",
            (Self::Updating, Language::En) => "Updating…",
            (Self::Updating, Language::Vi) => "Đang cập nhật…",
            (Self::Removing, Language::En) => "Uninstalling…",
            (Self::Removing, Language::Vi) => "Đang gỡ…",
            (Self::Failed, Language::En) => "Retry",
            (Self::Failed, Language::Vi) => "Thử lại",
        }
    }
}

pub fn installed_offer(hit: &SearchHit) -> Option<PluginOffer> {
    let app = hit.as_app()?;
    let root = cast_indexing::plugin_directory()?;
    if app.path.parent()? != root || !app.bundle_id.as_deref()?.starts_with(plugin_registry::PREFIX) {
        return None;
    }
    PluginListing::local(app)
}

pub fn available_update(offer: &PluginOffer, app: &AppEntry) -> Option<String> {
    let current = app.version.as_deref()?;
    (plugin_registry::valid(offer)
        && app.bundle_id.as_ref() == Some(&offer.bundle_id)
        && cast_system::is_newer_version(&offer.version, current))
    .then(|| offer.version.clone())
}

/// `hit` (a file, or an extension's app) waits for its confirming second ⌃X.
pub fn is_removal_armed(hit: &SearchHit, armed: Option<&Path>) -> bool {
    let path = match hit {
        SearchHit::File(file) => &file.path,
        SearchHit::App(app) if installed_offer(hit).is_some() => &app.path,
        _ => return false,
    };
    armed == Some(path.as_path())
}

#[cfg(target_os = "macos")]
fn is_bundle_of(plugin: &PluginOffer, app: &Path) -> bool {
    app.symlink_metadata().is_ok_and(|m| m.is_dir())
        && cast_indexing::app_entry_from_bundle(app)
            .is_some_and(|entry| entry.bundle_id.as_ref() == Some(&plugin.bundle_id))
}

#[cfg(target_os = "macos")]
fn managed(plugin: &PluginOffer, app: &Path) -> bool {
    cast_indexing::plugin_directory().is_some_and(|dir| app.parent() == Some(dir.as_path()))
        && is_bundle_of(plugin, app)
        && plugin.bundle_id.starts_with(plugin_registry::PREFIX)
        && app.join("Contents/Resources/CastCommands.plist").is_file()
}

/// Quits the extension if it runs, then moves its app to the Trash. Its
/// preferences stay for the next install.
#[cfg(target_os = "macos")]
pub fn uninstall(plugin: &PluginOffer, app: &Path) -> Result<(), String> {
    if !managed(plugin, app) {
        return Err(format!("{} is not {}", app.display(), plugin.name));
    }
    if !crate::macos_running_apps::quit_app(&plugin.bundle_id) {
        return Err(format!("{} did not quit", plugin.name));
    }
    crate::macos_file_operations::move_to_trash(app)
}

#[cfg(not(target_os = "macos"))]
pub fn uninstall(_: &PluginOffer, _: &Path) -> Result<(), String> {
    Err("unsupported".into())
}

#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
pub fn install(plugin: &PluginOffer, root: &Path) -> io::Result<()> {
    if !plugin_registry::valid(plugin) {
        return Err(io::Error::other("unknown plugin"));
    }
    // Before a download that could not be used.
    if root.join(format!("{}.app", plugin.name)).try_exists()? {
        return Err(io::ErrorKind::AlreadyExists.into());
    }
    install_archive(plugin, root, &plugin_registry::archive(plugin)?)
}

/// `install` from the archive's `bytes`, which must be the one `plugin` names.
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
pub fn install_archive(plugin: &PluginOffer, root: &Path, bytes: &[u8]) -> io::Result<()> {
    std::fs::create_dir_all(root)?;
    let target = root.join(format!("{}.app", plugin.name));
    if target.try_exists()? {
        return Err(io::ErrorKind::AlreadyExists.into());
    }
    let (_stage, app) = verify_and_extract(plugin, root, bytes)?;
    // RENAME_EXCL also protects an app created after the check above.
    rename(&app, &target, libc::RENAME_EXCL)
}

/// Replaces the installed `app` with the version in the registry, quitting it first
/// if it runs. Its preferences stay. On failure the installed app is untouched.
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
pub fn update(plugin: &PluginOffer, app: &Path) -> io::Result<()> {
    if !managed(plugin, app) {
        return Err(io::Error::other("not the extension"));
    }
    let root = app.parent().ok_or(io::ErrorKind::InvalidInput)?;
    let (_stage, new) = verify_and_extract(plugin, root, &plugin_registry::archive(plugin)?)?;
    if !managed(plugin, app)
        || cast_indexing::app_entry_from_bundle(app).and_then(|entry| available_update(plugin, &entry)).is_none()
    {
        return Err(io::Error::other("extension changed or already up to date"));
    }
    if !crate::macos_running_apps::quit_app(&plugin.bundle_id) {
        return Err(io::Error::other("the extension did not quit"));
    }
    // Swapped in one step; the old version goes away with the stage.
    rename(&new, app, libc::RENAME_SWAP)
}

#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn verify_and_extract(
    plugin: &PluginOffer,
    root: &Path,
    bytes: &[u8],
) -> io::Result<(tempfile::TempDir, std::path::PathBuf)> {
    use sha2::{Digest, Sha256};
    use std::{fs, io::Read, os::unix::fs::OpenOptionsExt, process::Command};

    if !plugin_registry::valid(plugin) || format!("{:x}", Sha256::digest(bytes)) != plugin.sha256 {
        return Err(io::Error::other("plugin checksum mismatch"));
    }
    let stage = tempfile::Builder::new().prefix(".cast-install-").tempdir_in(root)?;
    let folder = format!("{}.app", plugin.name);
    let app = stage.path().join(&folder);
    let mut zip = zip::ZipArchive::new(io::Cursor::new(bytes))?;
    if zip.len() > 4096 {
        return Err(io::Error::other("too many files"));
    }
    let mut remaining = 256 * 1024 * 1024;
    for i in 0..zip.len() {
        let entry = zip.by_index(i)?;
        let path = entry.enclosed_name().ok_or_else(|| io::Error::other("invalid path"))?;
        if !path.starts_with(&folder)
            || entry.is_symlink()
            || path.components().any(|p| !matches!(p, std::path::Component::Normal(_)))
        {
            return Err(io::Error::other("invalid bundle entry"));
        }
        if entry.is_dir() {
            continue;
        }
        let target = stage.path().join(path);
        fs::create_dir_all(target.parent().ok_or(io::ErrorKind::InvalidInput)?)?;
        let mode = if entry.unix_mode().unwrap_or(0) & 0o111 == 0 { 0o644 } else { 0o755 };
        let mut out = fs::OpenOptions::new().write(true).create_new(true).mode(mode).open(target)?;
        let copied = io::copy(&mut entry.take(remaining + 1), &mut out)?;
        if copied > remaining {
            return Err(io::Error::other("plugin too large"));
        }
        remaining -= copied;
    }
    let entry = cast_indexing::app_entry_from_bundle(&app).ok_or(io::ErrorKind::InvalidData)?;
    if !is_bundle_of(plugin, &app)
        || entry.version.as_ref() != Some(&plugin.version)
        || cast_indexing::plugin_commands(&[entry], stage.path()).is_empty()
        || !Command::new("/usr/bin/codesign").args(["--verify", "--strict", "--deep"]).arg(&app).status()?.success()
    {
        return Err(io::Error::other(format!("invalid {} bundle", plugin.name)));
    }
    Ok((stage, app))
}

#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn rename(from: &Path, to: &Path, flags: libc::c_uint) -> io::Result<()> {
    use std::{ffi::CString, os::unix::ffi::OsStrExt};

    let from = CString::new(from.as_os_str().as_bytes())?;
    let to = CString::new(to.as_os_str().as_bytes())?;
    // SAFETY: both pointers refer to live, NUL-terminated paths.
    if unsafe { libc::renamex_np(from.as_ptr(), to.as_ptr(), flags) } != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

#[cfg(not(all(target_os = "macos", target_arch = "aarch64")))]
pub fn install(_: &PluginOffer, _: &Path) -> io::Result<()> {
    Err(io::ErrorKind::Unsupported.into())
}

#[cfg(not(all(target_os = "macos", target_arch = "aarch64")))]
pub fn install_archive(_: &PluginOffer, _: &Path, _: &[u8]) -> io::Result<()> {
    Err(io::ErrorKind::Unsupported.into())
}

#[cfg(not(all(target_os = "macos", target_arch = "aarch64")))]
pub fn update(_: &PluginOffer, _: &Path) -> io::Result<()> {
    Err(io::ErrorKind::Unsupported.into())
}

#[cfg(all(test, target_os = "macos", target_arch = "aarch64"))]
mod tests {
    use super::*;
    use cast_commands::CommandLanguage::En;
    use cast_engine::SearchEngine;
    use sha2::{Digest, Sha256};
    use std::{fs, io::Write};

    fn offer() -> PluginOffer {
        PluginListing {
            name: "Demo".into(),
            bundle_id: format!("{}demo", plugin_registry::PREFIX),
            version: "1.2.0".into(),
            sha256: "a".repeat(64),
            ..Default::default()
        }
        .into()
    }

    fn create(root: &Path) -> std::path::PathBuf {
        let app = root.join("Demo.app");
        fs::create_dir_all(app.join("Contents/Resources")).unwrap();
        fs::write(app.join("Contents/Info.plist"), format!(
            "<plist><dict><key>CFBundleIdentifier</key><string>{}</string><key>CFBundleShortVersionString</key><string>1.1.0</string></dict></plist>",
            offer().bundle_id)).unwrap();
        manifest(&app, "First command");
        app
    }

    fn manifest(app: &Path, title: &str) {
        fs::write(
            app.join("Contents/Resources/CastCommands.plist"),
            format!("<plist><dict><key>hello</key><string>{title}</string></dict></plist>"),
        )
        .unwrap();
    }

    #[test]
    fn refresh_install_edit_and_remove_without_restarting() {
        let root = tempfile::tempdir().unwrap();
        let mut engine = SearchEngine::new(vec![]);
        engine.set_plugin_catalog(vec![offer()]);
        assert_eq!(engine.search("demo", 1, En), [SearchHit::InstallPlugin(offer())]);
        let app = create(root.path());
        assert!(engine.refresh_plugins(root.path()));
        assert!(!engine.refresh_plugins(root.path()));
        assert!(matches!(&engine.search("demo", 1, En)[..], [SearchHit::App(_)]));
        assert_eq!(engine.plugin_commands()[0].name, "First command");
        manifest(&app, "Renamed command");
        assert!(engine.refresh_plugins(root.path()));
        assert_eq!(engine.plugin_commands()[0].name, "Renamed command");
        engine.set_plugin_catalog(vec![]);
        assert!(matches!(&engine.search("@extensions demo", 1, En)[..], [SearchHit::App(_)]));
        engine.set_plugin_catalog(vec![offer()]);
        fs::remove_dir_all(app).unwrap();
        engine.refresh_plugins(root.path());
        assert!(engine.plugin_commands().is_empty());
        assert_eq!(engine.search("demo", 1, En), [SearchHit::InstallPlugin(offer())]);
    }

    #[test]
    fn update_only_for_matching_older_install() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = cast_indexing::app_entry_from_bundle(&create(dir.path())).unwrap();
        assert_eq!(available_update(&offer(), &app).as_deref(), Some("1.2.0"));
        for version in ["1.2.0", "1.11.0", "beta"] {
            app.version = Some(version.into());
            assert_eq!(available_update(&offer(), &app), None);
        }
        app.version = Some("1".into());
        app.bundle_id = Some("com.example.other".into());
        assert_eq!(available_update(&offer(), &app), None);
    }

    #[test]
    fn unmanaged_bundles_are_never_replaced_or_removed() {
        let dir = tempfile::tempdir().unwrap();
        let app = create(dir.path());
        assert_eq!(install(&offer(), dir.path()).unwrap_err().kind(), io::ErrorKind::AlreadyExists);
        assert!(update(&offer(), &app).is_err());
        assert!(uninstall(&offer(), &app).is_err());
        assert!(app.exists());
    }

    #[test]
    fn rejected_archives_leave_no_files() {
        let root = tempfile::tempdir().unwrap();
        assert!(verify_and_extract(&offer(), root.path(), b"wrong checksum").is_err());
        for path in ["Demo.app/../escape", "Other.app/file", "Demo.app/unsigned"] {
            let mut writer = zip::ZipWriter::new(io::Cursor::new(Vec::new()));
            writer.start_file(path, zip::write::SimpleFileOptions::default()).unwrap();
            writer.write_all(b"example").unwrap();
            let data = writer.finish().unwrap().into_inner();
            let mut item = offer();
            std::sync::Arc::make_mut(&mut item).sha256 = format!("{:x}", Sha256::digest(&data));
            assert!(verify_and_extract(&item, root.path(), &data).is_err());
            assert_eq!(root.path().read_dir().unwrap().count(), 0);
        }
    }

    #[test]
    fn progress_matches_local_and_registry_id() {
        let dir = tempfile::tempdir().unwrap();
        let local = PluginListing::local(&cast_indexing::app_entry_from_bundle(&create(dir.path())).unwrap()).unwrap();
        let progress = InstallProgress::new(&offer(), InstallState::Installing);
        assert!(progress.is_busy() && progress.of(&local) == InstallState::Installing);
    }

    #[test]
    fn removal_is_limited_to_apps_in_the_plugins_folder() {
        let Some(root) = cast_indexing::plugin_directory() else { return };
        let demo = |path: std::path::PathBuf| {
            SearchHit::App(AppEntry {
                id: "demo".into(),
                path,
                name: "Demo".into(),
                bundle_id: Some(offer().bundle_id.clone()),
                version: None,
            })
        };
        let path = root.join("Demo.app");
        assert!(is_removal_armed(&demo(path.clone()), Some(&path)));
        assert!(installed_offer(&demo(root.join("Other/Demo.app"))).is_none());
        assert!(installed_offer(&demo("/Applications/Demo.app".into())).is_none());
        assert!(installed_offer(&SearchHit::InstallPlugin(offer())).is_none());
    }

    /// Exercise real packages independently of the app's normal build and tests.
    #[test]
    #[ignore = "set CAST_PLUGIN_MIRROR to a directory produced by ./cast plugin build"]
    fn registry_packages_install_and_expose_commands() {
        assert!(std::env::var_os("CAST_PLUGIN_MIRROR").is_some());
        let offers = plugin_registry::refresh().unwrap();
        let dir = tempfile::tempdir().unwrap();
        let mut engine = SearchEngine::new(vec![]);
        engine.set_plugin_catalog(offers.clone());
        for item in offers {
            assert!(engine.search("@extensions", 512, En).contains(&SearchHit::InstallPlugin(item.clone())));
            install(&item, dir.path()).unwrap();
            engine.refresh_plugins(dir.path());
            let app = engine.installed_plugin(&item).unwrap();
            assert_eq!(app.version.as_ref(), Some(&item.version));
            let commands = cast_indexing::plugin_commands(std::slice::from_ref(app), dir.path());
            assert!(!commands.is_empty());
            for cmd in commands {
                assert!(engine.search(&cmd.name, 512, En).contains(&SearchHit::Plugin(cmd)));
            }
            let bytes = plugin_registry::archive(&item).unwrap();
            let (_stage, new) = verify_and_extract(&item, dir.path(), &bytes).unwrap();
            rename(&new, &app.path, libc::RENAME_SWAP).unwrap();
            assert!(is_bundle_of(&item, &app.path));
            println!("Verified {} {}", item.name, item.version);
        }
    }
}
