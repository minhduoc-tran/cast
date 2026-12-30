//! Embed the optional extensions in Cast so installation needs no network or Swift toolchain.
use std::path::Path;
use std::{env, fmt::Write, fs, process::Command};

/// Folders under `plugins/`, in the order Settings lists them.
const EXTENSIONS: [&str; 5] = ["color-picker", "kill-process", "image-editor", "api-client", "notch"];

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let out = env::var("OUT_DIR").unwrap();
    let mut catalog = String::from("pub const SHIPPED: &[ShippedExtension] = &[\n");
    if env::var("TARGET").unwrap() == "aarch64-apple-darwin" {
        println!("cargo:rerun-if-changed=../../plugins/build.sh");
        for extension in EXTENSIONS {
            embed(extension, &out, &mut catalog);
        }
    }
    catalog.push_str("];\n");
    fs::write(Path::new(&out).join("shipped_extensions.rs"), catalog).unwrap();
}

/// Builds `extension` into `out` and adds its entry to the catalog.
fn embed(extension: &str, out: &str, catalog: &mut String) {
    let folder = format!("../../plugins/{extension}");
    for input in ["Sources", "Info.plist", "CastCommands.plist", "Icon.swift"] {
        println!("cargo:rerun-if-changed={folder}/{input}");
    }
    if extension == "api-client" {
        println!("cargo:rerun-if-changed={folder}/Bridge");
    }
    let status = Command::new("/bin/bash")
        .args(["../../plugins/build.sh", extension, "--embed", out])
        .status()
        .unwrap_or_else(|error| panic!("run the {extension} build: {error}"));
    assert!(status.success(), "could not build {extension}");
    let info = |key: &str| {
        let value = Command::new("/usr/libexec/PlistBuddy")
            .args(["-c", &format!("Print {key}"), &format!("{folder}/Info.plist")])
            .output()
            .expect("read extension metadata");
        assert!(value.status.success(), "missing {key} of {extension}");
        String::from_utf8(value.stdout).unwrap().trim().to_owned()
    };
    writeln!(
        catalog,
        "    ShippedExtension {{ offer: PluginOffer {{ name: {:?}, bundle_id: {:?} }}, version: {:?}, \
         archive: include_bytes!({:?}), icon: include_bytes!({:?}) }},",
        info("CFBundleName"),
        info("CFBundleIdentifier"),
        info("CFBundleShortVersionString"),
        format!("{out}/{extension}.zip"),
        format!("{out}/{extension}.png"),
    )
    .unwrap();
}
