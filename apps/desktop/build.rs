//! Embed the optional plugin in Cast so installation needs no network or Swift toolchain.
use std::{env, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if env::var("TARGET").unwrap() != "aarch64-apple-darwin" {
        return;
    }
    let plugin = "../../plugins/color-picker";
    for input in ["Sources", "Info.plist", "CastCommands.plist", "Icon.swift", "build.sh"] {
        println!("cargo:rerun-if-changed={plugin}/{input}");
    }
    let status = Command::new("/bin/bash")
        .current_dir(plugin)
        .args(["build.sh", "--embed"])
        .arg(env::var_os("OUT_DIR").unwrap())
        .status()
        .expect("run Color Picker build");
    assert!(status.success(), "could not build Color Picker");
    for key in ["CFBundleIdentifier", "CFBundleName", "CFBundleShortVersionString"] {
        let value = Command::new("/usr/libexec/PlistBuddy")
            .current_dir(plugin)
            .args(["-c", &format!("Print {key}"), "Info.plist"])
            .output()
            .expect("read Color Picker metadata");
        assert!(value.status.success(), "missing Color Picker {key}");
        println!("cargo:rustc-env=PICKER_{key}={}", String::from_utf8(value.stdout).unwrap().trim());
    }
}
