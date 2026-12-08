// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! Current brand identity - the single source of truth.
//!
//! `IDENTIFIER` must stay byte-identical to `identifier` in
//! `src-tauri/tauri.conf.json`; a unit test in `orphan_webview.rs` compares
//! the two literally so they cannot drift apart. It also decides the Tauri
//! data / log / cache folder names (`%APPDATA%\<IDENTIFIER>`).
//!
//! The values of the previous brand live in `legacy_paths.rs` and may only be
//! used to read old locations and to migrate them.

/// Tauri identifier - protected constant, kept in sync with tauri.conf.json.
pub const IDENTIFIER: &str = "com.fluxfile.app";

/// Product name - kept in sync with `productName` in tauri.conf.json.
pub const PRODUCT_NAME: &str = "FluxFile";
