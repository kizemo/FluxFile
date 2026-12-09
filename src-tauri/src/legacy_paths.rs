// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! Read-only constants of the **previous** brand (Alpha File Manager).
//!
//! Rules (AGENTS.md C9):
//!   - The values here may only be used to read old locations and to migrate
//!     them. They must never be used for a new write.
//!   - New code must not contain literals such as "com.sigma-file-manager.app".
//!
//! Why a dedicated file: after the identifier rename, the old data folder
//! name, the old uninstall registry keys, the old install folder name and the
//! old binary name appear in this one file only - removing the compatibility
//! code later means deleting this one file.
//!
//! Every value below was **measured on disk** on 2026-12-09, not guessed:
//!   - uninstall key: HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Alpha File Manager
//!   - MANU key: HKCU\Software\kizemo\Alpha File Manager and
//!     HKLM\Software\kizemo\Alpha File Manager (both exist)
//!   - install folder: D:\Program Files\Alpha File Manager (DisplayVersion 4.0.6)
//!   - old main binary: alpha-file-manager.exe

/// Identifier of the previous brand (Tauri identifier before the rename).
pub const LEGACY_IDENTIFIER: &str = "com.sigma-file-manager.app";

/// Product name of the previous brand.
pub const LEGACY_PRODUCT_NAME: &str = "Alpha File Manager";

/// Uninstall registry key of the previous brand (HKLM and HKCU both use it).
pub const LEGACY_UNINSTALL_KEY: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Alpha File Manager";

/// Manufacturer key of the previous brand (HKCU and HKLM both use it).
pub const LEGACY_MANU_KEY: &str = r"Software\kizemo\Alpha File Manager";

/// Install folder name of the previous brand.
pub const LEGACY_INSTALL_DIR_NAME: &str = "Alpha File Manager";

/// Main executable name of the previous brand.
pub const LEGACY_MAIN_BINARY: &str = "alpha-file-manager.exe";

/// Log folder name inside the app data folder.
pub const LEGACY_LOG_DIR_NAME: &str = "logs";

/// mDNS service domain.
///
/// AGENTS.md 0.2 - protected constant, unchanged by the rename: the LAN share
/// and the mobile client both address the desktop by `sfm.local`, so renaming
/// it would cut off already paired phones. Value taken from
/// `lan_share/types.rs` (disk truth), not invented.
pub const LEGACY_MDNS_SERVICE: &str = "sfm.local";
