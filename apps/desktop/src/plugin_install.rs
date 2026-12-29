//! Cast ships a signed, optional Color Picker archive. Never install a path or
//! a URL supplied by search input or by a third-party command manifest.
use cast_config::Language;
use cast_engine::{PluginOffer, SearchHit};
use std::{io, path::Path};

#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
pub const CATALOG: &[PluginOffer] =
    &[PluginOffer { name: env!("PICKER_CFBundleName"), bundle_id: env!("PICKER_CFBundleIdentifier") }];
#[cfg(not(all(target_os = "macos", target_arch = "aarch64")))]
pub const CATALOG: &[PluginOffer] = &[];

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum InstallState {
    #[default]
    Ready,
    Installing,
    Removing,
    Failed,
}

impl InstallState {
    /// Another install or uninstall must wait.
    pub fn is_busy(self) -> bool {
        matches!(self, Self::Installing | Self::Removing)
    }

    pub fn label(self, language: Language) -> &'static str {
        match (self, language) {
            (Self::Ready, Language::En) => "Install",
            (Self::Ready, Language::Vi) => "Cài đặt",
            (Self::Installing, Language::En) => "Installing…",
            (Self::Installing, Language::Vi) => "Đang cài…",
            (Self::Removing, Language::En) => "Uninstalling…",
            (Self::Removing, Language::Vi) => "Đang gỡ…",
            (Self::Failed, Language::En) => "Retry",
            (Self::Failed, Language::Vi) => "Thử lại",
        }
    }
}

/// The extension `hit` is the installed app of, if any.
pub fn installed_offer(hit: &SearchHit) -> Option<PluginOffer> {
    let id = hit.as_app()?.bundle_id.as_deref()?;
    CATALOG.iter().copied().find(|offer| offer.bundle_id == id)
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

/// Quits the extension if it runs, then moves its app to the Trash. Its
/// preferences stay for the next install.
#[cfg(target_os = "macos")]
pub fn uninstall(plugin: PluginOffer, app: &Path) -> Result<(), String> {
    // Read again: what is at `app` may have changed since the scan.
    let is_extension = CATALOG.contains(&plugin)
        && cast_indexing::app_entry_from_bundle(app)
            .is_some_and(|entry| entry.bundle_id.as_deref() == Some(plugin.bundle_id));
    if !is_extension {
        return Err(format!("{} is not {}", app.display(), plugin.name));
    }
    if !crate::macos_running_apps::quit_app(plugin.bundle_id) {
        return Err(format!("{} did not quit", plugin.name));
    }
    crate::macos_file_operations::move_to_trash(app)
}

#[cfg(not(target_os = "macos"))]
pub fn uninstall(_: PluginOffer, _: &Path) -> Result<(), String> {
    Err("unsupported".into())
}

#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
pub fn install(plugin: PluginOffer, root: &Path) -> io::Result<()> {
    use std::{ffi::CString, fs, os::unix::ffi::OsStrExt, process::Command};

    if !CATALOG.contains(&plugin) {
        return Err(io::Error::other("unknown plugin"));
    }
    fs::create_dir_all(root)?;
    let name = format!("{}.app", plugin.name);
    let target = root.join(&name);
    if target.try_exists()? {
        return Err(io::ErrorKind::AlreadyExists.into());
    }
    // A private directory on the destination volume lets us publish the
    // verified bundle atomically. Dropping it cleans up even on failure.
    let stage = tempfile::Builder::new().prefix(".cast-install-").tempdir_in(root)?;
    let archive = stage.path().join("picker.zip");
    fs::write(&archive, include_bytes!(concat!(env!("OUT_DIR"), "/color-picker.zip")))?;
    let unpack = Command::new("/usr/bin/ditto").args(["-x", "-k"]).arg(&archive).arg(stage.path()).status()?;
    let app = stage.path().join(&name);
    if !unpack.success()
        || !cast_indexing::app_entry_from_bundle(&app)
            .is_some_and(|entry| entry.bundle_id.as_deref() == Some(plugin.bundle_id))
    {
        return Err(io::Error::other("invalid Color Picker archive"));
    }
    if !Command::new("/usr/bin/codesign").args(["--verify", "--strict", "--deep"]).arg(&app).status()?.success() {
        return Err(io::Error::other("Color Picker signature verification failed"));
    }
    let from = CString::new(app.as_os_str().as_bytes())?;
    let to = CString::new(target.as_os_str().as_bytes())?;
    // SAFETY: both pointers refer to live, NUL-terminated paths. RENAME_EXCL
    // also protects an app created after the initial existence check.
    if unsafe { libc::renamex_np(from.as_ptr(), to.as_ptr(), libc::RENAME_EXCL) } != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

#[cfg(not(all(target_os = "macos", target_arch = "aarch64")))]
pub fn install(_: PluginOffer, _: &Path) -> io::Result<()> {
    Err(io::ErrorKind::Unsupported.into())
}

#[cfg(all(test, target_os = "macos", target_arch = "aarch64"))]
mod tests {
    use super::*;
    use cast_commands::CommandLanguage::En;
    use cast_engine::SearchEngine;

    #[test]
    fn install_refresh_search_and_remove_without_restarting() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("Cast Plugins");
        let picker = CATALOG[0];
        let mut engine = SearchEngine::new(vec![]);
        engine.set_plugin_catalog(CATALOG);
        let search = |engine: &SearchEngine| engine.search("color picker", 1, En);
        assert_eq!(search(&engine), [SearchHit::InstallPlugin(picker)]);
        assert!(!dir.exists());
        install(picker, &dir).unwrap();
        engine.refresh_plugin(&dir, picker);
        engine.refresh_plugin(&dir, picker);
        assert!(matches!(&search(&engine)[..], [SearchHit::App(a)] if a.name == "Color Picker"));
        assert_eq!(engine.app_count(), 1);
        let apps = cast_indexing::scan_applications(&[dir.clone()]);
        assert_eq!(cast_indexing::plugin_commands(&apps, &dir).len(), 6);
        assert_eq!(apps[0].version.as_deref(), Some(env!("PICKER_CFBundleShortVersionString")));
        assert!(matches!(&engine.search("color wheel", 1, En)[..], [SearchHit::Plugin(cmd)] if cmd.id == "wheel"));
        assert_eq!(install(picker, &dir).unwrap_err().kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
        std::fs::remove_dir_all(dir.join("Color Picker.app")).unwrap();
        engine.refresh_plugin(&dir, picker);
        assert_eq!(search(&engine), [SearchHit::InstallPlugin(picker)]);
        assert!(engine.search("color wheel", 5, En).iter().all(|hit| !matches!(hit, SearchHit::Plugin(_))));
    }

    // Only the refusals: a real uninstall would land in the user's own Trash.
    #[test]
    fn uninstall_refuses_anything_but_the_extension() {
        let dir = tempfile::tempdir().unwrap();
        let other = dir.path().join("Color Picker.app");
        std::fs::create_dir_all(other.join("Contents")).unwrap();
        let plist = r#"<plist version="1.0"><dict><key>CFBundleIdentifier</key><string>someone.else</string></dict></plist>"#;
        std::fs::write(other.join("Contents/Info.plist"), plist).unwrap();
        assert!(uninstall(CATALOG[0], &other).is_err());
        assert!(other.exists());
        assert!(uninstall(CATALOG[0], &dir.path().join("Missing.app")).is_err());
    }

    #[test]
    fn only_the_installed_extension_can_be_uninstalled() {
        let app = |bundle_id: &str| {
            SearchHit::App(cast_indexing::AppEntry {
                id: "/A.app".into(),
                name: "A".into(),
                path: "/A.app".into(),
                version: None,
                bundle_id: Some(bundle_id.into()),
            })
        };
        let picker = app(CATALOG[0].bundle_id);
        assert_eq!(installed_offer(&picker), Some(CATALOG[0]));
        assert!(is_removal_armed(&picker, Some(Path::new("/A.app"))));
        assert!(!is_removal_armed(&picker, None));
        assert!(!is_removal_armed(&app("com.apple.Safari"), Some(Path::new("/A.app"))));
        assert_eq!(installed_offer(&SearchHit::InstallPlugin(CATALOG[0])), None);
    }

    #[test]
    fn never_replace_an_existing_bundle() {
        let dir = tempfile::tempdir().unwrap();
        let existing = dir.path().join("Color Picker.app");
        std::fs::create_dir(&existing).unwrap();
        assert_eq!(install(CATALOG[0], dir.path()).unwrap_err().kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(std::fs::read_dir(existing).unwrap().count(), 0);
    }
}
