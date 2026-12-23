// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

#[cfg(target_os = "windows")]
use std::path::{Path, PathBuf};
#[cfg(target_os = "windows")]
use std::process::Command;

fn main() {
    #[cfg(target_os = "windows")]
    build_default_file_manager_launcher();

    emit_icon_rerun_guards();
    emit_slint_rerun_guards();

    // Tauri 2.12 起：只要应用定义了 app 级 ACL manifest，**所有**自定义命令
    // （含本地来源）都会走 ACL 判定。`permissions/app-commands.toml` 就是本应用的
    // app manifest —— 不注册它，内嵌阿里云盘登录窗（远程源
    // `https://passport.alipan.com`）的 `remote_aliyun_login_observed`
    // 会在 Rust 侧被直接 reject，注入的 hook 永远回传不到凭据。
    tauri_build::try_build(
        tauri_build::Attributes::new().app_manifest(tauri_build::AppManifest::new()),
    )
    .expect("failed to run tauri-build");
}

/// Re-runs this build script when the bundled application icons change.
///
/// Without these guards the build script only re-ran for the launcher sources
/// listed above, so `tauri_build` reused the previously generated Windows
/// resource script (`.rc` / `.res`) and the executable kept the old taskbar
/// icon even after `icons/icon.ico` was regenerated.
fn emit_icon_rerun_guards() {
    for icon in [
        "icons/icon.ico",
        "icons/icon.png",
        "icons/icon.icns",
        "icons/32x32.png",
        "icons/128x128.png",
        "icons/128x128@2x.png",
        "icons/Square30x30Logo.png",
        "icons/Square44x44Logo.png",
        "icons/Square71x71Logo.png",
        "icons/Square89x89Logo.png",
        "icons/Square107x107Logo.png",
        "icons/Square142x142Logo.png",
        "icons/Square150x150Logo.png",
        "icons/Square284x284Logo.png",
        "icons/Square310x310Logo.png",
        "icons/StoreLogo.png",
    ] {
        println!("cargo:rerun-if-changed={icon}");
    }
}

#[cfg(target_os = "windows")]
fn build_default_file_manager_launcher() {
    let manifest_dir =
        PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let target = std::env::var("TARGET").expect("TARGET");
    let profile = std::env::var("PROFILE").expect("PROFILE");
    let out_dir = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR"));
    let launcher_target_dir = launcher_target_directory(&manifest_dir);
    let launcher_source = launcher_source_path(&launcher_target_dir, &target, &profile);
    let launcher_destination = out_dir.join("fluxfile-launcher.exe");

    println!("cargo:rerun-if-changed=default-file-manager-common/src/lib.rs");
    println!("cargo:rerun-if-changed=default-file-manager-common/Cargo.toml");
    println!("cargo:rerun-if-changed=default-file-manager-launcher/src/main.rs");
    println!("cargo:rerun-if-changed=default-file-manager-launcher/Cargo.toml");
    println!("cargo:rerun-if-changed=Cargo.lock");

    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let mut command = Command::new(cargo);
    command
        .current_dir(&manifest_dir)
        .env("CARGO_TARGET_DIR", &launcher_target_dir)
        .args([
            "build",
            "-p",
            "fluxfile-launcher",
            "--target",
            target.as_str(),
        ]);

    match profile.as_str() {
        "debug" => {}
        "release" => {
            command.arg("--release");
        }
        _ => {
            command.args(["--profile", profile.as_str()]);
        }
    }

    let status = command
        .status()
        .expect("failed to build fluxfile-launcher");

    if !status.success() {
        panic!("fluxfile-launcher build failed");
    }

    if !launcher_source.is_file() {
        panic!(
            "Expected launcher binary at {} after build",
            launcher_source.display()
        );
    }

    std::fs::copy(&launcher_source, &launcher_destination).unwrap_or_else(|error| {
        panic!(
            "Failed to copy launcher from {} to {}: {error}",
            launcher_source.display(),
            launcher_destination.display()
        );
    });
}

#[cfg(target_os = "windows")]
fn launcher_target_directory(manifest_dir: &Path) -> PathBuf {
    manifest_dir
        .join("target")
        .join("default-file-manager-launcher")
}

#[cfg(target_os = "windows")]
fn launcher_source_path(launcher_target_dir: &Path, target: &str, profile: &str) -> PathBuf {
    launcher_target_dir
        .join(target)
        .join(profile)
        .join("fluxfile-launcher.exe")
}

/// Re-runs the build script AND recompiles the application crate when a Slint
/// UI file changes.
///
/// WHY THIS EXISTS (measured 2026-12-23, batch 120)
/// -------------------------------------------------
/// The Slint UI lives in `src-tauri/ui/**.slint` and is compiled by the
/// `slint!` proc macro in `src-tauri/src/native_ui.rs`. A proc macro CANNOT
/// emit `cargo:rerun-if-changed` (only a build script can), and cargo had no
/// other reason to look at the `.slint` files: the build script emitted
/// `rerun-if-changed` lines for the icons, the launcher sources, Cargo.lock,
/// `tauri.conf.json`, the capabilities and the permissions - and NOT ONE line
/// for a `.slint` file.
///
/// The consequence was silent: editing `ui/app-shell.slint` did not recompile
/// the crate, the macro kept the previously compiled UI, and a freshly
/// packaged installer shipped the OLD interface. The fix was in the source
/// tree but not in the product (batch 120 shipped a sort trigger that was
/// still 70px wide, because the widening only lived in the `.slint` file).
///
/// The guard has two halves:
///   * `cargo:rerun-if-changed=ui` makes the build script re-run whenever a
///     file below `ui/` changes.
///   * `cargo:rustc-env=FLUXFILE_UI_FINGERPRINT` makes the recompilation
///     visible to cargo: the value is a hash over the CONTENTS of the UI
///     sources, so it changes with them, and a changed `rustc-env` forces the
///     crate to be rebuilt - which re-expands the Slint macro against the
///     current files.
fn emit_slint_rerun_guards() {
    println!("cargo:rerun-if-changed=ui");

    let mut files: Vec<std::path::PathBuf> = Vec::new();
    let mut dirs: Vec<std::path::PathBuf> = vec![std::path::PathBuf::from("ui")];
    while let Some(dir) = dirs.pop() {
        let entries = match std::fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(_) => continue,
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                dirs.push(path);
            } else {
                files.push(path);
            }
        }
    }
    files.sort();

    // FNV-1a, 64 bit: the value only has to CHANGE when the sources change.
    let mut fingerprint: u64 = 0xcbf2_9ce4_8422_2325;
    for file in &files {
        let bytes = std::fs::read(file).unwrap_or_default();
        for byte in file
            .to_string_lossy()
            .as_bytes()
            .iter()
            .chain(bytes.iter())
        {
            fingerprint ^= u64::from(*byte);
            fingerprint = fingerprint.wrapping_mul(0x100_0000_01b3);
        }
    }

    println!("cargo:rustc-env=FLUXFILE_UI_FINGERPRINT={fingerprint:016x}");
}
