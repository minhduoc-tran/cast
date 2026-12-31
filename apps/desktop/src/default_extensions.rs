//! The extensions that come with Cast: they are inside the app (`Resources/Extensions`, made by
//! `scripts/bundle-macos-app.sh`) and are installed from there, offline, the first time a Cast
//! that has them starts. Each is offered once: uninstalled, it stays uninstalled. Updates come
//! from the registry, as for the others.

use std::{collections::BTreeSet, fs, io, path::{Path, PathBuf}};

use crate::{plugin_install, plugin_registry};

pub const QUICK_NOTES: &str = "io.github.minhduoc-tran.cast.quick-notes";

/// Beside `config.toml`: the bundle ids already seen to, one a line.
const RECORD_FILE_NAME: &str = "default-extensions.txt";
const MAX_INDEX: u64 = 8 * 1024 * 1024;
const MAX_ARCHIVE: u64 = 100 * 1024 * 1024;

/// Where this Cast keeps them. A debug build has none, unless given a folder to try.
pub fn bundled() -> Option<PathBuf> {
    if cfg!(debug_assertions) {
        return std::env::var_os("CAST_DEFAULT_EXTENSIONS").map(PathBuf::from);
    }
    let folder = std::env::current_exe().ok()?.parent()?.parent()?.join("Resources/Extensions");
    folder.is_dir().then_some(folder)
}

/// Installs into `root` what is in `source` and was not seen to before. Returns the bundle ids now
/// installed. What fails (a full disk…) is tried again at the next start.
pub fn install_missing(source: &Path, root: &Path, settings_folder: &Path) -> io::Result<Vec<String>> {
    let record = settings_folder.join(RECORD_FILE_NAME);
    let mut seen: BTreeSet<String> = match fs::read_to_string(&record) {
        Ok(text) => text.lines().map(|line| line.trim().to_owned()).filter(|line| !line.is_empty()).collect(),
        Err(error) if error.kind() == io::ErrorKind::NotFound => BTreeSet::new(),
        Err(error) => return Err(error),
    };
    let mut added = Vec::new();
    for offer in plugin_registry::parse(&read(&source.join("registry.json"), MAX_INDEX)?)? {
        if seen.contains(&offer.bundle_id) {
            continue;
        }
        let archive = read(&source.join(format!("{}.zip", offer.sha256)), MAX_ARCHIVE);
        match archive.and_then(|bytes| plugin_install::install_archive(&offer, root, &bytes)) {
            Ok(()) => {}
            // Put there by hand before.
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => {
                eprintln!("cast: install {}: {error}", offer.name);
                continue;
            }
        }
        seen.insert(offer.bundle_id.clone());
        added.push(offer.bundle_id.clone());
        // Installed all the same: the caller has to know.
        if let Err(error) = write_record(settings_folder, &record, &seen) {
            eprintln!("cast: could not write {}: {error}", record.display());
        }
    }
    Ok(added)
}

fn write_record(folder: &Path, record: &Path, seen: &BTreeSet<String>) -> io::Result<()> {
    fs::create_dir_all(folder)?;
    let mut file = tempfile::NamedTempFile::new_in(folder)?;
    for id in seen {
        io::Write::write_fmt(&mut file, format_args!("{id}\n"))?;
    }
    file.persist(record)?;
    Ok(())
}

fn read(path: &Path, limit: u64) -> io::Result<Vec<u8>> {
    if fs::metadata(path)?.len() > limit {
        return Err(io::Error::other(format!("{} is too large", path.display())));
    }
    fs::read(path)
}

#[cfg(all(test, target_os = "macos", target_arch = "aarch64"))]
mod tests {
    use super::*;
    use sha2::{Digest, Sha256};
    use std::{io::Write, process::Command};

    const ID: &str = "io.github.minhduoc-tran.cast.demo";

    /// A registry with one signed extension, as `./cast plugin build` makes it.
    fn source(root: &Path) -> PathBuf {
        let app = root.join("Demo.app");
        fs::create_dir_all(app.join("Contents/MacOS")).unwrap();
        fs::create_dir_all(app.join("Contents/Resources")).unwrap();
        fs::copy("/usr/bin/true", app.join("Contents/MacOS/demo")).unwrap();
        fs::write(app.join("Contents/Info.plist"), format!(
            "<plist><dict><key>CFBundleIdentifier</key><string>{ID}</string><key>CFBundleExecutable</key><string>demo</string>\
             <key>CFBundleShortVersionString</key><string>1.0.0</string></dict></plist>")).unwrap();
        fs::write(app.join("Contents/Resources/CastCommands.plist"),
            "<plist><dict><key>new</key><string>New</string></dict></plist>").unwrap();
        assert!(Command::new("codesign").args(["--force", "--sign", "-"]).arg(&app).status().unwrap().success());
        let mut zip = zip::ZipWriter::new(io::Cursor::new(Vec::new()));
        for file in ["Info.plist", "MacOS/demo", "Resources/CastCommands.plist", "_CodeSignature/CodeResources"] {
            let mode = if file == "MacOS/demo" { 0o755 } else { 0o644 };
            zip.start_file(format!("Demo.app/Contents/{file}"), zip::write::SimpleFileOptions::default().unix_permissions(mode)).unwrap();
            zip.write_all(&fs::read(app.join("Contents").join(file)).unwrap()).unwrap();
        }
        let bytes = zip.finish().unwrap().into_inner();
        let sha256 = format!("{:x}", Sha256::digest(&bytes));
        let folder = root.join("Extensions");
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join(format!("{sha256}.zip")), bytes).unwrap();
        fs::write(folder.join("registry.json"), format!(
            r#"{{"schema":1,"plugins":[{{"name":"Demo","bundle_id":"{ID}","version":"1.0.0","sha256":"{sha256}","size":1,"icon":"","description":"d","description_vi":""}}]}}"#
        )).unwrap();
        folder
    }

    #[test]
    fn installed_once_and_never_again_after_being_removed() {
        let temp = tempfile::tempdir().unwrap();
        let (source, root, settings) = (source(temp.path()), temp.path().join("Cast Plugins"), temp.path().join("config"));
        assert_eq!(install_missing(&source, &root, &settings).unwrap(), [ID]);
        assert!(root.join("Demo.app/Contents/MacOS/demo").is_file());
        fs::remove_dir_all(root.join("Demo.app")).unwrap();
        assert!(install_missing(&source, &root, &settings).unwrap().is_empty());
        assert!(!root.join("Demo.app").exists());
    }

    #[test]
    fn a_failure_is_tried_again_and_an_installed_one_is_left_alone() {
        let temp = tempfile::tempdir().unwrap();
        let (source, root, settings) = (source(temp.path()), temp.path().join("Cast Plugins"), temp.path().join("config"));
        let archive = fs::read_dir(&source).unwrap().flatten().map(|e| e.path()).find(|p| p.extension().is_some_and(|e| e == "zip")).unwrap();
        let bytes = fs::read(&archive).unwrap();
        fs::write(&archive, b"damaged").unwrap();
        assert!(install_missing(&source, &root, &settings).unwrap().is_empty());
        fs::write(&archive, bytes).unwrap();
        fs::create_dir_all(root.join("Demo.app")).unwrap();
        fs::write(root.join("Demo.app/mine"), "").unwrap();
        assert_eq!(install_missing(&source, &root, &settings).unwrap(), [ID]);
        assert!(root.join("Demo.app/mine").is_file());
    }
}
