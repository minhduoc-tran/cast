//! Cast ships its optional extensions as signed archives. Never install a path or
//! a URL supplied by search input or by a third-party command manifest.
use cast_config::Language;
use cast_engine::{PluginOffer, SearchHit};
use cast_indexing::AppEntry;
use std::{io, path::Path};

/// An extension inside this build of Cast.
pub struct ShippedExtension {
    pub offer: PluginOffer,
    pub version: &'static str,
    /// The zipped app.
    archive: &'static [u8],
    /// PNG, for the search result before it is installed.
    pub icon: &'static [u8],
}

// `SHIPPED`, written by build.rs; empty on other platforms.
include!(concat!(env!("OUT_DIR"), "/shipped_extensions.rs"));

pub const CATALOG: &[PluginOffer] = &{
    let mut offers = [PluginOffer { name: "", bundle_id: "" }; SHIPPED.len()];
    let mut index = 0;
    while index < offers.len() {
        offers[index] = SHIPPED[index].offer;
        index += 1;
    }
    offers
};

pub fn shipped(offer: PluginOffer) -> Option<&'static ShippedExtension> {
    SHIPPED.iter().find(|extension| extension.offer == offer)
}

/// What is being done, and to which extension: one at a time.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct InstallProgress {
    offer: Option<PluginOffer>,
    state: InstallState,
}

impl InstallProgress {
    pub fn new(offer: PluginOffer, state: InstallState) -> Self {
        Self { offer: Some(offer), state }
    }

    /// Another install, update or uninstall must wait.
    pub fn is_busy(self) -> bool {
        matches!(self.state, InstallState::Installing | InstallState::Updating | InstallState::Removing)
    }

    pub fn of(self, offer: PluginOffer) -> InstallState {
        if self.offer == Some(offer) { self.state } else { InstallState::Ready }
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

/// The extension `hit` is the installed app of, if any.
pub fn installed_offer(hit: &SearchHit) -> Option<PluginOffer> {
    let id = hit.as_app()?.bundle_id.as_deref()?;
    CATALOG.iter().copied().find(|offer| offer.bundle_id == id)
}

/// The version Cast ships, if it is newer than the installed `app`.
pub fn available_update(app: &AppEntry) -> Option<&'static str> {
    let offer = CATALOG.iter().find(|offer| app.bundle_id.as_deref() == Some(offer.bundle_id))?;
    let shipped = shipped(*offer)?.version;
    let parts = |version: &str| version.split('.').map(|part| part.parse().ok()).collect::<Option<Vec<u32>>>();
    (parts(app.version.as_deref()?)? < parts(shipped)?).then_some(shipped)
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

/// Reads `app` again: what is there may have changed since the scan.
#[cfg(target_os = "macos")]
fn is_bundle_of(plugin: PluginOffer, app: &Path) -> bool {
    CATALOG.contains(&plugin)
        && cast_indexing::app_entry_from_bundle(app)
            .is_some_and(|entry| entry.bundle_id.as_deref() == Some(plugin.bundle_id))
}

/// Quits the extension if it runs, then moves its app to the Trash. Its
/// preferences stay for the next install.
#[cfg(target_os = "macos")]
pub fn uninstall(plugin: PluginOffer, app: &Path) -> Result<(), String> {
    if !is_bundle_of(plugin, app) {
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
    if !CATALOG.contains(&plugin) {
        return Err(io::Error::other("unknown plugin"));
    }
    std::fs::create_dir_all(root)?;
    let target = root.join(format!("{}.app", plugin.name));
    if target.try_exists()? {
        return Err(io::ErrorKind::AlreadyExists.into());
    }
    let (_stage, app) = unpack(plugin, root)?;
    // RENAME_EXCL also protects an app created after the check above.
    rename(&app, &target, libc::RENAME_EXCL)
}

/// Replaces the installed `app` with the version Cast ships, quitting it first
/// if it runs. Its preferences stay. On failure the installed app is untouched.
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
pub fn update(plugin: PluginOffer, app: &Path) -> io::Result<()> {
    if !is_bundle_of(plugin, app) {
        return Err(io::Error::other("not the extension"));
    }
    let root = app.parent().ok_or(io::ErrorKind::InvalidInput)?;
    let (_stage, new) = unpack(plugin, root)?;
    if !crate::macos_running_apps::quit_app(plugin.bundle_id) {
        return Err(io::Error::other("the extension did not quit"));
    }
    // Swapped in one step; the old version goes away with the stage.
    rename(&new, app, libc::RENAME_SWAP)
}

/// Unpacks and verifies the shipped app in a private directory inside `root`.
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn unpack(plugin: PluginOffer, root: &Path) -> io::Result<(tempfile::TempDir, std::path::PathBuf)> {
    use std::{fs, process::Command};

    // A private directory on the destination volume lets us publish the
    // verified bundle atomically. Dropping it cleans up even on failure.
    let stage = tempfile::Builder::new().prefix(".cast-install-").tempdir_in(root)?;
    let archive = stage.path().join("extension.zip");
    fs::write(&archive, shipped(plugin).ok_or(io::ErrorKind::NotFound)?.archive)?;
    let unpack = Command::new("/usr/bin/ditto").args(["-x", "-k"]).arg(&archive).arg(stage.path()).status()?;
    let app = stage.path().join(format!("{}.app", plugin.name));
    if !unpack.success()
        || !is_bundle_of(plugin, &app)
    {
        return Err(io::Error::other(format!("invalid {} archive", plugin.name)));
    }
    if !Command::new("/usr/bin/codesign").args(["--verify", "--strict", "--deep"]).arg(&app).status()?.success() {
        return Err(io::Error::other(format!("{} signature verification failed", plugin.name)));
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
pub fn install(_: PluginOffer, _: &Path) -> io::Result<()> {
    Err(io::ErrorKind::Unsupported.into())
}

#[cfg(not(all(target_os = "macos", target_arch = "aarch64")))]
pub fn update(_: PluginOffer, _: &Path) -> io::Result<()> {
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
        assert_eq!(apps[0].version.as_deref(), Some(SHIPPED[0].version));
        assert!(matches!(&engine.search("color wheel", 1, En)[..], [SearchHit::Plugin(cmd)] if cmd.id == "wheel"));
        assert_eq!(install(picker, &dir).unwrap_err().kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
        std::fs::remove_dir_all(dir.join("Color Picker.app")).unwrap();
        engine.refresh_plugin(&dir, picker);
        assert_eq!(search(&engine), [SearchHit::InstallPlugin(picker)]);
        assert!(engine.search("color wheel", 5, En).iter().all(|hit| !matches!(hit, SearchHit::Plugin(_))));
    }

    #[test]
    fn notch_install_exposes_timer_shelf_and_quit() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("Cast Plugins");
        let notch = CATALOG.iter().copied().find(|offer| offer.name == "Cast Notch").unwrap();
        let mut engine = SearchEngine::new(vec![]);
        engine.set_plugin_catalog(CATALOG);
        assert_eq!(engine.search("notch", 1, En), [SearchHit::InstallPlugin(notch)]);
        install(notch, &dir).unwrap();
        engine.refresh_plugin(&dir, notch);
        for (query, id) in [
            ("notch focus timer", "focus"),
            ("notch file shelf", "shelf"),
            ("quit cast notch", "quit"),
        ] {
            assert!(matches!(&engine.search(query, 1, En)[..], [SearchHit::Plugin(cmd)] if cmd.id == id));
        }
    }

    #[test]
    fn api_client_install_exposes_the_four_protocols() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("Cast Plugins");
        let api = CATALOG.iter().copied().find(|offer| offer.name == "API Client").unwrap();
        let mut engine = SearchEngine::new(vec![]);
        engine.set_plugin_catalog(CATALOG);
        assert_eq!(engine.search("api client", 1, En), [SearchHit::InstallPlugin(api)]);
        install(api, &dir).unwrap();
        engine.refresh_plugin(&dir, api);
        assert!(dir.join("API Client.app/Contents/Helpers/CastNetwork").is_file());
        for (query, id) in [
            ("send http request", "http"),
            ("run graphql query", "graphql"),
            ("connect websocket", "websocket"),
            ("invoke grpc method", "grpc"),
            ("open api project", "project"),
            ("import curl request", "curl"),
        ] {
            assert!(matches!(&engine.search(query, 1, En)[..], [SearchHit::Plugin(cmd)] if cmd.id == id));
        }
    }

    #[test]
    fn only_an_older_extension_has_an_update() {
        let shipped = SHIPPED[0].version;
        let app = |version: Option<&str>, bundle_id: &str| AppEntry {
            id: "/A.app".into(),
            name: "A".into(),
            path: "/A.app".into(),
            version: version.map(str::to_owned),
            bundle_id: Some(bundle_id.into()),
        };
        let picker = CATALOG[0].bundle_id;
        assert_eq!(available_update(&app(Some("1.1.0"), picker)), Some(shipped));
        for version in [Some(shipped), Some("1.10.0"), Some("99.0"), Some("beta"), None] {
            assert_eq!(available_update(&app(version, picker)), None, "{version:?}");
        }
        assert_eq!(available_update(&app(Some("1.1.0"), "someone.else")), None);
    }

    // Stops at the refusal and at the swap: a real update quits the user's own running extension.
    #[test]
    fn update_swaps_only_the_extension() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("Color Picker.app");
        std::fs::create_dir(&target).unwrap();
        std::fs::write(target.join("old"), "").unwrap();
        assert!(update(CATALOG[0], &target).is_err());
        assert!(target.join("old").exists());
        let (stage, new) = unpack(CATALOG[0], dir.path()).unwrap();
        rename(&new, &target, libc::RENAME_SWAP).unwrap();
        assert!(is_bundle_of(CATALOG[0], &target) && new.join("old").exists());
        drop(stage);
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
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

    #[test]
    fn every_shipped_extension_unpacks_with_commands() {
        assert_eq!(CATALOG.len(), SHIPPED.len());
        for extension in SHIPPED {
            let dir = tempfile::tempdir().unwrap();
            install(extension.offer, dir.path()).unwrap();
            let apps = cast_indexing::scan_applications(&[dir.path().to_path_buf()]);
            assert_eq!(apps[0].version.as_deref(), Some(extension.version));
            assert_eq!(installed_offer(&SearchHit::App(apps[0].clone())), Some(extension.offer));
            assert!(!cast_indexing::plugin_commands(&apps, dir.path()).is_empty());
            assert!(extension.icon.starts_with(b"\x89PNG"));
        }
    }

    #[test]
    fn progress_is_shown_on_its_own_extension_only() {
        let [first, second, ..] = CATALOG else { panic!("two extensions") };
        let progress = InstallProgress::new(*first, InstallState::Installing);
        assert!(progress.is_busy());
        assert!(progress.of(*first) == InstallState::Installing && progress.of(*second) == InstallState::Ready);
    }
}
