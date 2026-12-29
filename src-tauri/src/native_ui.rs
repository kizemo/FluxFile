// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
//
// Native GUI rewrite (batch 117): standalone Slint shell launched with
// `--native-ui`. Normal Tauri launches never enter this module.
//
// Flags:
//   --native-ui                     enable the native shell
//   --native-ui-theme=<id>          one of THEME_IDS (default afm-soft-light)
//   --native-ui-renderer=software   software (default) or femtovg (OpenGL)
//   --native-ui-expanded            start with the sidebar expanded
//   --native-ui-active=<page>       navigator | dashboard | remote | settings
//                                 (batch 152: "drives" is a hover panel of the rail,
//                                 batch 153: "personal" too, so neither of them is
//                                 a valid start page)
//   --native-ui-dir=<path>          directory the navigator page opens (default: user home)
//   --native-ui-density=<tier>      small | medium | large | xlarge (default medium)
//   --native-ui-view=<mode>         list | grid (default list)
//
// The `slint!` proc-macro compiles the `.slint` files in-process (it pulls in
// `i-slint-compiler` via `slint-macros`), so no `slint-build` build-dependency
// is needed. Paths are relative to this `.rs` file on Rust >= 1.88.
slint::slint! {
    import { Theme } from "../ui/theme.slint";
    import { AppShell } from "../ui/app-shell.slint";
    import { FileEntry, TreeNode, ToastItem, MenuItem, PopupItem, DriveEntry, PersonalEntry, RemoteConnectionEntry, RemoteFileEntry, KnownHostRow, NetworkDriveRow, NetworkShareRow, RemoteRemoveFailureItem, ExtensionRow, ChangelogEntry, ArchiveRow, FavoriteCategoryRow, FavoriteRow } from "../ui/models.slint";
    export { AppShell, Theme, FileEntry, TreeNode, ToastItem, MenuItem, PopupItem, DriveEntry, PersonalEntry, RemoteConnectionEntry, RemoteFileEntry, KnownHostRow, NetworkDriveRow, NetworkShareRow, RemoteRemoveFailureItem, ExtensionRow, ChangelogEntry, ArchiveRow, FavoriteCategoryRow, FavoriteRow }
}

use std::sync::{Arc, Mutex};

// FORK-MODIFICATION 2026-12-25（批次 157）：原生外壳的文件选择器。
// Slint 没有内置对话框，而原生外壳没有 webview，Tauri 的 dialog 插件也用不上，
// 所以这一块是 Windows shell 的 COM 选择器（`IFileOpenDialog`）。
mod file_picker;

/// One tab of the native shell tab strip (batch 189). The live fields of
/// `NavState` always describe the active tab; the snapshots save the other
/// tabs while they sit in the background.
#[derive(Clone)]
struct TabSnapshot {
    id: i32,
    directory: std::path::PathBuf,
    back: Vec<std::path::PathBuf>,
    forward: Vec<std::path::PathBuf>,
}

/// Batch 191: the archive the read only archive browser page shows, the inner
/// folder it is in and the rows of that folder.
#[derive(Clone)]
struct ArchiveBrowse {
    archive_path: String,
    inner_path: String,
    entries: Vec<ArchiveRow>,
}

/// Batch 196: an extraction of the archive page that waits for its target
/// folder (or for the overwrite confirmation) before it runs.
#[derive(Clone)]
struct PendingExtract {
    /// The archive on the disk.
    archive_path: String,
    /// The inner paths of the selection; an empty list means "the whole
    /// archive".
    inner_paths: Vec<String>,
    /// The folder the files are written into.
    destination: std::path::PathBuf,
    /// Batch 201: the password of the encrypted archive, when one was
    /// already entered. It stays in memory only.
    password: Option<String>,
}

/// Batch 201: what the password dialog retries when the user confirms it.
#[derive(Clone)]
enum PendingPassword {
    /// Open an archive folder whose listing needs a password (the encrypted
    /// header of 7z / rar).
    OpenArchive {
        archive_path: String,
        inner_path: String,
    },
    /// Preview a file inside an encrypted archive.
    Preview(ArchiveRow),
    /// Plan or run the extraction that is waiting in `pending_extract`.
    Extract,
}

/// Batch 204: the entry of the archive page that waits for its delete
/// confirmation.
#[derive(Clone)]
struct ArchivePendingDelete {
    archive_path: String,
    inner_path: String,
    name: String,
}

/// Navigation state shared by the Slint callbacks: the directory the navigator
/// page shows, the back / forward history and the current selection.
struct NavState {
    directory: std::path::PathBuf,
    back: Vec<std::path::PathBuf>,
    forward: Vec<std::path::PathBuf>,
    selected_index: i32,
    selected_count: i32,
    show_hidden: bool,
    /// Which item kinds the display options show (batch 119): folders, images,
    /// videos and the other files.
    visible_kinds: [bool; 4],
    /// Toasts of the native shell (batch 118).
    toasts: Vec<ToastRow>,
    next_toast_id: i32,
    /// The folders of the tree that are open (batch 120). The children of a
    /// folder are read when it is opened, not up front.
    expanded: std::collections::HashSet<String>,
    /// The sort order of the file list (batch 120).
    sort_mode: SortMode,
    /// The density of the file list (batch 121): the tier the user picked in
    /// the density select of the status bar.
    density: String,
    /// The view mode the settings page select shows (batch 122): it mirrors
    /// the view-mode switch of the navigator toolbar.
    view_mode: String,
    /// The color theme the settings page select shows (batch 122).
    theme: String,
    /// Which keyboard shortcuts of the shell are active (batch 123). The order
    /// follows SHORTCUT_IDS.
    shortcuts: [bool; 6],
    /// Whether a newly connected drive brings the window to the front
    /// (batch 127). Mirrors `focusWindowOnDriveConnected` of the Vue build.
    focus_on_drive_connected: bool,
    /// The stored startup directory of the native shell (batch 129):
    /// nativeShell.defaultDirectory, empty means the user home folder.
    default_directory: String,
    /// Whether the global search scans several drives at once (batch 130).
    /// Mirrors the shared globalSearch.parallelScan key of the Vue build.
    parallel_scan: bool,
    /// Whether the global search rebuilds its index while the app is idle
    /// (batch 130). Mirrors globalSearch.autoReindexWhenIdle.
    auto_reindex_when_idle: bool,
    /// Maximum folder depth of the global search index (batch 131).
    /// Mirrors globalSearch.scanDepth.
    scan_depth: i32,
    /// Maximum result count of a global search query (batch 131).
    /// Mirrors globalSearch.resultLimit.
    result_limit: i32,
    /// Interval between automatic index rebuilds in minutes (batch 132).
    /// Mirrors globalSearch.autoScanPeriodMinutes.
    auto_scan_period_minutes: i32,
    /// Batch 186: the pending action of the shared name dialog (rename or
    /// new folder on the local disk).
    local_name_operation: Option<LocalNameOperation>,
    /// Batch 186: the paths the delete confirmation is waiting for.
    pending_delete: Vec<String>,
    /// Batch 186: the local copy / cut clipboard of the shell.
    file_clipboard: Option<FileClipboard>,
    /// Batch 189: the open tabs of the navigator page; the active tab lives in
    /// the live fields above and is synced into its snapshot on navigation.
    tabs: Vec<TabSnapshot>,
    active_tab: usize,
    next_tab_id: i32,
    /// Batch 191: the open archive of the read only archive browser page.
    archive: Option<ArchiveBrowse>,
    /// Batch 196: the inner path of the row the user selected in the archive
    /// listing (`None` when nothing is selected).
    archive_selected: Option<String>,
    /// Batch 196: the extraction that waits for its target folder.
    pending_extract: Option<PendingExtract>,
    /// Batch 198: the decoded body of the archive preview. The pages are cut
    /// out of it, so turning a page does not read the archive again.
    archive_preview: Option<crate::archive::preview::PreviewContent>,
    /// Batch 201: the password of the open archive (memory only).
    archive_password: Option<String>,
    /// Batch 201: what the password dialog retries when it is confirmed.
    pending_password: Option<PendingPassword>,
    /// Batch 204: the archive entry that waits for its delete confirmation.
    archive_pending_delete: Option<ArchivePendingDelete>,
    /// What the shared path dialog is used for right now (batch 129).
    dialog_purpose: DialogPurpose,
}

/// What the shared path dialog is used for (batch 129). The same modal
/// serves the open-path action of the menu and the default directory row of
/// the tabs card.
#[derive(Clone, Copy, PartialEq, Eq)]
enum DialogPurpose {
    OpenPath,
    DefaultDirectory,
    /// Batch 196: the shared path dialog picks the folder an archive is
    /// extracted into.
    ExtractTarget,
}

/// Batch 186: what the shared name dialog is about to do on the local disk.
#[derive(Clone)]
enum LocalNameOperation {
    Rename { source: String },
    NewFolder { parent: String },
    /// Batch 204: rename an entry inside the archive itself.
    ArchiveRename {
        archive_path: String,
        inner_path: String,
    },
    /// Batch 205: create a new folder inside the archive itself.
    ArchiveMkdir {
        archive_path: String,
        parent_inner: String,
    },
}

/// Batch 186: the local clipboard of the native shell. `cut` decides whether
/// a paste copies or moves the paths.
#[derive(Clone)]
struct FileClipboard {
    paths: Vec<String>,
    cut: bool,
}

/// The keyboard shortcuts of the native shell (batch 123). The settings page
/// shows one switch per entry, in this order.
const SHORTCUT_IDS: [&str; 6] = [
    "back",
    "forward",
    "up",
    "refresh",
    "select_all",
    "clear_selection",
];

/// The sort orders of the file list (batch 120). The folders always come
/// first, the order applies inside the group.
#[derive(Clone, Copy, PartialEq, Eq)]
enum SortMode {
    Name,
    Size,
    Date,
}

impl SortMode {
    /// The identifier the Slint side dispatches on.
    fn id(self) -> &'static str {
        match self {
            SortMode::Name => "name",
            SortMode::Size => "size",
            SortMode::Date => "date",
        }
    }

    /// The label of the dropdown trigger.
    fn label(self) -> &'static str {
        match self {
            SortMode::Name => "排序：名称",
            SortMode::Size => "排序：大小",
            SortMode::Date => "排序：修改时间",
        }
    }

    fn from_id(id: &str) -> Option<SortMode> {
        match id {
            "name" => Some(SortMode::Name),
            "size" => Some(SortMode::Size),
            "date" => Some(SortMode::Date),
            _ => None,
        }
    }
}

pub const THEME_IDS: &[&str] = &[
    "base-light",
    "base-dark",
    "afm-warm-light",
    "afm-warm-dark",
    "afm-vivid-light",
    "afm-cool-light",
    "afm-soft-light",
];
pub const DEFAULT_THEME_ID: &str = "afm-soft-light";
pub const DENSITY_TIERS: &[&str] = &["small", "medium", "large", "xlarge"];
const ACTIVE_PAGES: &[&str] = &[
    "navigator",
    "dashboard",
    "remote",
    "search",
    "settings",
];
const MAX_ENTRIES: usize = 1000;
const MAX_TREE_NODES: usize = 120;
/// The Vue build stacks toasts without a hard limit; the native shell keeps at
/// most five on screen so the stack never covers the whole window.
const MAX_TOASTS: usize = 5;

#[derive(Clone)]
struct EntryRow {
    name: String,
    path: String,
    is_dir: bool,
    size: String,
    modified: String,
    /// The byte size of the entry: the sort key of the "大小" order.
    size_bytes: u64,
    /// The modification time in seconds since the epoch: the sort key of the
    /// "修改时间" order.
    modified_epoch: u64,
    ext: String,
    variant: &'static str,
    source_index: i32,
}

/// File extensions grouped into grid sections. Mirrors
/// `FILE_EXTENSIONS.IMAGE` / `FILE_EXTENSIONS.VIDEO` in src/constants/index.ts.
const IMAGE_EXTENSIONS: &[&str] = &[
    "jpg", "jpeg", "png", "gif", "bmp", "webp", "svg", "ico", "tiff", "tif", "psd",
];
const VIDEO_EXTENSIONS: &[&str] = &[
    "mp4", "mkv", "avi", "mov", "wmv", "flv", "webm", "m4v", "mpeg", "mpg",
];

/// Returns the grid card label (upper-case extension, or "视频" / "文件") and the
/// section variant ("dir" | "image" | "video" | "other").
fn classify_entry(name: &str, is_dir: bool) -> (String, &'static str) {
    if is_dir {
        return (String::new(), "dir");
    }
    let extension = std::path::Path::new(name)
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if VIDEO_EXTENSIONS.contains(&extension.as_str()) {
        return ("视频".to_string(), "video");
    }
    let label = if extension.is_empty() {
        "文件".to_string()
    }
    else {
        extension.to_ascii_uppercase()
    };
    if IMAGE_EXTENSIONS.contains(&extension.as_str()) {
        (label, "image")
    }
    else {
        (label, "other")
    }
}

struct TreeRow {
    label: String,
    path: String,
    depth: i32,
    expanded: bool,
    is_dir: bool,
    /// True when the folder holds at least one sub folder (batch 120): the
    /// chevron is only drawn for those.
    has_children: bool,
}

/// A toast of the native shell (batch 118). `kind` picks the accent colour:
/// "info" | "success" | "warning" | "error".
struct ToastRow {
    id: i32,
    title: String,
    description: String,
    kind: &'static str,
}

pub fn try_run_from_args() -> bool {
    let mut enabled = false;
    // Batch 125: `None` = the flag was not passed, so the stored user setting
    // (or the default) applies. An explicit flag wins over the stored value.
    let mut theme_id: Option<String> = None;
    let mut renderer = "software".to_string();
    let mut expanded = false;
    let mut active_page = "navigator".to_string();
    let mut density: Option<String> = None;
    let mut view_mode: Option<String> = None;
    let mut directory: Option<String> = None;

    for arg in std::env::args().skip(1) {
        if arg == "--native-ui" {
            enabled = true;
        }
        else if let Some(value) = arg.strip_prefix("--native-ui-theme=") {
            if THEME_IDS.contains(&value) {
                theme_id = Some(value.to_string());
            }
            else {
                eprintln!("[native-ui] unknown theme '{value}', falling back to {DEFAULT_THEME_ID}");
            }
        }
        else if let Some(value) = arg.strip_prefix("--native-ui-renderer=") {
            if value == "femtovg" || value == "opengl" || value == "gpu" {
                renderer = "femtovg".to_string();
            }
            else {
                renderer = "software".to_string();
            }
        }
        else if arg == "--native-ui-expanded" {
            expanded = true;
        }
        else if let Some(value) = arg.strip_prefix("--native-ui-active=") {
            if ACTIVE_PAGES.contains(&value) {
                active_page = value.to_string();
            }
            else {
                eprintln!("[native-ui] unknown active page '{value}', falling back to navigator");
            }
        }
        else if let Some(value) = arg.strip_prefix("--native-ui-density=") {
            if DENSITY_TIERS.contains(&value) {
                density = Some(value.to_string());
            }
            else {
                eprintln!("[native-ui] unknown density tier '{value}', falling back to medium");
            }
        }
        else if let Some(value) = arg.strip_prefix("--native-ui-view=") {
            if value == "grid" || value == "list" {
                view_mode = Some(value.to_string());
            }
            else {
                eprintln!("[native-ui] unknown view mode '{value}', falling back to list");
            }
        }
        else if let Some(value) = arg.strip_prefix("--native-ui-dir=") {
            directory = Some(value.to_string());
        }
    }

    if !enabled {
        return false;
    }

    // Batch 129: an explicit flag wins; otherwise the stored default directory
    // (when it still exists) beats the user home folder.
    let stored_default = if directory.is_none() {
        load_persisted_settings().default_directory
    }
    else {
        String::new()
    };
    let directory = resolve_directory(directory.as_deref(), &stored_default);
    run_native_ui(
        theme_id.as_deref(),
        &renderer,
        expanded,
        &active_page,
        &directory,
        density.as_deref(),
        view_mode.as_deref(),
    );
    true
}

/// Resolves the directory the navigator opens (batch 129): an explicit flag
/// wins, then the stored default directory (only while it still is a folder),
/// then the user home folder, then the current working directory.
fn resolve_directory(requested: Option<&str>, stored_default: &str) -> std::path::PathBuf {
    use std::path::PathBuf;

    let stored = normalize_default_directory(stored_default);
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Some(value) = requested {
        candidates.push(PathBuf::from(value));
    }
    else {
        if !stored.is_empty() {
            candidates.push(PathBuf::from(stored));
        }
        if let Ok(home) = std::env::var("USERPROFILE") {
            candidates.push(PathBuf::from(home));
        }
        if let Ok(home) = std::env::var("HOME") {
            candidates.push(PathBuf::from(home));
        }
    }

    for candidate in candidates {
        if candidate.is_dir() {
            return candidate;
        }
    }

    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

/// Trims the typed path and strips one pair of wrapping quotes: Explorer's
/// "Copy as path" wraps the path in double quotes (batch 129).
fn normalize_default_directory(input: &str) -> String {
    let trimmed = input.trim();
    let unquoted = trimmed
        .strip_prefix('"')
        .and_then(|rest| rest.strip_suffix('"'))
        .unwrap_or(trimmed);
    unquoted.trim().to_string()
}

/// The text shown on the default directory row of the tabs card (batch 129).
fn default_directory_label(stored: &str) -> String {
    let stored = normalize_default_directory(stored);
    if stored.is_empty() {
        return "使用默认（用户主目录）".to_string();
    }
    if std::path::Path::new(&stored).is_dir() {
        stored
    }
    else {
        format!("{stored}（目录不存在，启动时使用用户主目录）")
    }
}

/// Reads the directory listing: folders first, then files. Hidden entries (a
/// leading dot) are skipped unless `show_hidden` is set and the kinds the
/// display options switched off are skipped as well. The folders always come
/// first; the sort order applies inside the group (batch 120).
fn collect_entries(
    directory: &std::path::Path,
    show_hidden: bool,
    kinds: [bool; 4],
    sort_mode: SortMode,
) -> (Vec<EntryRow>, usize, u64) {
    let mut folders: Vec<EntryRow> = Vec::new();
    let mut files: Vec<EntryRow> = Vec::new();
    let mut count = 0usize;
    let mut bytes = 0u64;

    let listing = match std::fs::read_dir(directory) {
        Ok(listing) => listing,
        Err(_) => return (Vec::new(), 0, 0),
    };

    for item in listing.flatten() {
        let name = item.file_name().to_string_lossy().to_string();
        if !show_hidden && name.starts_with('.') {
            continue;
        }
        let metadata = match item.metadata() {
            Ok(metadata) => metadata,
            Err(_) => continue,
        };
        let is_dir = metadata.is_dir();
        let (ext, variant) = classify_entry(&name, is_dir);
        // The display options decide which kinds are shown (batch 119).
        let kind_visible = match variant {
            "dir" => kinds[0],
            "image" => kinds[1],
            "video" => kinds[2],
            _ => kinds[3],
        };
        if !kind_visible {
            continue;
        }
        count += 1;
        let size = if is_dir { 0 } else { metadata.len() };
        if !is_dir {
            bytes += size;
        }
        let modified = metadata
            .modified()
            .ok()
            .map(format_local_time)
            .unwrap_or_default();
        // The sort keys of the "大小" and "修改时间" orders.
        let modified_epoch = metadata
            .modified()
            .ok()
            .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|duration| duration.as_secs())
            .unwrap_or(0);
        let row = EntryRow {
            name,
            path: item.path().to_string_lossy().to_string(),
            is_dir,
            size: if is_dir {
                String::new()
            }
            else {
                format_size(size)
            },
            modified,
            size_bytes: size,
            modified_epoch,
            ext,
            variant,
            source_index: 0,
        };
        if is_dir {
            folders.push(row);
        }
        else {
            files.push(row);
        }
    }

    match sort_mode {
        SortMode::Name => {
            folders.sort_by(|left, right| {
                left.name.to_lowercase().cmp(&right.name.to_lowercase())
            });
            files.sort_by(|left, right| {
                left.name.to_lowercase().cmp(&right.name.to_lowercase())
            });
        }
        SortMode::Size => {
            folders.sort_by(|left, right| {
                left.name.to_lowercase().cmp(&right.name.to_lowercase())
            });
            files.sort_by(|left, right| right.size_bytes.cmp(&left.size_bytes));
        }
        SortMode::Date => {
            folders.sort_by(|left, right| {
                left.name.to_lowercase().cmp(&right.name.to_lowercase())
            });
            files.sort_by(|left, right| right.modified_epoch.cmp(&left.modified_epoch));
        }
    }
    folders.append(&mut files);
    folders.truncate(MAX_ENTRIES);

    (folders, count, bytes)
}

/// Builds the tree rows (batch 120). The tree starts at the root of the
/// current directory and walks down the ancestor chain. A folder shows its
/// children only when it is open, so the listing of a folder is read on
/// demand instead of walking the whole disk.
fn collect_tree(
    directory: &std::path::Path,
    expanded: &std::collections::HashSet<String>,
    show_hidden: bool,
) -> Vec<TreeRow> {
    let mut rows: Vec<TreeRow> = Vec::new();
    let root = tree_root(directory);
    push_tree_row(&mut rows, &root, 0, expanded, show_hidden, 0);
    rows.truncate(MAX_TREE_NODES);
    rows
}

/// The topmost ancestor of a directory: the drive root on Windows, the file
/// system root elsewhere.
fn tree_root(directory: &std::path::Path) -> std::path::PathBuf {
    let mut cursor = directory.to_path_buf();
    for _ in 0..16 {
        match cursor.parent() {
            Some(parent) if !parent.as_os_str().is_empty() => cursor = parent.to_path_buf(),
            _ => break,
        }
    }
    cursor
}

/// The ancestor chain of a directory, from the root down to the directory
/// itself. The chain is opened when the navigator moves into a folder.
fn tree_chain(directory: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut chain: Vec<std::path::PathBuf> = Vec::new();
    let mut cursor = directory.to_path_buf();
    for _ in 0..16 {
        chain.push(cursor.clone());
        match cursor.parent() {
            Some(parent) if !parent.as_os_str().is_empty() => cursor = parent.to_path_buf(),
            _ => break,
        }
    }
    chain.reverse();
    chain
}

/// The sub folders of a directory, sorted by name.
fn child_folders(directory: &std::path::Path, show_hidden: bool) -> Vec<String> {
    let mut children: Vec<String> = Vec::new();
    if let Ok(listing) = std::fs::read_dir(directory) {
        for item in listing.flatten() {
            let name = item.file_name().to_string_lossy().to_string();
            // Hidden entries stay hidden in the tree, same as in the list view.
            if !show_hidden && name.starts_with('.') {
                continue;
            }
            if let Ok(metadata) = item.metadata() {
                if metadata.is_dir() {
                    children.push(name);
                }
            }
        }
    }
    children.sort_by_key(|name| name.to_lowercase());
    children
}

/// Appends a node and, when it is open, its children.
fn push_tree_row(
    rows: &mut Vec<TreeRow>,
    path: &std::path::Path,
    depth: i32,
    expanded: &std::collections::HashSet<String>,
    show_hidden: bool,
    level: u32,
) {
    if rows.len() >= MAX_TREE_NODES || level > 12 {
        return;
    }
    let path_text = path.to_string_lossy().to_string();
    let label = match path.file_name() {
        Some(name) => name.to_string_lossy().to_string(),
        None => path.display().to_string(),
    };
    let is_open = expanded.contains(&path_text);
    let children = child_folders(path, show_hidden);
    rows.push(TreeRow {
        label,
        path: path_text.clone(),
        depth,
        expanded: is_open,
        is_dir: true,
        has_children: !children.is_empty(),
    });
    if !is_open {
        return;
    }
    for name in children {
        let child = path.join(&name);
        push_tree_row(rows, &child, depth + 1, expanded, show_hidden, level + 1);
    }
}

fn format_size(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut value = bytes as f64;
    let mut unit = 0usize;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{} {}", bytes, UNITS[0])
    }
    else {
        format!("{:.1} {}", value, UNITS[unit])
    }
}

#[cfg(target_os = "windows")]
fn format_local_time(time: std::time::SystemTime) -> String {
    use windows_sys::Win32::Foundation::{FILETIME, SYSTEMTIME};
    use windows_sys::Win32::System::Time::{FileTimeToSystemTime, SystemTimeToTzSpecificLocalTime};

    let duration = match time.duration_since(std::time::UNIX_EPOCH) {
        Ok(duration) => duration,
        Err(error) => error.duration(),
    };
    // FILETIME counts 100-nanosecond ticks since 1601-01-01, while `SystemTime`
    // counts seconds since the Unix epoch: the two epochs differ by
    // 11644473600 seconds, so the FILETIME value needs that offset added.
    const FILETIME_UNIX_EPOCH_OFFSET: u64 = 116_444_736_000_000_000;
    let ticks = duration
        .as_secs()
        .saturating_mul(10_000_000)
        .saturating_add(u64::from(duration.subsec_nanos()) / 100)
        .saturating_add(FILETIME_UNIX_EPOCH_OFFSET);
    let file_time = FILETIME {
        dwLowDateTime: ticks as u32,
        dwHighDateTime: (ticks >> 32) as u32,
    };
    let mut system_time = SYSTEMTIME {
        wYear: 0,
        wMonth: 0,
        wDayOfWeek: 0,
        wDay: 0,
        wHour: 0,
        wMinute: 0,
        wSecond: 0,
        wMilliseconds: 0,
    };
    let mut local_time = system_time;
    unsafe {
        FileTimeToSystemTime(&file_time, &mut system_time);
        // Passing a null TIME_ZONE_INFORMATION makes Windows use the timezone in effect.
        SystemTimeToTzSpecificLocalTime(std::ptr::null(), &system_time, &mut local_time);
    }
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}",
        local_time.wYear,
        local_time.wMonth,
        local_time.wDay,
        local_time.wHour,
        local_time.wMinute
    )
}

#[cfg(not(target_os = "windows"))]
fn format_local_time(time: std::time::SystemTime) -> String {
    let duration = match time.duration_since(std::time::UNIX_EPOCH) {
        Ok(duration) => duration,
        Err(error) => error.duration(),
    };
    let total_seconds = duration.as_secs() as i64;
    let days = total_seconds.div_euclid(86_400);
    let seconds_of_day = total_seconds.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}",
        year,
        month,
        day,
        seconds_of_day / 3600,
        (seconds_of_day % 3600) / 60
    )
}

/// Days since 1970-01-01 to a civil date (Howard Hinnant's algorithm).
#[cfg(not(target_os = "windows"))]
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let shifted = days + 719_468;
    let era = if shifted >= 0 { shifted } else { shifted - 146_096 } / 146_097;
    let day_of_era = (shifted - era * 146_097) as u64;
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let year = year_of_era as i64 + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_prime = (5 * day_of_year + 2) / 153;
    let day = (day_of_year - (153 * month_prime + 2) / 5 + 1) as u32;
    let month = if month_prime < 10 {
        month_prime + 3
    }
    else {
        month_prime - 9
    } as u32;
    let year = if month <= 2 { year + 1 } else { year };
    (year, month, day)
}

fn to_file_entry(entry: EntryRow) -> FileEntry {
    FileEntry {
        name: entry.name.into(),
        path: entry.path.into(),
        is_dir: entry.is_dir,
        size: entry.size.into(),
        modified: entry.modified.into(),
        ext: entry.ext.into(),
        variant: entry.variant.into(),
        source_index: entry.source_index,
    }
}

fn push_model(entries: Vec<EntryRow>) -> slint::ModelRc<FileEntry> {
    let rows: Vec<FileEntry> = entries.into_iter().map(to_file_entry).collect();
    slint::ModelRc::new(slint::VecModel::<FileEntry>::from(rows))
}

// ---------------------------------------------------------------------------
// Display options (batch 119): the item kinds the user can switch on and off.
// ---------------------------------------------------------------------------

/// The rows of the display options popup.  The identifier is what the Rust
/// side dispatches on, the label is shown in the popup.
const DISPLAY_OPTIONS: [(&str, &str); 5] = [
    ("dir", "显示文件夹"),
    ("image", "显示图片"),
    ("video", "显示视频"),
    ("other", "显示其他文件"),
    ("hidden", "显示隐藏文件"),
];

/// Builds the rows of the display options popup.  The check marks are a
/// snapshot of the current state, so the list is rebuilt after every change.
fn display_items(state: &NavState) -> Vec<PopupItem> {
    DISPLAY_OPTIONS
        .iter()
        .map(|(id, label)| PopupItem {
            id: (*id).to_string().into(),
            label: (*label).to_string().into(),
            checked: match *id {
                "dir" => state.visible_kinds[0],
                "image" => state.visible_kinds[1],
                "video" => state.visible_kinds[2],
                "other" => state.visible_kinds[3],
                "hidden" => state.show_hidden,
                _ => false,
            },
            toggleable: true,
        })
        .collect()
}

/// The rows of the sort dropdown (batch 120). The check mark marks the order
/// that is in use.
fn sort_items(state: &NavState) -> Vec<PopupItem> {
    ["name", "size", "date"]
        .iter()
        .map(|id| PopupItem {
            id: (*id).to_string().into(),
            label: match *id {
                "name" => "名称".into(),
                "size" => "大小".into(),
                _ => "修改时间".into(),
            },
            checked: state.sort_mode.id() == *id,
            toggleable: true,
        })
        .collect()
}

// ---------------------------------------------------------------------------
// Density select and path combobox (batch 121).
// ---------------------------------------------------------------------------

/// The density tiers of the file list. The identifiers are the ones the
/// command line flag `--native-ui-density` uses.
const DENSITY_OPTIONS: [(&str, &str); 4] = [
    ("small", "紧凑"),
    ("medium", "标准"),
    ("large", "宽松"),
    ("xlarge", "超宽松"),
];

/// The label of the density trigger.
fn density_label(tier: &str) -> &'static str {
    match tier {
        "small" => "密度：紧凑",
        "large" => "密度：宽松",
        "xlarge" => "密度：超宽松",
        _ => "密度：标准",
    }
}

/// The rows of the density select. The check mark marks the tier in use.
fn density_items(state: &NavState) -> Vec<PopupItem> {
    DENSITY_OPTIONS
        .iter()
        .map(|(id, label)| PopupItem {
            id: (*id).to_string().into(),
            label: (*label).to_string().into(),
            checked: state.density == *id,
            toggleable: true,
        })
        .collect()
}

// ---------------------------------------------------------------------------
// Settings page selects and switch (batch 122).
// ---------------------------------------------------------------------------

/// The color themes of the settings page. The identifiers are the ones of
/// `THEME_IDS`; the labels are the theme names of the Vue build (ch.json
/// afmThemes). The two base themes have no Chinese name in the Vue build, so
/// they are named here after their look.
const THEME_OPTIONS: [(&str, &str); 7] = [
    ("base-light", "经典 · 浅色"),
    ("base-dark", "经典 · 深色"),
    ("afm-warm-light", "暖纸 · 浅色"),
    ("afm-warm-dark", "暖纸 · 深色"),
    ("afm-vivid-light", "跃动活力"),
    ("afm-cool-light", "冷杉"),
    ("afm-soft-light", "柔光通透"),
];

/// The label of the theme select trigger.
fn theme_label(theme_id: &str) -> &'static str {
    THEME_OPTIONS
        .iter()
        .find(|(id, _)| *id == theme_id)
        .map(|(_, label)| *label)
        .unwrap_or("柔光通透")
}

/// The rows of the theme select. The check mark marks the theme in use.
fn theme_items(state: &NavState) -> Vec<PopupItem> {
    THEME_OPTIONS
        .iter()
        .map(|(id, label)| PopupItem {
            id: (*id).to_string().into(),
            label: (*label).to_string().into(),
            checked: state.theme == *id,
            toggleable: true,
        })
        .collect()
}

/// The default view modes of the settings page. The identifiers are the ones
/// the view-mode switch of the navigator toolbar sends.
const VIEW_OPTIONS: [(&str, &str); 2] = [("list", "列表"), ("grid", "网格")];

/// The label of the default view select trigger.
fn view_label(mode: &str) -> &'static str {
    match mode {
        "grid" => "网格",
        _ => "列表",
    }
}

/// The rows of the default view select. The check mark marks the mode in use.
fn view_items(state: &NavState) -> Vec<PopupItem> {
    VIEW_OPTIONS
        .iter()
        .map(|(id, label)| PopupItem {
            id: (*id).to_string().into(),
            label: (*label).to_string().into(),
            checked: state.view_mode == *id,
            toggleable: true,
        })
        .collect()
}

/// Reads the drive roots that currently exist. Called again by the drive
/// detection loop of batch 127 to notice drives that were connected later.
fn read_drive_roots() -> Vec<String> {
    (b'A'..=b'Z')
        .filter_map(|letter| {
            let root = format!("{}:\\", letter as char);
            if std::path::Path::new(&root).exists() {
                Some(root)
            }
            else {
                None
            }
        })
        .collect()
}

/// The drive roots of the system. The list is read once: the navigator
/// suggestion list is a snapshot, while batch 127 polls `read_drive_roots`
/// separately to keep the snapshot stable.
fn drive_roots() -> &'static Vec<String> {
    static ROOTS: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    ROOTS.get_or_init(read_drive_roots)
}

/// Adds one suggestion to the list of the path combobox. The suggestion is
/// skipped when it does not match the filter or when it is already listed.
fn push_suggestion(
    items: &mut Vec<PopupItem>,
    seen: &mut std::collections::HashSet<String>,
    path: String,
    label: String,
    filter: &str,
) {
    if !filter.is_empty()
        && !path.to_lowercase().contains(filter)
        && !label.to_lowercase().contains(filter)
    {
        return;
    }
    if !seen.insert(path.to_lowercase()) {
        return;
    }
    items.push(PopupItem {
        id: path.into(),
        label: label.into(),
        checked: false,
        toggleable: false,
    });
}

/// The filter of the path combobox: the last segment of the text the user
/// typed, in lower case.
///
/// Only the last segment of that text matters ("C:\Us" filters on "Us"),
/// and the text of the current directory filters nothing: the field starts
/// with that text, and every suggestion would be dropped otherwise.
fn suggestion_filter(text: &str, current: &str) -> String {
    let trimmed = text.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case(current) {
        return String::new();
    }
    trimmed
        .rsplit(|character| character == '\\' || character == '/')
        .next()
        .unwrap_or("")
        .trim()
        .to_lowercase()
}

/// The sub folders of `directory` whose path or name matches `filter`, as
/// (path, name) pairs.
///
/// **Only folders are listed, never files** (batch 141): the address bar
/// suggests the sub folders of the current directory, so a file with a
/// matching name must never show up. Batch 140 lost a whole acceptance round
/// because its fixture held files instead of folders.
///
/// The filter is applied before the list is cut: a folder that matches must
/// not be dropped because of its position in the alphabet.
fn matching_sub_folders(
    directory: &std::path::Path,
    filter: &str,
) -> Vec<(String, String)> {
    const MAX_FOLDERS: usize = 8;

    let mut folders: Vec<std::path::PathBuf> = Vec::new();
    if let Ok(reader) = std::fs::read_dir(directory) {
        for entry in reader.flatten() {
            let path = entry.path();
            if path.is_dir() {
                folders.push(path);
            }
        }
    }
    folders.sort();
    let mut matched: Vec<(String, String)> = Vec::new();
    for path in folders {
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_default();
        if !filter.is_empty()
            && !path.display().to_string().to_lowercase().contains(filter)
            && !name.to_lowercase().contains(filter)
        {
            continue;
        }
        matched.push((path.display().to_string(), name));
        if matched.len() >= MAX_FOLDERS {
            break;
        }
    }
    matched
}

/// The suggestions of the path combobox: the sub folders of the current
/// directory, the drive roots of the system and the history of the
/// navigator.
fn path_suggestions(state: &NavState, text: &str) -> Vec<PopupItem> {
    const MAX_SUGGESTIONS: usize = 12;

    let current = state.directory.display().to_string();
    let filter = suggestion_filter(text, &current);

    let mut items: Vec<PopupItem> = Vec::new();
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();

    // the sub folders of the current directory
    for (path, name) in matching_sub_folders(&state.directory, &filter) {
        push_suggestion(&mut items, &mut seen, path, name, &filter);
    }

    // the drive roots of the system
    for root in drive_roots() {
        push_suggestion(&mut items, &mut seen, root.clone(), root.clone(), &filter);
    }

    // the history of the navigator
    for path in state.back.iter().chain(state.forward.iter()) {
        let text = path.display().to_string();
        push_suggestion(&mut items, &mut seen, text.clone(), text, &filter);
    }

    items.truncate(MAX_SUGGESTIONS);
    items
}

// ---------------------------------------------------------------------------
// Overlays (batch 118): toast stack, context menu and modal dialog.
// ---------------------------------------------------------------------------

fn to_toast_item(row: &ToastRow) -> ToastItem {
    ToastItem {
        id: row.id,
        title: row.title.clone().into(),
        description: row.description.clone().into(),
        kind: row.kind.into(),
    }
}

/// Appends a toast to the stack and pushes the new model into the shell.
/// 允许原生壳用系统默认浏览器打开的外部链接（批次 193）。
///
/// 白名单只有两处：自己的 GitHub 仓库 ＋ 自建站。
///
/// **站点必须按前缀放行**：版本清单里的 `release_url` 是
/// `https://www.aiec.fun/fluxfile/`（带路径），只放行站点根地址会让
/// 「查看发布页」点了没反应。
///
/// 两种写法都要带上结尾的斜杠判断，否则
/// `https://www.aiec.fun.evil.example` 会被当成站内地址放行。
fn is_allowed_external_url(url: &str) -> bool {
    const GITHUB_REPO: &str = "https://github.com/kizemo/FluxFile";
    const SITE: &str = "https://www.aiec.fun";
    url == GITHUB_REPO
        || url
            .strip_prefix(GITHUB_REPO)
            .is_some_and(|rest| rest.starts_with('/'))
        || url == SITE
        || url.strip_prefix(SITE).is_some_and(|rest| rest.starts_with('/'))
}

/// 更新说明在关于卡里的预览长度（批次 193，按字符数算，不是字节数）。
const UPDATE_NOTES_PREVIEW_CHARS: usize = 160;

/// 取更新说明的预览文本（批次 193）。
///
/// 远端的 release notes 是英文 markdown，可能很长；关于卡里只放得下两行，
/// 所以这里按**字符数**截断，避免把多字节字符切坏。
fn update_notes_preview(notes: Option<&str>) -> String {
    let text = notes.unwrap_or("").trim();
    if text.is_empty() {
        return String::new();
    }
    let mut preview: String = text.chars().take(UPDATE_NOTES_PREVIEW_CHARS).collect();
    if text.chars().count() > UPDATE_NOTES_PREVIEW_CHARS {
        preview.push('…');
    }
    preview
}

/// 检查结果的状态行文案（批次 193）。
fn update_status_text(check: &crate::app_updater::UpdateCheckResult, current_version: &str) -> String {
    if check.update_available {
        format!("发现新版本 {}（来源 {}）", check.latest_version, check.source)
    }
    else {
        format!("已是最新版本（{current_version}）")
    }
}

/// 在后台线程里跑一次更新检查（批次 193）。
///
/// 原生壳在 Tauri 启动前接管进程：没有 `AppHandle`，也不能用
/// `tauri::async_runtime`（`cargo test --lib` 会在加载期炸
/// `STATUS_ENTRYPOINT_NOT_FOUND`）。所以这里自己起一个**当前线程**的
/// tokio 运行时跑 `app_updater::check_for_updates`，结果再交给
/// `slint::invoke_from_event_loop` 写回界面。
fn run_update_check(current_version: &str) -> Result<crate::app_updater::UpdateCheckResult, String> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|error| format!("无法创建网络运行时：{error}"))?;
    runtime.block_on(crate::app_updater::check_for_updates(current_version.to_string()))
}

/// 关于页「检查更新」的入口（批次 193）。
///
/// 铁律：**失败必须让用户看见** —— 出错时既写状态行也弹 error toast，
/// 不允许静默失败（AGENTS.md §0.2「在线升级的失败必须让用户看见」）。
fn start_update_check(app: &AppShell, state: &Arc<Mutex<NavState>>) {
    app.set_update_checking(true);
    app.set_update_available(false);
    app.set_update_release_url("".into());
    app.set_update_notes_label("".into());
    app.set_update_status_label("正在检查更新…".into());

    let weak = app.as_weak();
    let state = state.clone();
    let current_version = env!("CARGO_PKG_VERSION").to_string();

    std::thread::spawn(move || {
        let result = run_update_check(&current_version);
        let version = current_version.clone();
        let _ = slint::invoke_from_event_loop(move || {
            let Some(app) = weak.upgrade() else {
                return;
            };
            app.set_update_checking(false);
            match result {
                Ok(check) => {
                    app.set_update_status_label(update_status_text(&check, &version).into());
                    app.set_update_available(check.update_available);
                    if check.update_available {
                        app.set_update_release_url(check.release_url.clone().into());
                        let preview = update_notes_preview(check.notes.as_deref());
                        if !preview.is_empty() {
                            app.set_update_notes_label(format!("更新说明：{preview}").into());
                        }
                        push_toast(
                            &app,
                            &state,
                            "发现新版本",
                            &format!("{} · 来源 {}", check.latest_version, check.source),
                            "success",
                        );
                    }
                    else {
                        push_toast(
                            &app,
                            &state,
                            "已是最新版本",
                            &format!("当前版本 {version}（来源 {}）", check.source),
                            "success",
                        );
                    }
                }
                Err(message) => {
                    app.set_update_status_label(format!("检查失败：{message}").into());
                    push_toast(&app, &state, "检查更新失败", &message, "error");
                }
            }
        });
    });
}

fn push_toast(
    ui: &AppShell,
    state: &Arc<Mutex<NavState>>,
    title: &str,
    description: &str,
    kind: &'static str,
) {
    let (items, count) = {
        let mut guard = state.lock().unwrap();
        guard.next_toast_id += 1;
        let id = guard.next_toast_id;
        guard.toasts.push(ToastRow {
            id,
            title: title.to_string(),
            description: description.to_string(),
            kind,
        });
        while guard.toasts.len() > MAX_TOASTS {
            guard.toasts.remove(0);
        }
        let items: Vec<ToastItem> = guard.toasts.iter().map(to_toast_item).collect();
        let count = items.len() as i32;
        (items, count)
    };
    ui.set_toasts(slint::ModelRc::new(slint::VecModel::<ToastItem>::from(items)));
    ui.set_toast_count(count);
}

/// Removes a toast from the stack (the card timed out or the user closed it).
fn dismiss_toast(ui: &AppShell, state: &Arc<Mutex<NavState>>, id: i32) {
    let (items, count) = {
        let mut guard = state.lock().unwrap();
        guard.toasts.retain(|toast| toast.id != id);
        let items: Vec<ToastItem> = guard.toasts.iter().map(to_toast_item).collect();
        let count = items.len() as i32;
        (items, count)
    };
    ui.set_toasts(slint::ModelRc::new(slint::VecModel::<ToastItem>::from(items)));
    ui.set_toast_count(count);
}

/// Batch 186: resolves the local paths an action applies to. The target of the
/// context menu wins when the menu was opened on a row; otherwise the current
/// selection of the navigator is used (all visible rows for a select-all).
fn action_targets(state: &Arc<Mutex<NavState>>, target: &str) -> Vec<(String, bool)> {
    if !target.is_empty() {
        let path = std::path::Path::new(target);
        return vec![(target.to_string(), path.is_dir())];
    }
    let (directory, show_hidden, kinds, sort_mode, selected_index, selected_count) = {
        let guard = state.lock().unwrap();
        (
            guard.directory.clone(),
            guard.show_hidden,
            guard.visible_kinds,
            guard.sort_mode,
            guard.selected_index,
            guard.selected_count,
        )
    };
    if selected_count <= 0 {
        return Vec::new();
    }
    let (entries, _, _) = collect_entries(&directory, show_hidden, kinds, sort_mode);
    if selected_index >= 0 {
        entries
            .into_iter()
            .enumerate()
            .find(|(index, _)| *index as i32 == selected_index)
            .map(|(_, entry)| vec![(entry.path, entry.is_dir)])
            .unwrap_or_default()
    }
    else {
        entries
            .into_iter()
            .map(|entry| (entry.path, entry.is_dir))
            .collect()
    }
}

/// Batch 186: runs one of the local file operations of the context menu and
/// the keyboard shortcuts (new folder, rename, delete, copy, cut, paste).
fn execute_local_action(
    ui: &AppShell,
    state: &Arc<Mutex<NavState>>,
    action: &str,
    target: &str,
) {
    match action {
        "new-folder" => {
            let targets = action_targets(state, target);
            let parent = if let Some((path, is_dir)) = targets.first() {
                let candidate = std::path::PathBuf::from(path);
                if *is_dir {
                    candidate
                }
                else {
                    candidate
                        .parent()
                        .map(|value| value.to_path_buf())
                        .unwrap_or(candidate)
                }
            }
            else {
                state.lock().unwrap().directory.clone()
            };
            {
                let mut guard = state.lock().unwrap();
                guard.local_name_operation = Some(LocalNameOperation::NewFolder {
                    parent: parent.display().to_string(),
                });
            }
            ui.set_local_name_title(slint::SharedString::from("新建文件夹"));
            ui.set_local_name_value(slint::SharedString::from(""));
            ui.set_local_name_error(slint::SharedString::from(""));
            ui.set_local_name_open(true);
        }
        "rename" => {
            let targets = action_targets(state, target);
            if targets.is_empty() {
                push_toast(ui, state, "请先选择项目", "选中一个项目后再重命名", "info");
                return;
            }
            if targets.len() > 1 {
                push_toast(ui, state, "一次只能重命名一项", "请只选中一个项目", "info");
                return;
            }
            let source = targets[0].0.clone();
            let name = std::path::Path::new(&source)
                .file_name()
                .map(|value| value.to_string_lossy().to_string())
                .unwrap_or_else(|| source.clone());
            {
                let mut guard = state.lock().unwrap();
                guard.local_name_operation = Some(LocalNameOperation::Rename {
                    source: source.clone(),
                });
            }
            ui.set_local_name_title(slint::SharedString::from("重命名"));
            ui.set_local_name_value(name.into());
            ui.set_local_name_error(slint::SharedString::from(""));
            ui.set_local_name_open(true);
        }
        "delete" => {
            let targets = action_targets(state, target);
            if targets.is_empty() {
                push_toast(ui, state, "请先选择项目", "选中项目后再删除", "info");
                return;
            }
            let paths: Vec<String> = targets.iter().map(|(path, _)| path.clone()).collect();
            let (is_dir, name) = if paths.len() == 1 {
                let name = std::path::Path::new(&paths[0])
                    .file_name()
                    .map(|value| value.to_string_lossy().to_string())
                    .unwrap_or_else(|| paths[0].clone());
                (targets[0].1, name)
            }
            else {
                (false, format!("{} 个项目", paths.len()))
            };
            {
                let mut guard = state.lock().unwrap();
                guard.pending_delete = paths;
            }
            ui.set_local_delete_name(name.into());
            ui.set_local_delete_is_dir(is_dir);
            ui.set_local_delete_open(true);
        }
        "copy" | "cut" => {
            let targets = action_targets(state, target);
            if targets.is_empty() {
                push_toast(ui, state, "请先选择项目", "选中项目后再复制或剪切", "info");
                return;
            }
            let paths: Vec<String> = targets.iter().map(|(path, _)| path.clone()).collect();
            let count = paths.len();
            let cut = action == "cut";
            {
                let mut guard = state.lock().unwrap();
                guard.file_clipboard = Some(FileClipboard { paths, cut });
            }
            if cut {
                push_toast(ui, state, "已剪切", &format!("{count} 个项目"), "info");
            }
            else {
                push_toast(ui, state, "已复制", &format!("{count} 个项目"), "info");
            }
        }
        "paste" => {
            paste_clipboard(ui, state);
        }
        _ => {}
    }
}

/// Batch 186: pastes the local clipboard into the current directory. A cut
/// clears the clipboard once the move succeeded; a copy keeps it.
fn paste_clipboard(ui: &AppShell, state: &Arc<Mutex<NavState>>) {
    let (clipboard, destination) = {
        let guard = state.lock().unwrap();
        (
            guard.file_clipboard.clone(),
            guard.directory.display().to_string(),
        )
    };
    let Some(clipboard) = clipboard else {
        push_toast(ui, state, "剪贴板为空", "先复制或剪切项目", "info");
        return;
    };
    if clipboard.paths.is_empty() {
        push_toast(ui, state, "剪贴板为空", "先复制或剪切项目", "info");
        return;
    }
    let count = clipboard.paths.len() as u32;
    let result = if clipboard.cut {
        crate::file_operations::move_items(
            clipboard.paths.clone(),
            destination,
            Some("auto-rename".to_string()),
            None,
        )
    }
    else {
        crate::file_operations::copy_items(
            clipboard.paths.clone(),
            destination,
            Some("auto-rename".to_string()),
            None,
        )
    };
    if result.success {
        if clipboard.cut {
            state.lock().unwrap().file_clipboard = None;
        }
        refresh_view(ui, state);
        let copied = result.copied_count.unwrap_or(count);
        if clipboard.cut {
            push_toast(ui, state, "已粘贴", &format!("移动 {copied} 个项目"), "success");
        }
        else {
            push_toast(ui, state, "已粘贴", &format!("复制 {copied} 个项目"), "success");
        }
    }
    else {
        let message = result.error.unwrap_or_else(|| "粘贴失败".to_string());
        push_toast(ui, state, "粘贴失败", &message, "error");
    }
}

/// Batch 186: applies the shared name dialog after the user confirmed it.
fn confirm_local_name(ui: &AppShell, state: &Arc<Mutex<NavState>>) {
    let value = ui.get_local_name_value().trim().to_string();
    if value.is_empty() {
        ui.set_local_name_error(slint::SharedString::from("名称不能为空。"));
        return;
    }
    let operation = { state.lock().unwrap().local_name_operation.clone() };
    let Some(operation) = operation else {
        ui.set_local_name_open(false);
        return;
    };
    // Batch 204: an archive entry is renamed inside the archive itself; the
    // error of the archive writer is already a Chinese message.
    if let LocalNameOperation::ArchiveRename {
        archive_path,
        inner_path,
    } = &operation
    {
        if let Err(message) = crate::archive::write::rename_archive_entry(
            std::path::Path::new(archive_path),
            inner_path,
            &value,
        ) {
            ui.set_local_name_error(message.into());
            return;
        }
        let (current_inner, password) = {
            let mut guard = state.lock().unwrap();
            guard.local_name_operation = None;
            guard.archive_pending_delete = None;
            let current_inner = guard
                .archive
                .as_ref()
                .filter(|browse| browse.archive_path.as_str() == archive_path.as_str())
                .map(|browse| browse.inner_path.clone())
                .unwrap_or_default();
            (current_inner, guard.archive_password.clone())
        };
        ui.set_local_name_open(false);
        ui.set_local_name_error(slint::SharedString::from(""));
        // Batch 206: renaming the last entry of an implicit folder removes
        // that folder from the archive, so the reload falls back to its parent.
        if reopen_archive_after_write(ui, state, archive_path, &current_inner, password.as_deref()) {
            ui.set_active_page("archive".into());
        }
        push_toast(ui, state, "已重命名", &value, "success");
        return;
    }
    // Batch 205: a new folder inside the archive is created by the same
    // archive writer as rename and delete; failures stay in the dialog.
    if let LocalNameOperation::ArchiveMkdir {
        archive_path,
        parent_inner,
    } = &operation
    {
        if let Err(message) = crate::archive::write::create_directory_in_archive(
            std::path::Path::new(archive_path),
            parent_inner,
            &value,
        ) {
            ui.set_local_name_error(message.into());
            return;
        }
        let (current_inner, password) = {
            let mut guard = state.lock().unwrap();
            guard.local_name_operation = None;
            guard.archive_pending_delete = None;
            let current_inner = guard
                .archive
                .as_ref()
                .filter(|browse| browse.archive_path.as_str() == archive_path.as_str())
                .map(|browse| browse.inner_path.clone())
                .unwrap_or_default();
            (current_inner, guard.archive_password.clone())
        };
        ui.set_local_name_open(false);
        ui.set_local_name_error(slint::SharedString::from(""));
        // Batch 206: the same reload helper as rename and delete; the folder
        // of the new directory stays open whenever it exists.
        if reopen_archive_after_write(ui, state, archive_path, &current_inner, password.as_deref()) {
            ui.set_active_page("archive".into());
        }
        push_toast(ui, state, "已新建目录", &value, "success");
        return;
    }
    let result = match &operation {
        LocalNameOperation::NewFolder { parent } => {
            crate::file_operations::create_item(parent.clone(), value.clone(), true)
        }
        LocalNameOperation::Rename { source } => {
            crate::file_operations::rename_item(source.clone(), value.clone())
        }
        LocalNameOperation::ArchiveRename { .. } => return,
        LocalNameOperation::ArchiveMkdir { .. } => return,
    };
    if result.success {
        state.lock().unwrap().local_name_operation = None;
        ui.set_local_name_open(false);
        ui.set_local_name_error(slint::SharedString::from(""));
        refresh_view(ui, state);
        match operation {
            LocalNameOperation::NewFolder { .. } => {
                push_toast(ui, state, "已新建文件夹", &value, "success");
            }
            LocalNameOperation::Rename { .. } => {
                push_toast(ui, state, "已重命名", &value, "success");
            }
            LocalNameOperation::ArchiveRename { .. } => {}
            LocalNameOperation::ArchiveMkdir { .. } => {}
        }
    }
    else {
        let message = result.error.unwrap_or_else(|| "操作失败".to_string());
        ui.set_local_name_error(message.into());
    }
}

/// Batch 186: deletes the pending paths into the recycle bin.
fn confirm_local_delete(ui: &AppShell, state: &Arc<Mutex<NavState>>) {
    let paths = { std::mem::take(&mut state.lock().unwrap().pending_delete) };
    ui.set_local_delete_open(false);
    if paths.is_empty() {
        return;
    }
    let count = paths.len();
    let result = crate::file_operations::delete_items(paths, true);
    if result.success {
        refresh_view(ui, state);
        push_toast(ui, state, "已移到回收站", &format!("{count} 个项目"), "success");
    }
    else {
        let message = result.error.unwrap_or_else(|| "删除失败".to_string());
        push_toast(ui, state, "删除失败", &message, "error");
    }
}

/// Batch 186: runs a global search on a worker thread and fills the search
/// page of the shell. An empty result of the index query falls back to the
/// recursive directory search so a folder that was never indexed still works.
fn run_global_search(ui: &AppShell, state: &Arc<Mutex<NavState>>, query: String) {
    let trimmed = query.trim().to_string();
    if trimmed.is_empty() {
        ui.set_search_status(slint::SharedString::from("请输入搜索关键字"));
        return;
    }
    if ui.get_search_running() {
        return;
    }
    let (current_dir, base_dir, limit, depth) = {
        let guard = state.lock().unwrap();
        (
            guard.directory.clone(),
            app_data_base_directory(),
            guard.result_limit.max(1) as usize,
            guard.scan_depth.max(1) as u32,
        )
    };
    ui.set_search_results(slint::ModelRc::new(slint::VecModel::<FileEntry>::from(
        Vec::new(),
    )));
    ui.set_search_result_count(0);
    ui.set_search_running(true);
    ui.set_search_status(slint::SharedString::from("正在搜索…"));
    let weak = ui.as_weak();
    std::thread::spawn(move || {
        let mut results = match base_dir.clone() {
            Some(base) => crate::global_search::global_search_query_blocking(
                base,
                trimmed.clone(),
                crate::global_search::GlobalSearchQueryOptions {
                    limit,
                    include_files: true,
                    include_directories: true,
                    exact_match: false,
                    typo_tolerance: true,
                    min_score_threshold: None,
                },
            )
            .unwrap_or_default(),
            None => Vec::new(),
        };
        let mut error: Option<String> = None;
        if results.is_empty() {
            let base = base_dir.unwrap_or_else(|| current_dir.clone());
            match crate::global_search::search_directory_recursive_blocking(
                current_dir.display().to_string(),
                trimmed.clone(),
                depth,
                limit as u32,
                true,
                base,
            ) {
                Ok(found) => results = found,
                Err(message) => error = Some(message),
            }
        }
        let _ = slint::invoke_from_event_loop(move || {
            let Some(app) = weak.upgrade() else {
                return;
            };
            let entries: Vec<FileEntry> = results
                .iter()
                .enumerate()
                .map(|(index, entry)| FileEntry {
                    name: entry.name.clone().into(),
                    path: entry.path.clone().into(),
                    is_dir: entry.is_dir,
                    size: if entry.is_dir {
                        String::new()
                    }
                    else {
                        format_size(entry.size)
                    }
                    .into(),
                    modified: slint::SharedString::from(""),
                    ext: entry.ext.clone().unwrap_or_default().into(),
                    variant: if entry.is_dir { "dir" } else { "other" }.into(),
                    source_index: index as i32,
                })
                .collect();
            let count = entries.len() as i32;
            app.set_search_results(slint::ModelRc::new(slint::VecModel::<FileEntry>::from(
                entries,
            )));
            app.set_search_result_count(count);
            app.set_search_running(false);
            let status = if let Some(message) = error {
                format!("搜索失败：{message}")
            }
            else if count == 0 {
                "未找到结果".to_string()
            }
            else {
                format!("找到 {count} 个结果")
            };
            app.set_search_status(status.into());
        });
    });
}

/// Batch 186: opens the folder of a search result (or its parent folder for a
/// file) in the navigator.
fn activate_search_result(ui: &AppShell, state: &Arc<Mutex<NavState>>, path: &str) {
    let target = std::path::PathBuf::from(path);
    let directory = if target.is_dir() {
        target.clone()
    }
    else {
        match target.parent() {
            Some(parent) => parent.to_path_buf(),
            None => return,
        }
    };
    navigate_to(ui, state, &directory);
    ui.set_active_page(slint::SharedString::from("navigator"));
    if target.is_dir() {
        push_toast(ui, state, "已打开文件夹", path, "success");
    }
    else {
        push_toast(ui, state, "已定位到文件", "已在文件所在文件夹中显示", "info");
    }
}

/// The context menu of the native shell. The Vue build fills the menu from the
/// action registry (src/core/actions/registry.ts); the native shell ships the
/// subset the rewritten navigator can execute.
fn menu_items() -> Vec<MenuItem> {
    vec![
        MenuItem {
            id: 0,
            label: "打开".into(),
            action: "open".into(),
            enabled: true,
        },
        MenuItem {
            id: 1,
            label: "新建文件夹".into(),
            action: "new-folder".into(),
            enabled: true,
        },
        MenuItem {
            id: 2,
            label: "复制".into(),
            action: "copy".into(),
            enabled: true,
        },
        MenuItem {
            id: 3,
            label: "剪切".into(),
            action: "cut".into(),
            enabled: true,
        },
        MenuItem {
            id: 4,
            label: "粘贴".into(),
            action: "paste".into(),
            enabled: true,
        },
        MenuItem {
            id: 5,
            label: "重命名".into(),
            action: "rename".into(),
            enabled: true,
        },
        MenuItem {
            id: 6,
            label: "删除".into(),
            action: "delete".into(),
            enabled: true,
        },
        MenuItem {
            id: 7,
            label: "复制路径".into(),
            action: "copy-path".into(),
            enabled: true,
        },
        MenuItem {
            id: 8,
            label: "打开路径…".into(),
            action: "open-path".into(),
            enabled: true,
        },
        MenuItem {
            id: 9,
            label: "刷新".into(),
            action: "refresh".into(),
            enabled: true,
        },
    ]
}

/// Executes a context menu action.
fn handle_menu_action(
    ui: &AppShell,
    state: &Arc<Mutex<NavState>>,
    action: &str,
    target: &str,
) {
    ui.set_menu_visible(false);
    match action {
        "open" => {
            let path = std::path::PathBuf::from(target);
            if path.is_dir() {
                navigate_to(ui, state, &path);
                push_toast(ui, state, "已打开文件夹", target, "success");
            }
            else if open_with_default_app(&path) {
                push_toast(ui, state, "已打开", target, "success");
            }
            else {
                push_toast(ui, state, "打开失败", target, "error");
            }
        }
        "new-folder" | "copy" | "cut" | "paste" | "rename" | "delete" => {
            execute_local_action(ui, state, action, target);
        }
        "copy-path" => {
            if copy_to_clipboard(target) {
                push_toast(ui, state, "已复制路径", target, "success");
            }
            else {
                push_toast(ui, state, "复制失败", "剪贴板不可用", "error");
            }
        }
        "open-path" => {
            let current = {
                let mut guard = state.lock().unwrap();
                guard.dialog_purpose = DialogPurpose::OpenPath;
                guard.directory.display().to_string()
            };
            ui.set_dialog_title(slint::SharedString::from("打开路径"));
            ui.set_dialog_message(slint::SharedString::from(
                "输入要打开的文件夹路径，按 Enter 确认。",
            ));
            ui.set_dialog_confirm_label(slint::SharedString::from("打开"));
            // The dialog takes over the window: a path that was typed into the
            // address bar but never confirmed is dropped.
            cancel_combo_draft(ui, state);
            ui.set_dialog_path(current.into());
            ui.set_dialog_visible(true);
        }
        "refresh" => {
            refresh_view(ui, state);
            push_toast(ui, state, "已刷新", "", "info");
        }
        _ => {}
    }
}

/// Activates and restores the largest visible top-level window of this
/// process (batch 127). Used when a newly connected drive should bring the
/// window to the front.
#[cfg(target_os = "windows")]
fn focus_app_window() -> bool {
    use windows_sys::Win32::Foundation::{BOOL, HWND, LPARAM, RECT};
    use windows_sys::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        keybd_event, KEYEVENTF_KEYUP, VK_MENU,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        BringWindowToTop, EnumWindows, GetForegroundWindow, GetWindowRect,
        GetWindowThreadProcessId, IsWindowVisible, SetForegroundWindow, ShowWindow, SW_RESTORE,
    };

    struct Search {
        pid: u32,
        best: Option<(HWND, i64)>,
    }

    unsafe extern "system" fn visit(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let search = &mut *(lparam as *mut Search);
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == search.pid && IsWindowVisible(hwnd) != 0 {
            let mut rect: RECT = std::mem::zeroed();
            if GetWindowRect(hwnd, &mut rect) != 0 {
                let area = (rect.right - rect.left) as i64 * (rect.bottom - rect.top) as i64;
                if area > 0 && search.best.map(|(_, best)| area > best).unwrap_or(true) {
                    search.best = Some((hwnd, area));
                }
            }
        }
        1
    }

    let mut search = Search {
        pid: std::process::id(),
        best: None,
    };
    unsafe {
        EnumWindows(Some(visit), &mut search as *mut Search as LPARAM);
    }
    match search.best {
        Some((hwnd, _)) => unsafe {
            ShowWindow(hwnd, SW_RESTORE);
            if SetForegroundWindow(hwnd) != 0 {
                return true;
            }
            // Windows 前台锁：后台线程直接 SetForegroundWindow 会被拒绝
            // （"聚焦窗口失败"）。先注入一次 ALT 按下/抬起，让本进程成为
            // "最后输入事件"接收者（前台锁的放行条件之一），再置前重试。
            keybd_event(VK_MENU as u8, 0, 0, 0);
            keybd_event(VK_MENU as u8, 0, KEYEVENTF_KEYUP, 0);
            if SetForegroundWindow(hwnd) != 0 || GetForegroundWindow() == hwnd {
                return true;
            }
            // 仍失败时：把本线程输入队列临时挂到当前前台线程上，再置前并
            // 提到 Z 序顶部；拿到前台后立刻解除挂接。
            let foreground = GetForegroundWindow();
            let fg_thread = if !foreground.is_null() {
                let mut fg_pid = 0u32;
                GetWindowThreadProcessId(foreground, &mut fg_pid)
            } else {
                0
            };
            let current = GetCurrentThreadId();
            let attached =
                fg_thread != 0 && fg_thread != current && AttachThreadInput(current, fg_thread, 1) != 0;
            BringWindowToTop(hwnd);
            let raised = SetForegroundWindow(hwnd) != 0;
            if attached {
                AttachThreadInput(current, fg_thread, 0);
            }
            raised || GetForegroundWindow() == hwnd
        },
        None => false,
    }
}

#[cfg(not(target_os = "windows"))]
fn focus_app_window() -> bool {
    false
}

/// The handle of the largest visible top-level window of this process
/// (batch 157). The file picker is owned by that window, so it opens in
/// front of the app instead of behind it.
///
/// The enumeration is the one of [`focus_app_window`]: the biggest
/// visible window of the process is the main window. `Process::main_window_handle`
/// is not used on purpose — it lands on the 15x15 tray window.
#[cfg(target_os = "windows")]
fn app_window_handle() -> isize {
    use windows_sys::Win32::Foundation::{HWND, LPARAM, RECT};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindowRect, GetWindowThreadProcessId, IsWindowVisible,
    };

    struct Search {
        pid: u32,
        best: Option<(HWND, i64)>,
    }

    unsafe extern "system" fn visit(hwnd: HWND, lparam: LPARAM) -> i32 {
        let search = &mut *(lparam as *mut Search);
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid != search.pid || IsWindowVisible(hwnd) == 0 {
            return 1;
        }
        let mut rect = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        if GetWindowRect(hwnd, &mut rect) != 0 {
            let area = (rect.right - rect.left) as i64 * (rect.bottom - rect.top) as i64;
            if area > 0 {
                match search.best {
                    Some((_, best_area)) if best_area >= area => {}
                    _ => search.best = Some((hwnd, area)),
                }
            }
        }
        1
    }

    let mut search = Search {
        pid: std::process::id(),
        best: None,
    };
    unsafe {
        EnumWindows(Some(visit), &mut search as *mut Search as LPARAM);
    }

    match search.best {
        Some((hwnd, _)) => hwnd as isize,
        None => 0,
    }
}

/// The handle of the main window, or `0` when there is none.
#[cfg(not(target_os = "windows"))]
fn app_window_handle() -> isize {
    0
}

/// Opens a Windows settings URI through the shell (batch 127).
#[cfg(target_os = "windows")]
fn open_windows_settings(uri: &str) -> bool {
    use windows_sys::Win32::UI::Shell::ShellExecuteW;

    let verb: Vec<u16> = "open".encode_utf16().chain(std::iter::once(0)).collect();
    let target: Vec<u16> = uri.encode_utf16().chain(std::iter::once(0)).collect();
    let result = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            verb.as_ptr(),
            target.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            1,
        )
    };
    result as isize > 32
}

#[cfg(not(target_os = "windows"))]
fn open_windows_settings(_uri: &str) -> bool {
    false
}

/// Opens a file with the default handler of the operating system.
#[cfg(target_os = "windows")]
fn open_with_default_app(path: &std::path::Path) -> bool {
    std::process::Command::new("explorer.exe")
        .arg(path)
        .spawn()
        .is_ok()
}

#[cfg(not(target_os = "windows"))]
fn open_with_default_app(_path: &std::path::Path) -> bool {
    false
}

/// Copies a text into the clipboard of the operating system.
#[cfg(target_os = "windows")]
fn copy_to_clipboard(text: &str) -> bool {
    use std::io::Write;

    let mut child = match std::process::Command::new("clip.exe")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
    {
        Ok(child) => child,
        Err(_) => return false,
    };
    if let Some(mut stdin) = child.stdin.take() {
        if stdin.write_all(text.as_bytes()).is_err() {
            return false;
        }
    }
    let _ = child.wait();
    true
}

#[cfg(not(target_os = "windows"))]
fn copy_to_clipboard(_text: &str) -> bool {
    false
}

/// Resolves the per-user data directory of the app (`%APPDATA%\<identifier>\<user-data>`).
/// The native shell starts before the Tauri app is built, so the folder is
/// derived from the same identifier and storage config the Vue build uses.
fn user_data_directory() -> Option<std::path::PathBuf> {
    #[cfg(debug_assertions)]
    if let Some(root) = crate::app_dirs::isolated_root() {
        return Some(root.join("data"));
    }
    let identifier = crate::app_identity::IDENTIFIER;
    let name = crate::user_storage_files_config::user_storage_files_config()
        .user_data_dir_name
        .as_str();
    dirs::data_dir().map(|dir| dir.join(identifier).join(name))
}

/// Resolves the app's data folder (`%APPDATA%\<identifier>`), the parent of the
/// user data directory. The thumbnail cache lives directly in this folder; the
/// native shell starts before the Tauri app exists, so the path is derived from
/// the same identifier the Tauri path resolver uses.
fn app_data_base_directory() -> Option<std::path::PathBuf> {
    #[cfg(debug_assertions)]
    if let Some(root) = crate::app_dirs::isolated_root() {
        return Some(root.join("data"));
    }
    dirs::data_dir().map(|dir| dir.join(crate::app_identity::IDENTIFIER))
}

/// Reads the thumbnail cache totals (local + remote caches) for the storage
/// card. Reuses the same stat code the Vue settings page reaches through the
/// `get_thumbnail_cache_stats` command.
fn thumbnail_cache_stats() -> Result<crate::image_thumbnails::ThumbnailCacheStats, String> {
    let base = app_data_base_directory()
        .ok_or_else(|| "Failed to resolve app data directory".to_string())?;
    crate::image_thumbnails::thumbnail_cache_stats_in_app_data_dir(&base)
}

/// Formats the cache totals in the same style as the file browser summary:
/// `占用 51.5 MB · 878 项`.
fn thumbnail_cache_summary(stats: &crate::image_thumbnails::ThumbnailCacheStats) -> String {
    format!("占用 {} · {} 项", format_size(stats.size_bytes), stats.item_count)
}

/// Label shown when the cache totals cannot be read.
const THUMBNAIL_CACHE_UNAVAILABLE: &str = "无法读取缩略图缓存";

// ---------------------------------------------------------------------------
// Persisted user settings (batch 125).
// ---------------------------------------------------------------------------

/// The storage keys the native shell writes into `user-settings.json`. The Vue
/// side derives its allowed key set from the default settings object, so every
/// key listed here must also exist there (see the contract test).
// Read by the TypeScript contract test (`native-shell-settings-contract.test.ts`).
#[allow(dead_code)]
pub(crate) const NATIVE_SHELL_SETTING_KEYS: [&str; 23] = [
    KEY_THEME,
    KEY_NATIVE_THEME,
    KEY_VIEW_TYPE,
    KEY_DENSITY,
    KEY_LIST_SORT_COLUMN,
    KEY_LIST_SORT_DIRECTION,
    KEY_GRID_SORT_COLUMN,
    KEY_GRID_SORT_DIRECTION,
    KEY_SHOW_HIDDEN,
    KEY_SHORTCUT_BACK,
    KEY_SHORTCUT_FORWARD,
    KEY_SHORTCUT_UP,
    KEY_SHORTCUT_REFRESH,
    KEY_SHORTCUT_SELECT_ALL,
    KEY_SHORTCUT_CLEAR_SELECTION,
    KEY_INFO_PANEL_VISIBLE,
    KEY_FOCUS_ON_DRIVE_CONNECTED,
    KEY_DEFAULT_DIRECTORY,
    KEY_GLOBAL_SEARCH_PARALLEL_SCAN,
    KEY_GLOBAL_SEARCH_AUTO_REINDEX,
    KEY_GLOBAL_SEARCH_SCAN_DEPTH,
    KEY_GLOBAL_SEARCH_RESULT_LIMIT,
    KEY_GLOBAL_SEARCH_AUTO_SCAN_PERIOD,
];

const KEY_THEME: &str = "theme";
/// The exact native theme id. `base-light` has no selectable counterpart in
/// the Vue build, so the shared `theme` key carries a Vue-valid id while this
/// key keeps the native selection intact across restarts.
const KEY_NATIVE_THEME: &str = "nativeShell.theme";
const KEY_VIEW_TYPE: &str = "navigator.layout.type";
const KEY_DENSITY: &str = "navigator.thumbnailSize";
const KEY_LIST_SORT_COLUMN: &str = "navigator.listSortColumn";
const KEY_LIST_SORT_DIRECTION: &str = "navigator.listSortDirection";
const KEY_GRID_SORT_COLUMN: &str = "navigator.gridSortColumn";
const KEY_GRID_SORT_DIRECTION: &str = "navigator.gridSortDirection";
const KEY_SHOW_HIDDEN: &str = "navigator.showHiddenFiles";
const KEY_SHORTCUT_BACK: &str = "nativeShell.shortcuts.back";
const KEY_SHORTCUT_FORWARD: &str = "nativeShell.shortcuts.forward";
const KEY_SHORTCUT_UP: &str = "nativeShell.shortcuts.up";
const KEY_SHORTCUT_REFRESH: &str = "nativeShell.shortcuts.refresh";
const KEY_SHORTCUT_SELECT_ALL: &str = "nativeShell.shortcuts.select_all";
const KEY_SHORTCUT_CLEAR_SELECTION: &str = "nativeShell.shortcuts.clear_selection";
const KEY_INFO_PANEL_VISIBLE: &str = "nativeShell.infoPanelVisible";
/// Shared with the Vue storage category (`focusWindowOnDriveConnected`), so
/// the switch of the native shell and the Vue build stay in sync.
const KEY_FOCUS_ON_DRIVE_CONNECTED: &str = "focusWindowOnDriveConnected";
/// Startup folder of the native shell (batch 129). Native-shell specific:
/// the Vue build resolves its own navigator.defaultDirectory for new tabs, so
/// this key never changes the Vue behaviour.
const KEY_DEFAULT_DIRECTORY: &str = "nativeShell.defaultDirectory";
/// Shared with the Vue search category (globalSearch.parallelScan), so the
/// switch of the native shell and the Vue build stay in sync (batch 130).
const KEY_GLOBAL_SEARCH_PARALLEL_SCAN: &str = "globalSearch.parallelScan";
/// Shared with the Vue search category (globalSearch.autoReindexWhenIdle).
const KEY_GLOBAL_SEARCH_AUTO_REINDEX: &str = "globalSearch.autoReindexWhenIdle";
/// Shared with the Vue search category (globalSearch.scanDepth) (batch 131).
const KEY_GLOBAL_SEARCH_SCAN_DEPTH: &str = "globalSearch.scanDepth";
/// Shared with the Vue search category (globalSearch.resultLimit) (batch 131).
const KEY_GLOBAL_SEARCH_RESULT_LIMIT: &str = "globalSearch.resultLimit";
/// Shared with the Vue search category (globalSearch.autoScanPeriodMinutes)
/// (batch 132).
const KEY_GLOBAL_SEARCH_AUTO_SCAN_PERIOD: &str = "globalSearch.autoScanPeriodMinutes";

/// Default and bounds of the scan depth row (batch 131). The Vue field only
/// enforces the lower bound; the native stepper additionally stops at 999 so
/// repeated clicks cannot run away, and stored values are clamped to match.
const DEFAULT_SCAN_DEPTH: i32 = 9;
const MIN_SCAN_DEPTH: i32 = 1;
const MAX_SCAN_DEPTH: i32 = 999;
/// Default and bounds of the result limit row (batch 131), mirroring
/// SEARCH_CONSTANTS of the Vue build.
const DEFAULT_RESULT_LIMIT: i32 = 50;
const MIN_RESULT_LIMIT: i32 = 10;
const MAX_RESULT_LIMIT: i32 = 500;
/// Default and bounds of the auto reindex period row (batch 132). The Vue
/// field enforces a lower bound of 15 with a step of 15 and the default
/// settings use 1440 (24 hours); the native stepper stops at 43200 (30 days)
/// so repeated clicks cannot run away, and stored values are clamped to match.
const DEFAULT_AUTO_SCAN_PERIOD_MINUTES: i32 = 1440;
const MIN_AUTO_SCAN_PERIOD_MINUTES: i32 = 15;
const MAX_AUTO_SCAN_PERIOD_MINUTES: i32 = 43200;

fn clamp_scan_depth(value: i32) -> i32 {
    value.clamp(MIN_SCAN_DEPTH, MAX_SCAN_DEPTH)
}

fn clamp_result_limit(value: i32) -> i32 {
    value.clamp(MIN_RESULT_LIMIT, MAX_RESULT_LIMIT)
}

fn clamp_auto_scan_period_minutes(value: i32) -> i32 {
    value.clamp(MIN_AUTO_SCAN_PERIOD_MINUTES, MAX_AUTO_SCAN_PERIOD_MINUTES)
}

/// One storage key per entry of `SHORTCUT_IDS`, in the same order.
const SHORTCUT_SETTING_KEYS: [&str; 6] = [
    KEY_SHORTCUT_BACK,
    KEY_SHORTCUT_FORWARD,
    KEY_SHORTCUT_UP,
    KEY_SHORTCUT_REFRESH,
    KEY_SHORTCUT_SELECT_ALL,
    KEY_SHORTCUT_CLEAR_SELECTION,
];

/// Native theme id -> the id stored in the shared `theme` key. The Vue side
/// only accepts `dark` and the five AFM themes; `base-light` maps to the
/// default light theme, `base-dark` to the classic dark theme.
const THEME_VUE_IDS: [(&str, &str); 7] = [
    ("base-light", "afm-soft-light"),
    ("base-dark", "dark"),
    ("afm-warm-light", "afm-warm-light"),
    ("afm-warm-dark", "afm-warm-dark"),
    ("afm-vivid-light", "afm-vivid-light"),
    ("afm-cool-light", "afm-cool-light"),
    ("afm-soft-light", "afm-soft-light"),
];

fn vue_theme_id(theme_id: &str) -> &str {
    THEME_VUE_IDS
        .iter()
        .find(|(id, _)| *id == theme_id)
        .map(|(_, vue_id)| *vue_id)
        .unwrap_or(DEFAULT_THEME_ID)
}

fn native_theme_id(vue_theme: &str) -> Option<&'static str> {
    match vue_theme {
        "dark" => Some("base-dark"),
        value if THEME_IDS.contains(&value) => THEME_IDS.iter().copied().find(|id| *id == value),
        _ => None,
    }
}

fn view_layout_title(mode: &str) -> &'static str {
    match mode {
        "grid" => "gridLayout",
        _ => "listLayout",
    }
}

/// The stored settings the native shell reads back at startup. Unknown or
/// missing keys keep the default so an older or partial file never breaks the
/// shell.
#[derive(Clone, PartialEq, Eq)]
struct PersistedSettings {
    theme: String,
    view_mode: String,
    density: String,
    sort_mode: SortMode,
    show_hidden: bool,
    shortcuts: [bool; 6],
    info_panel_visible: bool,
    focus_window_on_drive_connected: bool,
    default_directory: String,
    parallel_scan: bool,
    auto_reindex_when_idle: bool,
    scan_depth: i32,
    result_limit: i32,
    auto_scan_period_minutes: i32,
}

impl Default for PersistedSettings {
    fn default() -> Self {
        Self {
            theme: DEFAULT_THEME_ID.to_string(),
            view_mode: "list".to_string(),
            density: "medium".to_string(),
            sort_mode: SortMode::Name,
            show_hidden: false,
            shortcuts: [true; 6],
            info_panel_visible: true,
            focus_window_on_drive_connected: true,
            default_directory: String::new(),
            parallel_scan: false,
            auto_reindex_when_idle: true,
            scan_depth: DEFAULT_SCAN_DEPTH,
            result_limit: DEFAULT_RESULT_LIMIT,
            auto_scan_period_minutes: DEFAULT_AUTO_SCAN_PERIOD_MINUTES,
        }
    }
}

fn user_settings_file_path() -> Option<std::path::PathBuf> {
    let directory = user_data_directory()?;
    let file_name = crate::user_storage_files_config::user_storage_files_config()
        .file_names
        .user_settings
        .as_str();
    Some(directory.join(file_name))
}

fn read_settings_object() -> Result<serde_json::Map<String, serde_json::Value>, String> {
    let path = user_settings_file_path().ok_or_else(|| "无法解析用户设置路径".to_string())?;
    match std::fs::read_to_string(&path) {
        Ok(text) => {
            if text.trim().is_empty() {
                return Ok(serde_json::Map::new());
            }
            match serde_json::from_str::<serde_json::Value>(&text) {
                Ok(serde_json::Value::Object(map)) => Ok(map),
                Ok(_) => Err("用户设置文件格式无效".to_string()),
                Err(error) => Err(format!("用户设置文件解析失败：{error}")),
            }
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            Ok(serde_json::Map::new())
        }
        Err(error) => Err(format!("读取用户设置失败：{error}")),
    }
}

fn settings_from_map(map: &serde_json::Map<String, serde_json::Value>) -> PersistedSettings {
    let mut settings = PersistedSettings::default();

    let stored_native_theme = map
        .get(KEY_NATIVE_THEME)
        .and_then(|value| value.as_str())
        .filter(|id| THEME_IDS.contains(id));
    if let Some(id) = stored_native_theme {
        settings.theme = id.to_string();
    }
    else if let Some(vue_theme) = map.get(KEY_THEME).and_then(|value| value.as_str()) {
        if let Some(id) = native_theme_id(vue_theme) {
            settings.theme = id.to_string();
        }
    }

    let layout_name = map.get(KEY_VIEW_TYPE).and_then(|value| match value {
        serde_json::Value::Object(object) => object
            .get("name")
            .and_then(|name| name.as_str())
            .map(str::to_string),
        serde_json::Value::String(name) => Some(name.clone()),
        _ => None,
    });
    if let Some(name) = layout_name {
        if name == "grid" || name == "list" {
            settings.view_mode = name;
        }
    }

    if let Some(tier) = map.get(KEY_DENSITY).and_then(|value| value.as_str()) {
        if DENSITY_TIERS.contains(&tier) {
            settings.density = tier.to_string();
        }
    }

    let sort_column = map
        .get(KEY_LIST_SORT_COLUMN)
        .and_then(|value| value.as_str())
        .or_else(|| map.get(KEY_GRID_SORT_COLUMN).and_then(|value| value.as_str()));
    if let Some(column) = sort_column {
        settings.sort_mode = match column {
            "size" => SortMode::Size,
            "modified" | "date" => SortMode::Date,
            "name" => SortMode::Name,
            _ => settings.sort_mode,
        };
    }

    if let Some(value) = map.get(KEY_SHOW_HIDDEN).and_then(|value| value.as_bool()) {
        settings.show_hidden = value;
    }

    if let Some(value) = map
        .get(KEY_INFO_PANEL_VISIBLE)
        .and_then(|value| value.as_bool())
    {
        settings.info_panel_visible = value;
    }

    if let Some(value) = map
        .get(KEY_FOCUS_ON_DRIVE_CONNECTED)
        .and_then(|value| value.as_bool())
    {
        settings.focus_window_on_drive_connected = value;
    }

    if let Some(value) = map.get(KEY_DEFAULT_DIRECTORY).and_then(|value| value.as_str()) {
        settings.default_directory = normalize_default_directory(value);
    }

    if let Some(value) = map
        .get(KEY_GLOBAL_SEARCH_PARALLEL_SCAN)
        .and_then(|value| value.as_bool())
    {
        settings.parallel_scan = value;
    }

    if let Some(value) = map
        .get(KEY_GLOBAL_SEARCH_AUTO_REINDEX)
        .and_then(|value| value.as_bool())
    {
        settings.auto_reindex_when_idle = value;
    }

    if let Some(value) = map
        .get(KEY_GLOBAL_SEARCH_SCAN_DEPTH)
        .and_then(|value| value.as_i64())
    {
        settings.scan_depth = clamp_scan_depth(
            value.clamp(i64::from(MIN_SCAN_DEPTH), i64::from(MAX_SCAN_DEPTH)) as i32,
        );
    }

    if let Some(value) = map
        .get(KEY_GLOBAL_SEARCH_RESULT_LIMIT)
        .and_then(|value| value.as_i64())
    {
        settings.result_limit = clamp_result_limit(
            value.clamp(i64::from(MIN_RESULT_LIMIT), i64::from(MAX_RESULT_LIMIT)) as i32,
        );
    }

    if let Some(value) = map
        .get(KEY_GLOBAL_SEARCH_AUTO_SCAN_PERIOD)
        .and_then(|value| value.as_i64())
    {
        settings.auto_scan_period_minutes = clamp_auto_scan_period_minutes(
            value.clamp(
                i64::from(MIN_AUTO_SCAN_PERIOD_MINUTES),
                i64::from(MAX_AUTO_SCAN_PERIOD_MINUTES),
            ) as i32,
        );
    }

    for (index, key) in SHORTCUT_SETTING_KEYS.iter().enumerate() {
        if let Some(value) = map.get(*key).and_then(|value| value.as_bool()) {
            settings.shortcuts[index] = value;
        }
    }

    settings
}

fn load_persisted_settings() -> PersistedSettings {
    match read_settings_object() {
        Ok(map) => settings_from_map(&map),
        Err(error) => {
            eprintln!("[native-ui] {error}; using default settings");
            PersistedSettings::default()
        }
    }
}

fn write_settings_keys(updates: Vec<(&str, serde_json::Value)>) -> Result<(), String> {
    let path = user_settings_file_path().ok_or_else(|| "无法解析用户设置路径".to_string())?;
    let mut map = read_settings_object()?;
    for (key, value) in updates {
        map.insert(key.to_string(), value);
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("创建用户设置目录失败：{error}"))?;
    }
    let text = serde_json::to_string_pretty(&serde_json::Value::Object(map))
        .map_err(|error| format!("序列化用户设置失败：{error}"))?;
    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("user-settings.json");
    let temp_path = path.with_file_name(format!("{file_name}.tmp-{}", std::process::id()));
    if let Err(error) = std::fs::write(&temp_path, text.as_bytes()) {
        let _ = std::fs::remove_file(&temp_path);
        return Err(format!("写入用户设置失败：{error}"));
    }
    if let Err(error) = std::fs::rename(&temp_path, &path) {
        let _ = std::fs::remove_file(&temp_path);
        return Err(format!("替换用户设置失败：{error}"));
    }
    Ok(())
}

/// Writes the changed keys and tells the user when the write fails: a silent
/// failure would look like the setting was saved while it is lost on restart.
fn persist_settings(
    ui: &AppShell,
    state: &Arc<Mutex<NavState>>,
    updates: Vec<(&str, serde_json::Value)>,
) {
    if let Err(error) = write_settings_keys(updates) {
        eprintln!("[native-ui] {error}");
        push_toast(ui, state, "设置保存失败", error.as_str(), "error");
    }
}

/// Saves the startup directory picked in the tabs card (batch 129). An empty
/// value resets to the user home folder; a path that is not a folder is
/// rejected with an error toast and leaves the stored value untouched.
fn save_default_directory(ui: &AppShell, state: &Arc<Mutex<NavState>>, input: &str) {
    let normalized = normalize_default_directory(input);
    if normalized.is_empty() {
        {
            let mut guard = state.lock().unwrap();
            guard.default_directory.clear();
        }
        let label = default_directory_label("");
        ui.set_default_directory_label(label.into());
        persist_settings(
            ui,
            state,
            vec![(KEY_DEFAULT_DIRECTORY, serde_json::json!(""))],
        );
        push_toast(ui, state, "已恢复默认目录", "启动时将打开用户主目录", "success");
        return;
    }
    let path = std::path::PathBuf::from(&normalized);
    if !path.is_dir() {
        push_toast(ui, state, "保存失败", "目录不存在或不是文件夹", "error");
        return;
    }
    {
        let mut guard = state.lock().unwrap();
        guard.default_directory = normalized.clone();
    }
    let label = default_directory_label(&normalized);
    ui.set_default_directory_label(label.into());
    persist_settings(
        ui,
        state,
        vec![(KEY_DEFAULT_DIRECTORY, serde_json::json!(normalized.clone()))],
    );
    push_toast(ui, state, "已保存默认目录", &normalized, "success");
}

/// Title of a tab (batch 189): the last segment of its directory, or the whole
/// path for a drive root ("C:\") that has no file name.
fn tab_title(directory: &std::path::Path) -> String {
    directory
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| directory.display().to_string())
}

/// Builds the Slint tab model from the tab snapshots and the active index.
fn tab_rows(tabs: &[TabSnapshot], active: usize) -> Vec<TabRow> {
    tabs.iter()
        .enumerate()
        .map(|(index, tab)| TabRow {
            id: tab.id,
            title: tab_title(&tab.directory).into(),
            active: index == active,
        })
        .collect()
}

/// Copies the live fields of `guard` into the snapshot of the active tab.
fn sync_active_tab(guard: &mut NavState) {
    let active = guard.active_tab;
    if let Some(tab) = guard.tabs.get_mut(active) {
        tab.directory = guard.directory.clone();
        tab.back = guard.back.clone();
        tab.forward = guard.forward.clone();
    }
}

/// Result of closing a tab (batch 189): the new active index and whether the
/// closed tab was the active one. `None` when the last tab would be closed or
/// the indexes are out of range.
fn tab_after_close(len: usize, active: usize, closing: usize) -> Option<(usize, bool)> {
    if len <= 1 || closing >= len || active >= len {
        return None;
    }
    let was_active = closing == active;
    let new_len = len - 1;
    let new_active = if closing < active {
        active - 1
    } else if closing == active {
        active.min(new_len - 1)
    } else {
        active
    };
    Some((new_active, was_active))
}

/// Rebuilds the list view and the folder tree from the current directory and
/// pushes the result into the Slint models. The selection is cleared because
/// the row indexes no longer match.
fn refresh_view(ui: &AppShell, state: &Arc<Mutex<NavState>>) {
    let (directory, show_hidden, kinds, sort_mode) = {
        let guard = state.lock().unwrap();
        (
            guard.directory.clone(),
            guard.show_hidden,
            guard.visible_kinds,
            guard.sort_mode,
        )
    };

    let (mut entries, count, bytes) =
        collect_entries(&directory, show_hidden, kinds, sort_mode);
    for (index, entry) in entries.iter_mut().enumerate() {
        entry.source_index = index as i32;
    }
    let dir_entries: Vec<EntryRow> = entries
        .iter()
        .filter(|entry| entry.variant == "dir")
        .cloned()
        .collect();
    let image_entries: Vec<EntryRow> = entries
        .iter()
        .filter(|entry| entry.variant == "image")
        .cloned()
        .collect();
    let video_entries: Vec<EntryRow> = entries
        .iter()
        .filter(|entry| entry.variant == "video")
        .cloned()
        .collect();
    let other_entries: Vec<EntryRow> = entries
        .iter()
        .filter(|entry| entry.variant == "other")
        .cloned()
        .collect();
    let entries: Vec<FileEntry> = entries.into_iter().map(to_file_entry).collect();
    ui.set_entries(slint::ModelRc::new(slint::VecModel::<FileEntry>::from(entries)));
    ui.set_dir_entries(push_model(dir_entries));
    ui.set_image_entries(push_model(image_entries));
    ui.set_video_entries(push_model(video_entries));
    ui.set_other_entries(push_model(other_entries));

    let expanded = {
        let guard = state.lock().unwrap();
        guard.expanded.clone()
    };
    let tree: Vec<TreeNode> = collect_tree(&directory, &expanded, show_hidden)
        .into_iter()
        .map(|node| TreeNode {
            label: node.label.into(),
            path: node.path.into(),
            depth: node.depth,
            expanded: node.expanded,
            is_dir: node.is_dir,
            has_children: node.has_children,
        })
        .collect();
    ui.set_tree_nodes(slint::ModelRc::new(slint::VecModel::<TreeNode>::from(tree)));

    // The path field of the address bar shows the current directory.
    ui.set_combo_text(directory.display().to_string().into());
    ui.set_total_count(count as i32);
    ui.set_summary_text(format!("共 {} 项 · {}", count, format_size(bytes)).into());
    ui.set_selected_index(-1);
    ui.set_selected_count(0);
    ui.set_selected_text(String::new().into());

    let (rows, tab_count) = {
        let mut guard = state.lock().unwrap();
        guard.selected_index = -1;
        guard.selected_count = 0;
        sync_active_tab(&mut guard);
        (
            tab_rows(&guard.tabs, guard.active_tab),
            guard.tabs.len() as i32,
        )
    };
    ui.set_tabs(slint::ModelRc::new(slint::VecModel::<TabRow>::from(rows)));
    ui.set_tab_count(tab_count);
}

/// Drops a pending path entry in the address bar and puts the directory the
/// browser is in back into the field.
///
/// The address bar of the native shell is edited in place, so a path that was
/// typed but never confirmed stays on screen and pretends to be the current
/// directory (batch 138). The Rust side owns the directory, so it is the only
/// place that knows what the field has to fall back to. The suggestion bubble
/// is closed with it: it belongs to the dropped entry.
fn cancel_combo_draft(ui: &AppShell, state: &Arc<Mutex<NavState>>) {
    let directory = { state.lock().unwrap().directory.clone() };
    ui.set_combo_text(directory.display().to_string().into());
    ui.set_combo_menu_visible(false);
}

/// Opens a directory and records it in the history.
fn navigate_to(ui: &AppShell, state: &Arc<Mutex<NavState>>, target: &std::path::Path) {
    let target = target.to_path_buf();
    if !target.is_dir() {
        return;
    }
    {
        let mut guard = state.lock().unwrap();
        if guard.directory == target {
            return;
        }
        let current = guard.directory.clone();
        guard.back.push(current);
        guard.forward.clear();
        guard.directory = target.clone();
        // The tree follows the navigator: the chain of the new folder is
        // opened so the folder stays visible in the tree.
        for path in tree_chain(&target) {
            guard
                .expanded
                .insert(path.to_string_lossy().to_string());
        }
    }
    refresh_view(ui, state);
}

fn go_back(ui: &AppShell, state: &Arc<Mutex<NavState>>) {
    let moved = {
        let mut guard = state.lock().unwrap();
        match guard.back.pop() {
            Some(previous) => {
                let current = guard.directory.clone();
                guard.forward.push(current);
                guard.directory = previous;
                true
            }
            None => false,
        }
    };
    if moved {
        refresh_view(ui, state);
    }
}

fn go_forward(ui: &AppShell, state: &Arc<Mutex<NavState>>) {
    let moved = {
        let mut guard = state.lock().unwrap();
        match guard.forward.pop() {
            Some(next) => {
                let current = guard.directory.clone();
                guard.back.push(current);
                guard.directory = next;
                true
            }
            None => false,
        }
    };
    if moved {
        refresh_view(ui, state);
    }
}

fn go_up(ui: &AppShell, state: &Arc<Mutex<NavState>>) {
    let parent = {
        let guard = state.lock().unwrap();
        guard.directory.parent().map(|parent| parent.to_path_buf())
    };
    if let Some(parent) = parent {
        if parent.as_os_str().is_empty() {
            return;
        }
        navigate_to(ui, state, &parent);
    }
}

// ---- tabs (batch 189) ----

/// Switches the navigator to the tab with `id`: the live fields are saved into
/// the old tab's snapshot before the target snapshot is loaded.
fn select_tab(ui: &AppShell, state: &Arc<Mutex<NavState>>, id: i32) {
    let switched = {
        let mut guard = state.lock().unwrap();
        let Some(index) = guard.tabs.iter().position(|tab| tab.id == id) else {
            return;
        };
        if index == guard.active_tab {
            false
        } else {
            sync_active_tab(&mut guard);
            let snapshot = guard.tabs[index].clone();
            guard.active_tab = index;
            guard.directory = snapshot.directory.clone();
            guard.back = snapshot.back.clone();
            guard.forward = snapshot.forward.clone();
            guard.selected_index = -1;
            guard.selected_count = 0;
            for path in tree_chain(&snapshot.directory) {
                guard.expanded.insert(path.to_string_lossy().to_string());
            }
            true
        }
    };
    if switched {
        refresh_view(ui, state);
    }
}

/// Opens another tab at the directory the active tab shows and activates it.
fn open_new_tab(ui: &AppShell, state: &Arc<Mutex<NavState>>) {
    {
        let mut guard = state.lock().unwrap();
        sync_active_tab(&mut guard);
        let snapshot = TabSnapshot {
            id: guard.next_tab_id,
            directory: guard.directory.clone(),
            back: Vec::new(),
            forward: Vec::new(),
        };
        guard.next_tab_id += 1;
        guard.tabs.push(snapshot);
        guard.active_tab = guard.tabs.len() - 1;
    }
    refresh_view(ui, state);
}

/// Closes the tab with `id`. The last remaining tab cannot be closed.
fn close_tab(ui: &AppShell, state: &Arc<Mutex<NavState>>, id: i32) {
    let active_changed = {
        let mut guard = state.lock().unwrap();
        let Some(index) = guard.tabs.iter().position(|tab| tab.id == id) else {
            return;
        };
        let Some((new_active, was_active)) =
            tab_after_close(guard.tabs.len(), guard.active_tab, index)
        else {
            return;
        };
        sync_active_tab(&mut guard);
        guard.tabs.remove(index);
        guard.active_tab = new_active;
        if was_active {
            let snapshot = guard.tabs[new_active].clone();
            guard.directory = snapshot.directory.clone();
            guard.back = snapshot.back.clone();
            guard.forward = snapshot.forward.clone();
            guard.selected_index = -1;
            guard.selected_count = 0;
            for path in tree_chain(&snapshot.directory) {
                guard.expanded.insert(path.to_string_lossy().to_string());
            }
        }
        was_active
    };
    if active_changed {
        refresh_view(ui, state);
    } else {
        let (rows, count) = {
            let mut guard = state.lock().unwrap();
            sync_active_tab(&mut guard);
            (
                tab_rows(&guard.tabs, guard.active_tab),
                guard.tabs.len() as i32,
            )
        };
        ui.set_tabs(slint::ModelRc::new(slint::VecModel::<TabRow>::from(rows)));
        ui.set_tab_count(count);
    }
}

// ---- drive hover panel (batch 152) ----
//
// The drive rows are built once at start-up from the drive list of the Rust
// side. The label rules mirror the Vue build (src/utils/drive-short-label.ts)
// so the same drive reads the same in both shells.

/// Short badge of a drive row: `C:\` shows `C` (no colon), a UNC path and a
/// mount point show their last segment, and a label longer than eight
/// characters is cut to seven plus an ellipsis.
fn drive_short_label(mount_point: &str) -> String {
    if mount_point.is_empty() {
        return String::new();
    }
    if mount_point.starts_with("\\\\") {
        let trimmed = mount_point.trim_end_matches('\\');
        let label = trimmed
            .split('\\')
            .filter(|segment| !segment.is_empty())
            .last()
            .unwrap_or("");
        return truncate_drive_label(label);
    }
    let bytes = mount_point.as_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        return ((bytes[0] as char).to_ascii_uppercase()).to_string();
    }
    let trimmed = mount_point.trim_end_matches(['/', '\\']);
    let label = if trimmed.is_empty() {
        mount_point
    }
    else {
        trimmed
            .split(['/', '\\'])
            .filter(|segment| !segment.is_empty())
            .last()
            .unwrap_or("")
    };
    truncate_drive_label(label)
}

fn truncate_drive_label(label: &str) -> String {
    const MAX_LABEL_LENGTH: usize = 8;
    if label.chars().count() <= MAX_LABEL_LENGTH {
        return label.to_string();
    }
    let mut out: String = label.chars().take(MAX_LABEL_LENGTH - 1).collect();
    out.push('…');
    out
}

/// Drops a trailing `(X:)` suffix of a volume name. The name the drive list
/// reports is `Windows (C:)`; the panel already shows the letter in the short
/// label column, so the suffix would repeat it. A name that is nothing but the
/// suffix is kept as is.
fn strip_drive_letter_suffix(name: &str) -> String {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let stripped = strip_trailing_drive_letter(trimmed).trim();
    if stripped.is_empty() {
        trimmed.to_string()
    }
    else {
        stripped.to_string()
    }
}

fn strip_trailing_drive_letter(value: &str) -> &str {
    let bytes = value.as_bytes();
    let len = bytes.len();
    // The shortest suffix is `(C:)`: four bytes at the end.
    if len < 4 || bytes[len - 1] != b')' {
        return value;
    }
    if bytes[len - 4] != b'(' || !bytes[len - 3].is_ascii_alphabetic() || bytes[len - 2] != b':'
    {
        return value;
    }
    let mut end = len - 4;
    while end > 0 && (bytes[end - 1] == b' ' || bytes[end - 1] == b'\t') {
        end -= 1;
    }
    &value[..end]
}

/// Display name of a drive row: the volume name without the suffix, or the
/// mount point when the name is empty.
fn drive_display_name(name: &str, mount_point: &str) -> String {
    let stripped = strip_drive_letter_suffix(name);
    if stripped.is_empty() {
        mount_point.to_string()
    }
    else {
        stripped
    }
}

/// Which icon a drive row shows. The order follows the Vue panel: a WSL
/// distribution wins over a network share, a network share over a removable
/// drive, everything else is a plain disk.
fn drive_icon_kind(drive_type: &str, is_removable: bool) -> &'static str {
    if drive_type == "WSL" {
        return "wsl";
    }
    if drive_type == "Network" {
        return "network";
    }
    if is_removable {
        return "removable";
    }
    "disk"
}

/// Reads the drive list and maps it to the rows of the hover panel. A failure
/// leaves the panel in its empty state.
fn drive_entries() -> Vec<DriveEntry> {
    match crate::dir_reader::get_system_drives_blocking() {
        Ok(drives) => drives
            .into_iter()
            .map(|drive| {
                let display_name = drive_display_name(&drive.name, &drive.mount_point);
                DriveEntry {
                    path: drive.path.as_str().into(),
                    mount_point: drive.mount_point.as_str().into(),
                    short_label: drive_short_label(&drive.mount_point).into(),
                    display_name: display_name.into(),
                    icon_kind: drive_icon_kind(&drive.drive_type, drive.is_removable).into(),
                }
            })
            .collect(),
        Err(error) => {
            eprintln!("[native-ui] drives listing failed: {error}");
            Vec::new()
        }
    }
}

/// Mapped network drives of the settings card (batch 165): the same filter as
/// the Vue section (`drive_type == "Network"`). A failure leaves the card in
/// its empty state.
fn network_drive_rows() -> Vec<NetworkDriveRow> {
    match crate::dir_reader::get_system_drives_blocking() {
        Ok(drives) => drives
            .into_iter()
            .filter(|drive| drive.drive_type == "Network")
            .map(|drive| {
                let trimmed_file_system = drive.file_system.trim();
                let file_system = if trimmed_file_system.is_empty() {
                    "未知文件系统".to_string()
                }
                else {
                    trimmed_file_system.to_string()
                };
                NetworkDriveRow {
                    name: drive_display_name(&drive.name, &drive.mount_point).into(),
                    path: drive.path.as_str().into(),
                    mount_point: drive.mount_point.as_str().into(),
                    detail: format!(
                        "{} · 可用 {} / 共 {}",
                        file_system,
                        format_size(drive.available_space),
                        format_size(drive.total_space)
                    )
                    .into(),
                }
            })
            .collect(),
        Err(error) => {
            eprintln!("[native-ui] network drives listing failed: {error}");
            Vec::new()
        }
    }
}

/// Fills both drive models of the shell: the rail hover panel (batch 152) and
/// the network drives card of the settings page (batch 165). It runs at
/// start-up and after a mount, an unmount or a manual refresh.
fn refresh_drive_models(app: &AppShell) {
    let drives = drive_entries();
    app.set_drive_count(drives.len() as i32);
    app.set_drive_entries(slint::ModelRc::new(slint::VecModel::<DriveEntry>::from(drives)));

    let network = network_drive_rows();
    app.set_network_drive_count(network.len() as i32);
    app.set_network_drives(slint::ModelRc::new(slint::VecModel::<NetworkDriveRow>::from(network)));
}

/// Batch 212: one favorite of the Vue build (`user-stats.json`).
struct FavoriteItem {
    path: String,
    name: String,
    is_dir: bool,
    category_id: String,
}

/// Batch 212: one favorite category of the Vue build.
struct FavoriteCategory {
    id: String,
    name: String,
}

/// Batch 212: the id of the virtual "uncategorized" section of the quick
/// access page. The Vue build uses the same key for its own virtual section
/// (`__afm_uncategorized__`), so both builds name the same group.
const UNCATEGORIZED_CATEGORY_ID: &str = "__afm_uncategorized__";

/// Batch 212: the selection of the quick access page. The empty id means
/// "all favorites".
#[derive(Default)]
struct DashboardState {
    selected_category: String,
}

/// Batch 212: parses the favorites of `user-stats.json`. The file holds
/// `favorites` (the entries) and `favoriteCategories` (their groups); the
/// order of both arrays is the order the user arranged them in, so the arrays
/// are kept as they are.
///
/// The folder icon of an entry needs to know whether the path is a folder, so
/// this function touches the disk (`exists` / `is_dir`) and is therefore not
/// a pure function: the same JSON gives different results when the paths
/// behind it disappear.
fn parse_favorites(raw: &str) -> (Vec<FavoriteCategory>, Vec<FavoriteItem>) {
    let value: serde_json::Value = match serde_json::from_str(raw) {
        Ok(value) => value,
        Err(error) => {
            eprintln!("[native-ui] favorites file malformed: {error}");
            return (Vec::new(), Vec::new());
        }
    };

    let categories = value
        .get("favoriteCategories")
        .and_then(serde_json::Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(|row| {
                    let id = row.get("id").and_then(serde_json::Value::as_str)?;
                    let name = row
                        .get("name")
                        .and_then(serde_json::Value::as_str)
                        .unwrap_or(id);
                    Some(FavoriteCategory {
                        id: id.to_string(),
                        name: name.to_string(),
                    })
                })
                .collect()
        })
        .unwrap_or_default();

    let favorites = value
        .get("favorites")
        .and_then(serde_json::Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(|row| {
                    let path = row.get("path").and_then(serde_json::Value::as_str)?;
                    // An empty alias means "no alias": the Vue build falls back
                    // to the file name in that case, so an empty name must
                    // never reach the list.
                    let alias = row
                        .get("alias")
                        .and_then(serde_json::Value::as_str)
                        .map(str::trim)
                        .filter(|alias| !alias.is_empty());
                    let name = alias.map(str::to_string).unwrap_or_else(|| {
                        std::path::Path::new(path)
                            .file_name()
                            .map(|name| name.to_string_lossy().to_string())
                            .unwrap_or_else(|| path.to_string())
                    });
                    let candidate = std::path::Path::new(path);
                    let is_file = row
                        .get("isFile")
                        .and_then(serde_json::Value::as_bool)
                        .unwrap_or(false);
                    let is_dir = if candidate.exists() {
                        candidate.is_dir()
                    }
                    else {
                        !is_file
                    };
                    let category_id = row
                        .get("categoryId")
                        .and_then(serde_json::Value::as_str)
                        .unwrap_or_default()
                        .to_string();
                    Some(FavoriteItem {
                        path: path.to_string(),
                        name,
                        is_dir,
                        category_id,
                    })
                })
                .collect()
        })
        .unwrap_or_default();

    (categories, favorites)
}

/// Batch 212: reads the favorites of the quick access page from the user
/// data directory.
fn load_favorites(user_data_dir: &std::path::Path) -> (Vec<FavoriteCategory>, Vec<FavoriteItem>) {
    let file_name = &crate::user_storage_files_config::user_storage_files_config()
        .file_names
        .user_stats;
    let path = user_data_dir.join(file_name);
    match std::fs::read_to_string(&path) {
        Ok(raw) => parse_favorites(&raw),
        Err(error) => {
            eprintln!("[native-ui] favorites file unreadable: {error}");
            (Vec::new(), Vec::new())
        }
    }
}

/// Batch 212: the rows of the left column of the quick access page. "全部"
/// comes first, then the categories of the user in their own order.
fn favorite_category_rows(
    categories: &[FavoriteCategory],
    favorites: &[FavoriteItem],
    selected: &str,
) -> Vec<FavoriteCategoryRow> {
    let mut rows = Vec::with_capacity(categories.len() + 1);
    rows.push(FavoriteCategoryRow {
        id: String::new().into(),
        name: "全部".to_string().into(),
        count: favorites.len() as i32,
        selected: selected.is_empty(),
    });
    for category in categories {
        let count = favorites
            .iter()
            .filter(|item| item.category_id == category.id)
            .count();
        rows.push(FavoriteCategoryRow {
            id: category.id.clone().into(),
            name: category.name.clone().into(),
            count: count as i32,
            selected: selected == category.id,
        });
    }
    // The Vue build has a virtual "uncategorized" section: it holds the
    // favorites whose category was deleted (their `categoryId` became null).
    // The section only shows up when there is something in it.
    let uncategorized = favorites
        .iter()
        .filter(|item| item.category_id.is_empty())
        .count();
    if uncategorized > 0 {
        rows.push(FavoriteCategoryRow {
            id: UNCATEGORIZED_CATEGORY_ID.to_string().into(),
            name: "未分类".to_string().into(),
            count: uncategorized as i32,
            selected: selected == UNCATEGORIZED_CATEGORY_ID,
        });
    }
    rows
}

/// Batch 212: the rows of the right column of the quick access page: the
/// favorites of the selected category ("全部" shows every one of them, the
/// virtual "未分类" section shows the ones without a category).
fn favorite_rows(favorites: &[FavoriteItem], selected: &str) -> Vec<FavoriteRow> {
    favorites
        .iter()
        .filter(|item| {
            if selected.is_empty() {
                true
            }
            else if selected == UNCATEGORIZED_CATEGORY_ID {
                item.category_id.is_empty()
            }
            else {
                item.category_id == selected
            }
        })
        .map(|item| FavoriteRow {
            name: item.name.clone().into(),
            path: item.path.clone().into(),
            is_dir: item.is_dir,
        })
        .collect()
}

/// Batch 212: fills the models of the quick access page.
fn refresh_favorite_models(app: &AppShell, dashboard_state: &Arc<Mutex<DashboardState>>) {
    let (categories, favorites) = match user_data_directory() {
        Some(user_data_dir) => load_favorites(&user_data_dir),
        None => (Vec::new(), Vec::new()),
    };
    let selected = {
        let guard = dashboard_state.lock().unwrap();
        guard.selected_category.clone()
    };
    let category_rows = favorite_category_rows(&categories, &favorites, &selected);
    let favorite_rows = favorite_rows(&favorites, &selected);
    app.set_favorite_category_count(category_rows.len() as i32);
    app.set_favorite_categories(slint::ModelRc::new(
        slint::VecModel::<FavoriteCategoryRow>::from(category_rows),
    ));
    app.set_favorite_count(favorite_rows.len() as i32);
    app.set_favorites(slint::ModelRc::new(slint::VecModel::<FavoriteRow>::from(
        favorite_rows,
    )));
}

/// Maps one scanned LAN share to the row of the mount dialog (batch 165). A
/// host-only entry (no share listed) keeps the share empty so picking it
/// fills the host and leaves the share name to the user.
fn network_share_row(entry: crate::dir_reader::NetworkShareEntry) -> NetworkShareRow {
    let host = entry.host;
    let share = entry.share.unwrap_or_default();
    let title = if share.is_empty() {
        format!("\\\\{host}")
    }
    else {
        format!("\\\\{host}\\{share}")
    };
    let mut parts: Vec<String> = Vec::new();
    if let Some(name) = entry.host_name {
        let trimmed = name.trim();
        if !trimmed.is_empty() {
            parts.push(format!("计算机名 {trimmed}"));
        }
    }
    if let Some(remark) = entry.remark {
        let trimmed = remark.trim();
        if !trimmed.is_empty() {
            parts.push(trimmed.to_string());
        }
    }
    if share.is_empty() {
        parts.push("未列出共享，请手动填写共享名".to_string());
    }
    let detail = parts.join(" · ");
    NetworkShareRow {
        host: host.into(),
        share: share.into(),
        title: title.into(),
        detail: detail.into(),
    }
}

/// Opens the "添加网络驱动器" dialog (batch 165) with clean fields and starts
/// the share scan right away.
fn open_network_mount(app: &AppShell) {
    app.set_network_mount_error("".into());
    app.set_network_mount_host("".into());
    app.set_network_mount_share("".into());
    app.set_network_mount_drive("".into());
    app.set_network_mount_user("".into());
    app.set_network_mount_password("".into());
    app.set_network_mount_busy(false);
    app.set_network_scan_running(false);
    app.set_network_scan_message("".into());
    app.set_network_scan_count(0);
    app.set_network_scan_entries(slint::ModelRc::new(slint::VecModel::<NetworkShareRow>::from(
        Vec::new(),
    )));
    app.set_network_mount_visible(true);
    start_network_scan(app);
}

/// Scans the LAN shares on a worker thread and fills the result list. The scan
/// can take several seconds, so the window stays responsive; the running flag
/// keeps a second scan out while the first one is still going.
fn start_network_scan(app: &AppShell) {
    if app.get_network_scan_running() {
        return;
    }
    app.set_network_scan_running(true);
    app.set_network_scan_message("正在扫描局域网共享…".into());
    let weak = app.as_weak();
    std::thread::spawn(move || {
        let entries = crate::dir_reader::scan_network_shares_blocking();
        let _ = slint::invoke_from_event_loop(move || {
            let Some(app) = weak.upgrade() else {
                return;
            };
            let rows = entries
                .into_iter()
                .map(network_share_row)
                .collect::<Vec<NetworkShareRow>>();
            let count = rows.len() as i32;
            app.set_network_scan_running(false);
            app.set_network_scan_entries(slint::ModelRc::new(
                slint::VecModel::<NetworkShareRow>::from(rows),
            ));
            app.set_network_scan_count(count);
            let message = if count == 0 {
                "没有找到可用的共享主机。可以手动填写主机与共享名。".to_string()
            }
            else {
                format!("找到 {count} 个共享位置，点击一条可以自动填入。")
            };
            app.set_network_scan_message(message.into());
        });
    });
}

/// Picking a scanned row fills the host and the share name of the dialog.
fn network_share_picked(app: &AppShell, host: &str, share: &str) {
    app.set_network_mount_host(host.into());
    app.set_network_mount_share(share.into());
    app.set_network_mount_error("".into());
}

/// Reads the fields back and mounts the SMB share on a worker thread. A
/// failure keeps the dialog open with the real error of the system and keeps
/// what the user typed, so a typo in the share name does not cost the form.
fn save_network_mount(app: &AppShell, state: &Arc<Mutex<NavState>>) {
    if app.get_network_mount_busy() {
        return;
    }
    let host = app.get_network_mount_host().trim().to_string();
    let share = app.get_network_mount_share().trim().to_string();
    let drive = app.get_network_mount_drive().trim().to_string();
    let user = app.get_network_mount_user().trim().to_string();
    let password = app.get_network_mount_password().to_string();

    if host.is_empty() {
        app.set_network_mount_error("请填写主机名称或 IP 地址。".into());
        return;
    }
    if share.is_empty() {
        app.set_network_mount_error("请填写共享名。".into());
        return;
    }

    let params = crate::dir_reader::NetworkShareParams {
        protocol: "smb".to_string(),
        host,
        port: None,
        username: if user.is_empty() { None } else { Some(user) },
        password: if password.is_empty() { None } else { Some(password) },
        remote_path: share.clone(),
        mount_name: share.clone(),
        drive_letter: if drive.is_empty() { None } else { Some(drive) },
    };
    app.set_network_mount_error("".into());
    app.set_network_mount_busy(true);
    let weak = app.as_weak();
    let state = state.clone();
    let share_for_message = share.clone();
    std::thread::spawn(move || {
        let result = crate::dir_reader::mount_network_share_blocking(params);
        let _ = slint::invoke_from_event_loop(move || {
            let Some(app) = weak.upgrade() else {
                return;
            };
            app.set_network_mount_busy(false);
            match result {
                Ok(letter) => {
                    app.set_network_mount_error("".into());
                    app.set_network_mount_password("".into());
                    app.set_network_mount_visible(false);
                    refresh_drive_models(&app);
                    let trimmed_letter = letter.trim().trim_end_matches(':').to_string();
                    let message = if trimmed_letter.is_empty() {
                        format!("{share_for_message} 已挂载。")
                    }
                    else {
                        format!("{share_for_message} 已映射为 {trimmed_letter}: 盘。")
                    };
                    push_toast(&app, &state, "已挂载网络驱动器", &message, "success");
                }
                Err(message) => {
                    app.set_network_mount_error(message.into());
                    // The drive list may still change on a failed attempt
                    // (a half-made mapping is cleaned by the backend), so the
                    // card is refreshed as well.
                    refresh_drive_models(&app);
                }
            }
        });
    });
}

/// Unmaps a network drive on a worker thread and refreshes the card.
fn unmount_network_drive(
    app: &AppShell,
    state: &Arc<Mutex<NavState>>,
    path: String,
    mount_point: String,
) {
    let weak = app.as_weak();
    let state = state.clone();
    let mount_point_for_message = mount_point.clone();
    std::thread::spawn(move || {
        let result = crate::dir_reader::disconnect_drive_blocking(
            path,
            mount_point,
            "Network".to_string(),
        );
        let _ = slint::invoke_from_event_loop(move || {
            let Some(app) = weak.upgrade() else {
                return;
            };
            refresh_drive_models(&app);
            match result {
                Ok(()) => {
                    let message = format!("{mount_point_for_message} 已断开。");
                    push_toast(&app, &state, "已卸载网络驱动器", &message, "success");
                }
                Err(message) => {
                    push_toast(&app, &state, "卸载失败", &message, "error");
                }
            }
        });
    });
}

/// Opens the drive picked in the hover panel. The navigator page takes the
/// path through the same door as a folder entry: the address bar draft is
/// dropped first, then the page switches and navigates.
fn open_drive(ui: &AppShell, state: &Arc<Mutex<NavState>>, path: &str) {
    cancel_combo_draft(ui, state);
    ui.set_active_page("navigator".into());
    ui.set_drives_panel_open(false);
    let target = std::path::Path::new(path);
    if !target.is_dir() {
        push_toast(ui, state, "打开失败", "驱动器不可用", "error");
        return;
    }
    navigate_to(ui, state, target);
}

/// One personal directory of the profile hover panel (batch 153). It is the
/// Rust side twin of the `PersonalEntry` model of the Slint side.
#[derive(Clone, Debug, PartialEq)]
struct PersonalDir {
    id: String,
    title: String,
    path: String,
    icon_kind: String,
}

/// The built-in personal directories (batch 153). The order, the names and the
/// icons follow the Vue panel
/// (`src/modules/home/composables/use-user-directories.ts`).
const PERSONAL_BUILTINS: &[(&str, &str, &str)] = &[
    ("home", "首页", "home"),
    ("desktop", "桌面", "desktop"),
    ("downloads", "下载", "download"),
    ("documents", "文件", "document"),
    ("pictures", "图片", "picture"),
    ("videos", "视频", "video"),
    ("music", "音乐", "music"),
];

/// The default directory of a built-in personal directory. A directory the
/// system does not know is skipped, like the Vue build does.
fn default_personal_path(id: &str) -> Option<std::path::PathBuf> {
    match id {
        "home" => dirs::home_dir(),
        "desktop" => dirs::desktop_dir(),
        "downloads" => dirs::download_dir(),
        "documents" => dirs::document_dir(),
        "pictures" => dirs::picture_dir(),
        // The `dirs` crate knows no video and no music folder on Windows, but
        // Explorer does: they are known folders of the shell. The Vue build
        // asks Tauri for them (`@tauri-apps/api/path`), so the native shell
        // asks the registry as well — otherwise the panel would be missing
        // two rows.
        "videos" => windows_known_folder(WINDOWS_FOLDER_VIDEOS, "Videos").or_else(dirs::video_dir),
        "music" => windows_known_folder(WINDOWS_FOLDER_MUSIC, "Music").or_else(dirs::audio_dir),
        _ => None,
    }
}

/// The known folder ids of the Windows shell for the video and the music
/// folder (the `User Shell Folders` key of the registry).
const WINDOWS_FOLDER_VIDEOS: &str = "{18989B1D-99B5-455B-841C-AB7C74E4DDFC}";
const WINDOWS_FOLDER_MUSIC: &str = "{4BD8D571-6D19-48D3-BE97-422220080E43}";

/// Reads a known folder of the current user. Windows knows the video and the
/// music folder as "known folders" of the shell: the path is in the registry
/// (`User Shell Folders`) when the folder was redirected, and in the profile
/// directory when nothing was. The Vue build asks Tauri for the same folders,
/// so the native shell has to answer with the same paths.
#[cfg(windows)]
fn windows_known_folder(folder_id: &str, folder_name: &str) -> Option<std::path::PathBuf> {
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;

    let current_user = RegKey::predef(HKEY_CURRENT_USER);
    if let Ok(key) = current_user.open_subkey(
        r"Software\Microsoft\Windows\CurrentVersion\Explorer\User Shell Folders",
    ) {
        if let Ok(value) = key.get_value::<String, _>(folder_id) {
            let expanded = expand_windows_placeholders(&value);
            if !expanded.trim().is_empty() {
                return Some(std::path::PathBuf::from(expanded));
            }
        }
    }
    // Nothing was redirected: the shell answers with the folder of the profile
    // directory, even when the folder does not exist yet.
    let profile = std::env::var_os("USERPROFILE")?;
    let mut path = std::path::PathBuf::from(profile);
    path.push(folder_name);
    Some(path)
}

#[cfg(not(windows))]
fn windows_known_folder(_folder_id: &str, _folder_name: &str) -> Option<std::path::PathBuf> {
    None
}

/// Expands the `%NAME%` placeholders of a Windows path template.
fn expand_windows_placeholders(value: &str) -> String {
    let mut expanded = value.to_string();
    for name in ["USERPROFILE", "OneDrive", "HOMEDRIVE", "HOMEPATH"] {
        if let Ok(replacement) = std::env::var(name) {
            expanded = expanded.replace(&format!("%{name}%"), &replacement);
        }
    }
    expanded
}

/// The paths are shown with forward slashes, like the Vue build does
/// (`normalizePath` turns the Windows separators into slashes).
fn normalize_display_path(path: &str) -> String {
    if cfg!(windows) {
        path.replace('\\', "/")
    }
    else {
        path.to_string()
    }
}

/// Which icon a personal directory row shows. The Vue panel names the Lucide
/// icon component, the native shell has its own set.
fn personal_icon_kind(icon: &str) -> &'static str {
    match icon {
        "HomeIcon" => "home",
        "MonitorIcon" => "desktop",
        "DownloadIcon" => "download",
        "FileTextIcon" => "document",
        "ImageIcon" => "picture",
        "VideoIcon" => "video",
        "MusicIcon" => "music",
        _ => "folder",
    }
}

/// Builds the rows of the profile panel: the built-in directories first, then
/// the custom ones. `customizations` is the `userDirectories` object of
/// `user-settings.json`, `order` its `userDirectoryOrder`. The rules are the
/// ones of the Vue panel (`use-user-directories.ts`).
fn build_personal_entries(
    builtins: &[PersonalDir],
    customizations: &serde_json::Map<String, serde_json::Value>,
    order: &[String],
) -> Vec<PersonalDir> {
    let mut directories: Vec<PersonalDir> = Vec::new();

    for builtin in builtins {
        let customization = customizations.get(&builtin.id);
        if customization
            .and_then(|value| value.get("deleted"))
            .and_then(serde_json::Value::as_bool)
            == Some(true)
        {
            continue;
        }
        let title = customization
            .and_then(|value| value.get("title"))
            .and_then(serde_json::Value::as_str)
            .filter(|text| !text.trim().is_empty())
            .unwrap_or(builtin.title.as_str());
        let path = customization
            .and_then(|value| value.get("path"))
            .and_then(serde_json::Value::as_str)
            .filter(|text| !text.trim().is_empty())
            .map(normalize_display_path)
            .unwrap_or_else(|| normalize_display_path(builtin.path.as_str()));
        let icon_kind = customization
            .and_then(|value| value.get("icon"))
            .and_then(serde_json::Value::as_str)
            .filter(|text| !text.trim().is_empty())
            .map(personal_icon_kind)
            .unwrap_or(builtin.icon_kind.as_str());
        directories.push(PersonalDir {
            id: builtin.id.clone(),
            title: title.to_string(),
            path: path.to_string(),
            icon_kind: icon_kind.to_string(),
        });
    }

    // The custom entries follow, in the order they appear in the settings.
    for (id, customization) in customizations {
        if PERSONAL_BUILTINS
            .iter()
            .any(|(builtin, _, _)| *builtin == id.as_str())
        {
            continue;
        }
        if customization
            .get("deleted")
            .and_then(serde_json::Value::as_bool)
            == Some(true)
        {
            continue;
        }
        let Some(path) = customization
            .get("path")
            .and_then(serde_json::Value::as_str)
            .filter(|text| !text.trim().is_empty())
            .map(normalize_display_path)
        else {
            continue;
        };
        let title = customization
            .get("title")
            .and_then(serde_json::Value::as_str)
            .filter(|text| !text.trim().is_empty())
            .unwrap_or(id.as_str());
        let icon_kind = customization
            .get("icon")
            .and_then(serde_json::Value::as_str)
            .filter(|text| !text.trim().is_empty())
            .map(personal_icon_kind)
            .unwrap_or("folder");
        directories.push(PersonalDir {
            id: id.clone(),
            title: title.to_string(),
            path: path.to_string(),
            icon_kind: icon_kind.to_string(),
        });
    }

    apply_personal_order(directories, order)
}

/// Reorders the rows the way the Vue panel does
/// (`src/modules/home/utils/personal-directory-order.ts`): the ids named in
/// `order` come first in that order, the rows that are not named keep their
/// relative order and follow, unknown ids are ignored.
fn apply_personal_order(directories: Vec<PersonalDir>, order: &[String]) -> Vec<PersonalDir> {
    if order.is_empty() {
        return directories;
    }
    let mut used = vec![false; directories.len()];
    let mut ordered: Vec<PersonalDir> = Vec::with_capacity(directories.len());
    for id in order {
        if let Some(index) = directories.iter().position(|directory| &directory.id == id) {
            if !used[index] {
                used[index] = true;
                ordered.push(directories[index].clone());
            }
        }
    }
    for (index, directory) in directories.iter().enumerate() {
        if !used[index] {
            ordered.push(directory.clone());
        }
    }
    ordered
}

/// Reads the personal directories of the profile panel: the built-in ones with
/// the customizations of `user-settings.json` and the order the user dragged
/// them into.
fn personal_directory_entries() -> Vec<PersonalDir> {
    let builtins: Vec<PersonalDir> = PERSONAL_BUILTINS
        .iter()
        .filter_map(|(id, title, icon_kind)| {
            let path = default_personal_path(id)?;
            Some(PersonalDir {
                id: (*id).to_string(),
                title: (*title).to_string(),
                path: path.to_string_lossy().to_string(),
                icon_kind: (*icon_kind).to_string(),
            })
        })
        .collect();

    let settings = read_settings_object().unwrap_or_default();
    let customizations = settings
        .get("userDirectories")
        .and_then(serde_json::Value::as_object)
        .cloned()
        .unwrap_or_default();
    let order: Vec<String> = settings
        .get("userDirectoryOrder")
        .and_then(serde_json::Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();

    build_personal_entries(&builtins, &customizations, &order)
}

/// Opens the personal directory picked in the hover panel. The navigator page
/// takes the path through the same door as a folder entry: the address bar
/// draft is dropped first, then the page switches and navigates.
fn open_personal_directory(ui: &AppShell, state: &Arc<Mutex<NavState>>, path: &str) {
    cancel_combo_draft(ui, state);
    ui.set_active_page("navigator".into());
    ui.set_personal_panel_open(false);
    let target = std::path::Path::new(path);
    if !target.is_dir() {
        push_toast(ui, state, "打开失败", "文件夹不可用", "error");
        return;
    }
    navigate_to(ui, state, target);
}

// ---------------------------------------------------------------------------
// Remote connections (batch 154): the hover panel of the rail and the page.
// ---------------------------------------------------------------------------

/// The protocols that belong to the "网盘" section of the hover panel. The
/// other ones (FTP / FTPS / SFTP) are servers.
fn remote_is_netdisk(protocol: crate::remote::RemoteProtocol) -> bool {
    matches!(
        protocol,
        crate::remote::RemoteProtocol::BaiduPan
            | crate::remote::RemoteProtocol::QuarkPan
            | crate::remote::RemoteProtocol::AliyunPan
            | crate::remote::RemoteProtocol::OnedrivePan
    )
}

/// The icon of a connection row: a cloud for the net disks, a server for the
/// FTP / FTPS / SFTP connections.
fn remote_icon_kind(is_netdisk: bool) -> &'static str {
    if is_netdisk {
        "cloud"
    }
    else {
        "server"
    }
}

/// The text on the right of a connection row: the host and the port of a
/// server, the host of a net disk.
fn remote_detail_text(host: &str, port: u16, is_netdisk: bool) -> String {
    if is_netdisk {
        host.to_string()
    }
    else {
        format!("{host}:{port}")
    }
}

/// The badge next to the name of a connection: "双屏" when the connection has
/// a local directory (opening it shows the local tree next to the remote
/// one), empty otherwise.
fn remote_split_label(local_path: Option<&str>) -> &'static str {
    match local_path {
        Some(path) if !path.trim().is_empty() => "双屏",
        _ => "",
    }
}

/// One saved remote connection, as the row of the hover panel and of the
/// connection list of the remote page.
fn remote_connection_entry(connection: &crate::remote::RemoteConnection) -> RemoteConnectionEntry {
    let is_netdisk = remote_is_netdisk(connection.protocol);
    RemoteConnectionEntry {
        id: connection.id.clone().into(),
        name: connection.name.clone().into(),
        detail: remote_detail_text(&connection.host, connection.port, is_netdisk).into(),
        icon_kind: remote_icon_kind(is_netdisk).into(),
        split_label: remote_split_label(connection.local_path.as_deref()).into(),
    }
}

/// The saved remote connections, split into the two groups of the hover
/// panel: the net disks and the servers. The remote page shows the whole
/// list (the net disks first).
struct RemoteConnectionGroups {
    netdisk: Vec<RemoteConnectionEntry>,
    servers: Vec<RemoteConnectionEntry>,
    all: Vec<RemoteConnectionEntry>,
}

/// Reads the connection table and maps it to the rows of the hover panel and
/// of the remote page. A failure leaves both lists empty: an unreadable
/// connection file must not take the whole panel down.
fn load_remote_connections(user_data_dir: &std::path::Path) -> RemoteConnectionGroups {
    let connections = match crate::remote::load_connections(user_data_dir) {
        Ok(connections) => connections,
        Err(error) => {
            eprintln!("[native-ui] remote connections listing failed: {error}");
            return RemoteConnectionGroups {
                netdisk: Vec::new(),
                servers: Vec::new(),
                all: Vec::new(),
            };
        }
    };
    let mut groups = RemoteConnectionGroups {
        netdisk: Vec::new(),
        servers: Vec::new(),
        all: Vec::new(),
    };
    for connection in &connections {
        let entry = remote_connection_entry(connection);
        if remote_is_netdisk(connection.protocol) {
            groups.netdisk.push(entry);
        }
        else {
            groups.servers.push(entry);
        }
    }
    groups.all = connections.iter().map(remote_connection_entry).collect();
    groups
}

/// The state of the remote page (batch 154): the connection that is open, the
/// directory that is listed and the rows of the last listing. The refresh
/// button needs the first two, the click on a row needs the third.
#[derive(Clone, Debug, Default)]
struct RemotePageState {
    connection_id: String,
    path: String,
    rows: Vec<RemoteRow>,
    /// The write action that the name dialog waits for (batch 156).
    pending: Option<PendingRemoteWrite>,
    /// The cancel token of the running transfer (batch 158).
    transfer_cancel: Option<crate::remote::TransferCancel>,
    /// The conflict decision the conflict dialog is waiting for (batch 158).
    pending_conflict: Option<std::sync::mpsc::Sender<crate::remote::ConflictDecision>>,
    /// The host key the dialog is waiting for (batch 162).
    pending_hostkey: Option<PendingHostKey>,
}

/// The host key that the host key dialog is asking the user about (batch 162).
///
/// The dialog only carries text; the trusted record needs the structured
/// tuple (host, port, kind) and the connection that has to be retried after
/// the user trusted the key, so all of it lives here.
#[derive(Clone, Debug)]
struct PendingHostKey {
    connection_id: String,
    path: String,
    host: String,
    port: u16,
    fingerprint: String,
    key_type: String,
    kind: crate::remote::TrustKind,
    changed: bool,
}

/// One row of the remote listing: the path, the name and the kind.
#[derive(Clone, Debug)]
struct RemoteRow {
    path: String,
    name: String,
    is_dir: bool,
}

/// The write action that the name dialog waits for (batch 156).
///
/// The dialog is opened before the operation is known: the user types the
/// name first, and only then does the shell decide whether a directory is
/// created or an entry is renamed.
#[derive(Clone, Debug)]
enum PendingRemoteWrite {
    /// Create a directory in the directory that is open.
    NewDir { connection_id: String, parent: String },
    /// Rename the entry that is selected, in place.
    Rename {
        connection_id: String,
        from_path: String,
        name: String,
        parent: String,
    },
}

/// The modification time of a remote entry, in the local time of the machine.
fn format_remote_time(millis: u64) -> String {
    match std::time::UNIX_EPOCH.checked_add(std::time::Duration::from_millis(millis)) {
        Some(time) => format_local_time(time),
        None => String::new(),
    }
}

/// The rows of the remote listing: the folders first, then the files, both
/// sorted by name.
fn remote_file_entries(entries: Vec<crate::remote::RemoteEntry>) -> Vec<RemoteFileEntry> {
    let mut rows: Vec<RemoteFileEntry> = entries
        .into_iter()
        .map(|entry| RemoteFileEntry {
            name: entry.name.clone().into(),
            path: entry.path.clone().into(),
            is_dir: entry.is_dir,
            size: if entry.is_dir {
                "—".into()
            }
            else {
                format_size(entry.size).into()
            },
            modified: format_remote_time(entry.modified_time).into(),
        })
        .collect();
    rows.sort_by(|left, right| {
        right
            .is_dir
            .cmp(&left.is_dir)
            .then_with(|| {
                left.name
                    .as_str()
                    .to_lowercase()
                    .cmp(&right.name.as_str().to_lowercase())
            })
    });
    rows
}

/// Splits a remote path of the form `<scheme>://<连接 id>/<远端路径>` into the
/// connection id and the path of the remote directory.
fn split_remote_url(path: &str) -> Option<(String, String)> {
    let rest = path.split_once("://")?.1;
    let (id, tail) = match rest.split_once('/') {
        Some((id, tail)) => (id, tail),
        None => (rest, ""),
    };
    if id.is_empty() {
        return None;
    }
    Some((id.to_string(), format!("/{tail}")))
}

/// Opens a remote connection in the remote page and lists the directory it
/// points at. `remote_path` is `None` for the first opening: the initial
/// path of the connection is used then.
fn open_remote_directory(
    ui: &AppShell,
    state: &Arc<Mutex<NavState>>,
    remote_state: &Arc<Mutex<RemotePageState>>,
    connection_id: &str,
    remote_path: Option<&str>,
) {
    let Some(user_data_dir) = user_data_directory() else {
        push_toast(ui, state, "打开失败", "找不到用户数据目录。", "error");
        return;
    };
    let Some(app_data_dir) = app_data_base_directory() else {
        push_toast(ui, state, "打开失败", "找不到应用数据目录。", "error");
        return;
    };
    let connections = match crate::remote::load_connections(&user_data_dir) {
        Ok(connections) => connections,
        Err(error) => {
            push_toast(
                ui,
                state,
                "打开失败",
                &format!("读取远程连接列表失败：{}", error.message),
                "error",
            );
            return;
        }
    };
    let Some(connection) = connections.iter().find(|item| item.id == connection_id) else {
        push_toast(ui, state, "打开失败", "这条远程连接已经不在连接列表里了。", "error");
        return;
    };
    let path = match remote_path {
        Some(path) if !path.trim().is_empty() => path.to_string(),
        _ => {
            if connection.initial_path.trim().is_empty() {
                "/".to_string()
            }
            else {
                connection.initial_path.clone()
            }
        }
    };
    {
        let mut guard = remote_state.lock().unwrap();
        guard.connection_id = connection.id.clone();
        guard.path = path.clone();
        guard.rows.clear();
        // Batch 156: a pending write belongs to the listing it was opened
        // for.
        guard.pending = None;
    }
    // Batch 156: the selection of the previous listing does not survive a
    // new one.
    ui.set_remote_selected_path("".into());
    // Batch 154: the listing of a connection is shown on the remote page,
    // so the shell switches to it. Without this the click on a row of the
    // hover panel would fill the page in the background and the user would
    // not see anything.
    ui.set_active_page("remote".into());
    ui.set_remote_current_name(connection.name.clone().into());
    ui.set_remote_current_detail(
        remote_detail_text(&connection.host, connection.port, remote_is_netdisk(connection.protocol)).into(),
    );
    ui.set_remote_current_path(path.clone().into());
    ui.set_remote_status("正在连接…".into());
    ui.set_remote_busy(true);
    ui.set_remote_files(slint::ModelRc::new(slint::VecModel::<RemoteFileEntry>::from(
        Vec::<RemoteFileEntry>::new(),
    )));
    ui.set_remote_file_count(0);
    run_remote_listing(
        ui,
        remote_state,
        connection.protocol,
        connection.id.clone(),
        path,
        user_data_dir,
        app_data_dir,
    );
}

/// A row of the remote listing was activated: a folder is listed, a file is
/// reported — the native shell does not preview remote files yet.
fn open_remote_entry(
    ui: &AppShell,
    state: &Arc<Mutex<NavState>>,
    remote_state: &Arc<Mutex<RemotePageState>>,
    path: &str,
) {
    let Some((connection_id, remote_path)) = split_remote_url(path) else {
        push_toast(ui, state, "打开失败", "这个远程路径无法解析。", "error");
        return;
    };
    let is_dir = {
        let guard = remote_state.lock().unwrap();
        guard
            .rows
            .iter()
            .find(|row| row.path == path)
            .map(|row| row.is_dir)
    };
    if is_dir == Some(false) {
        push_toast(ui, state, "暂不支持", "原生外壳还不能预览远程文件。", "info");
        return;
    }
    open_remote_directory(ui, state, remote_state, &connection_id, Some(&remote_path));
}

/// Runs the listing of a remote directory on a background thread: the remote
/// protocols are asynchronous and a slow server must not freeze the window.
fn run_remote_listing(
    ui: &AppShell,
    remote_state: &Arc<Mutex<RemotePageState>>,
    protocol: crate::remote::RemoteProtocol,
    connection_id: String,
    remote_path: String,
    user_data_dir: std::path::PathBuf,
    app_data_dir: std::path::PathBuf,
) {
    let weak = ui.as_weak();
    let remote_state = remote_state.clone();
    std::thread::spawn(move || {
        use crate::remote::RemoteProvider;
        let runtime = match tokio::runtime::Builder::new_multi_thread().enable_all().build() {
            Ok(runtime) => runtime,
            Err(error) => {
                finish_remote_listing(
                    &weak,
                    &remote_state,
                    Err(crate::remote::RemoteError::unknown(format!(
                        "无法启动后台运行时：{error}"
                    ))),
                );
                return;
            }
        };
        let result = runtime.block_on(async {
            let provider =
                crate::remote::provider_with_protocol(protocol, &user_data_dir, &app_data_dir).await;
            provider.read_dir(&connection_id, &remote_path).await
        });
        finish_remote_listing(&weak, &remote_state, result);
    });
}

/// Writes the outcome of a remote listing back into the remote page.
fn finish_remote_listing(
    weak: &slint::Weak<AppShell>,
    remote_state: &Arc<Mutex<RemotePageState>>,
    result: Result<Vec<crate::remote::RemoteEntry>, crate::remote::RemoteError>,
) {
    let weak = weak.clone();
    let remote_state = remote_state.clone();
    let _ = slint::invoke_from_event_loop(move || {
        let Some(app) = weak.upgrade() else {
            return;
        };
        match result {
            Ok(entries) => {
                let listing: Vec<RemoteRow> = entries
                    .iter()
                    .map(|entry| RemoteRow {
                        path: entry.path.clone(),
                        name: entry.name.clone(),
                        is_dir: entry.is_dir,
                    })
                    .collect();
                let rows = remote_file_entries(entries);
                let count = rows.len() as i32;
                app.set_remote_files(slint::ModelRc::new(slint::VecModel::<RemoteFileEntry>::from(rows)));
                app.set_remote_file_count(count);
                app.set_remote_busy(false);
                app.set_remote_status("".into());
                // Batch 156: a connection that is open can be written to.
                app.set_remote_can_write(true);
                // Batch 155: a successful listing clears the error of the
                // previous one, so the card does not keep an old failure.
                app.set_remote_error("".into());
                let mut guard = remote_state.lock().unwrap();
                guard.rows = listing;
            }
            Err(error) => {
                app.set_remote_files(slint::ModelRc::new(slint::VecModel::<RemoteFileEntry>::from(
                    Vec::<RemoteFileEntry>::new(),
                )));
                app.set_remote_file_count(0);
                app.set_remote_busy(false);
                // Batch 156: a listing that could not be read cannot be
                // written to either.
                app.set_remote_can_write(false);
                // Batch 155: the failure is shown in the card of the
                // listing, not as an empty directory.
                let message = rewrite_remote_error_message(&error.message);
                app.set_remote_error(message.clone().into());
                app.set_remote_status(format!("读取远程目录失败：{message}").into());
                let connection_id = {
                    let mut guard = remote_state.lock().unwrap();
                    guard.rows.clear();
                    guard.connection_id.clone()
                };
                // Batch 162: a host key failure opens the dialog; the error
                // stays in the card until the user decides.
                maybe_open_hostkey_dialog(
                    &app,
                    &remote_state,
                    &connection_id,
                    &error,
                    "",
                );
            }
        }
    });
}


// ---------------------------------------------------------------------------
// Batch 155: the connection management of the remote page.
//
// The form and the confirmation live in the window layer, so the Rust side
// only has to read the fields back, write them to the disk and report the
// outcome. The write order is a hard constraint: the encrypted password goes
// to the disk first, the connection table afterwards (the Vue store does the
// same). A table that points at a password that was never written is a broken
// connection whose failure only shows up as an authentication error much
// later; a cipher without its table entry is only an orphan.
// ---------------------------------------------------------------------------

/// The protocols the native form can save. The net disks are not in the list:
/// their credential is a login session, not a password, and they are created
/// by their own login flow.
fn remote_protocol_from_form(value: &str) -> Option<crate::remote::RemoteProtocol> {
    match value {
        "ftp" => Some(crate::remote::RemoteProtocol::Ftp),
        "ftps_explicit" => Some(crate::remote::RemoteProtocol::FtpsExplicit),
        "ftps_implicit" => Some(crate::remote::RemoteProtocol::FtpsImplicit),
        "sftp" => Some(crate::remote::RemoteProtocol::Sftp),
        _ => None,
    }
}

/// The values of the form of a remote connection, read back from the shell
/// when the user presses "保存".
struct RemoteFormInput {
    edit_id: String,
    name: String,
    protocol: String,
    host: String,
    port: String,
    username: String,
    password: String,
    initial_path: String,
    local_path: String,
    // Batch 166: ticked in the edit form to drop the stored password.
    clear_password: bool,
}

/// The shared crate tells the user to save the password again "on the settings
/// page". The native shell has no such page for remote connections: the form
/// lives on the remote page. The rewrite happens here, in the native layer, so
/// the Vue shell keeps its own wording.
fn rewrite_remote_error_message(message: &str) -> String {
    message
        .replace(
            "请到设置页重新保存一次密码。",
            "请到「远程位置」页的连接表单里重新保存一次密码。",
        )
        .replace(
            "请到设置页重新填写密码。",
            "请到「远程位置」页的连接表单里重新填写密码。",
        )
}

// ---------------------------------------------------------------------------
// Batch 156: the write operations on the listing of the remote page.
//
// The three operations (create a directory / rename an entry / delete an
// entry) go through the same provider API that the Vue shell uses:
// `make_dir`, `rename_path` and `remove_path`. Two rules of that API are
// load bearing here:
//
// - `rename_path` takes the **name**, not a path: the target is derived
//   from the parent of the source, so a rename can never turn into a move.
// - `remove_path` has **no recursive mode**: a directory that still has
//   entries in it is refused by the server, and the refusal is reported as
//   it is — deleting half of a directory is the worst outcome.
//
// Every operation runs on a background thread (the protocols are
// asynchronous) and the listing is loaded again when it succeeds, so the
// change is visible without the user hunting for the refresh button.
// ---------------------------------------------------------------------------

/// What the native shell asks the provider to do.
#[derive(Clone)]
enum RemoteWriteAction {
    /// Create a directory (the path is the full path of the new directory).
    MakeDir { remote_path: String },
    /// Rename an entry in place.
    Rename { from_path: String, new_name: String },
    /// Delete a file, or a directory **together with everything in it**.
    ///
    /// Batch 168: the providers still refuse a non-empty directory; the
    /// recursion lives in `remote::remove_tree` and the outcome carries its
    /// report back to the toast.
    Remove { remote_path: String, is_dir: bool },
}

/// What the background thread brings back from a write operation.
///
/// A directory deletion is the only write that can end **half done**: some
/// entries went away and some did not. The report of `remote::remove_tree`
/// is carried back whole so the shell can report both numbers instead of
/// turning a partial deletion into a plain "deleted" or a plain "failed".
enum RemoteWriteOutcome {
    /// A plain write that either worked or did not (file delete, mkdir, rename).
    Done,
    /// A recursive directory deletion with its full report.
    Removed(crate::remote::RemoteRemoveReport),
}

/// The one-line summary of a directory deletion that removed everything.
fn removal_success_message(report: &crate::remote::RemoteRemoveReport) -> String {
    format!("已删除 {} 项。", report.removed)
}

/// Maps the failures of a partial recursive removal onto the rows of the
/// failures dialog (batch 170). The order of the report is kept: the dialog
/// lists the entries in the order the removal met them, and both the path and
/// the reason are passed through verbatim.
fn removal_failure_rows(
    report: &crate::remote::RemoteRemoveReport,
) -> Vec<RemoteRemoveFailureItem> {
    report
        .failures
        .iter()
        .map(|failure| RemoteRemoveFailureItem {
            path: failure.path.clone().into(),
            message: failure.message.clone().into(),
        })
        .collect()
}

/// The one-line summary of a directory deletion that left entries behind.
///
/// The counts come first (so "partly deleted" can never be mistaken for
/// "deleted"), then the first entry that could not be removed and why.
/// The whole list goes to stderr; the toast shows one line.
fn removal_partial_message(report: &crate::remote::RemoteRemoveReport) -> String {
    match report.first_failure() {
        Some(failure) => format!(
            "已删除 {} 项，{} 项没删掉。第一项：{}（{}）",
            report.removed,
            report.failures.len(),
            failure.path,
            failure.message
        ),
        None => removal_success_message(report),
    }
}

impl RemoteWriteAction {
    /// The title of the toast that reports the outcome.
    fn title(&self) -> &'static str {
        match self {
            RemoteWriteAction::MakeDir { .. } => "新建目录",
            RemoteWriteAction::Rename { .. } => "重命名",
            RemoteWriteAction::Remove { .. } => "删除",
        }
    }

    /// The message of the toast that reports a success.
    fn success_message(&self) -> String {
        match self {
            RemoteWriteAction::MakeDir { .. } => "目录已创建。".to_string(),
            RemoteWriteAction::Rename { new_name, .. } => {
                format!("已重命名为「{new_name}」。")
            }
            RemoteWriteAction::Remove { .. } => "条目已删除。".to_string(),
        }
    }
}

/// A write operation with everything the background thread needs.
struct RemoteWriteRequest {
    connection_id: String,
    /// The directory that is listed again after the operation.
    reload_path: String,
    action: RemoteWriteAction,
}

/// The row of the listing that is selected, if it is still in the listing.
fn remote_selected_row(
    remote_state: &Arc<Mutex<RemotePageState>>,
    path: &str,
) -> Option<RemoteRow> {
    let guard = remote_state.lock().unwrap();
    guard.rows.iter().find(|row| row.path == path).cloned()
}

/// The protocol of a saved connection, read from the connection table.
fn remote_connection_protocol(connection_id: &str) -> Option<crate::remote::RemoteProtocol> {
    let user_data_dir = user_data_directory()?;
    let connections = crate::remote::load_connections(&user_data_dir).ok()?;
    connections
        .iter()
        .find(|item| item.id == connection_id)
        .map(|item| item.protocol)
}

// ---------------------------------------------------------------------------
// Batch 162: the host key trust wiring.
//
// The backend has three structured errors (HostKeyUnknown / HostKeyChanged)
// carrying the fingerprint and the expected fingerprint. The shell turns
// them into a dialog instead of a plain error toast. The trust kind comes
// from the protocol of the saved connection (SFTP -> ssh, FTPS -> x509);
// when the protocol is unknown, only the fixed X.509 key type is accepted
// as a fallback, never guessing SSH from a key_type that is also used by
// certificate algorithms.
// ---------------------------------------------------------------------------

/// The trust kind that a saved protocol uses for its host key check.
fn trust_kind_for_protocol(
    protocol: crate::remote::RemoteProtocol,
) -> Option<crate::remote::TrustKind> {
    use crate::remote::{RemoteProtocol, TrustKind};
    match protocol {
        RemoteProtocol::Sftp => Some(TrustKind::Ssh),
        RemoteProtocol::FtpsExplicit | RemoteProtocol::FtpsImplicit => Some(TrustKind::X509),
        _ => None,
    }
}

/// The host, port and protocol of a saved connection, read from the table.
fn remote_connection_target(
    connection_id: &str,
) -> Option<(String, u16, crate::remote::RemoteProtocol)> {
    let user_data_dir = user_data_directory()?;
    let connections = crate::remote::load_connections(&user_data_dir).ok()?;
    connections
        .iter()
        .find(|item| item.id == connection_id)
        .map(|item| (item.host.clone(), item.port, item.protocol))
}

/// Opens the host key dialog when `error` is a host key failure.
fn maybe_open_hostkey_dialog(
    app: &AppShell,
    remote_state: &Arc<Mutex<RemotePageState>>,
    connection_id: &str,
    error: &crate::remote::RemoteError,
    fallback_path: &str,
) -> bool {
    use crate::remote::{RemoteErrorKind, TrustKind};
    let changed = match error.kind {
        RemoteErrorKind::HostKeyUnknown => false,
        RemoteErrorKind::HostKeyChanged => true,
        _ => return false,
    };
    let Some(fingerprint) = error
        .fingerprint
        .clone()
        .filter(|value| !value.trim().is_empty())
    else {
        return false;
    };
    let key_type = error.key_type.clone().unwrap_or_default();
    let Some((host, port, protocol)) = remote_connection_target(connection_id) else {
        return false;
    };
    let kind = match trust_kind_for_protocol(protocol) {
        Some(kind) => kind,
        // Only X.509 has a fixed key type, so it is the only safe fallback.
        None if key_type == "X509" => TrustKind::X509,
        None => return false,
    };
    if host.trim().is_empty() {
        return false;
    }
    let path = {
        let guard = remote_state.lock().unwrap();
        if guard.path.trim().is_empty() {
            fallback_path.to_string()
        } else {
            guard.path.clone()
        }
    };
    app.set_remote_hostkey_changed(changed);
    app.set_remote_hostkey_host(host.clone().into());
    app.set_remote_hostkey_port(port.to_string().into());
    app.set_remote_hostkey_fingerprint(fingerprint.clone().into());
    app.set_remote_hostkey_expected(
        error
            .expected_fingerprint
            .clone()
            .unwrap_or_default()
            .into(),
    );
    app.set_remote_hostkey_key_type(key_type.clone().into());
    app.set_remote_hostkey_kind(kind.as_str().into());
    app.set_remote_hostkey_message(error.message.clone().into());
    app.set_remote_hostkey_open(true);
    remote_state.lock().unwrap().pending_hostkey = Some(PendingHostKey {
        connection_id: connection_id.to_string(),
        path,
        host,
        port,
        fingerprint,
        key_type,
        kind,
        changed,
    });
    true
}

/// Clears the host key dialog and the pending record.
fn clear_hostkey_dialog(app: &AppShell, remote_state: &Arc<Mutex<RemotePageState>>) {
    remote_state.lock().unwrap().pending_hostkey = None;
    app.set_remote_hostkey_open(false);
    app.set_remote_hostkey_changed(false);
    app.set_remote_hostkey_host("".into());
    app.set_remote_hostkey_port("".into());
    app.set_remote_hostkey_fingerprint("".into());
    app.set_remote_hostkey_expected("".into());
    app.set_remote_hostkey_key_type("".into());
    app.set_remote_hostkey_kind("".into());
    app.set_remote_hostkey_message("".into());
}

/// Formats the "first trusted at" time of a known host record.
fn format_known_host_time(seconds: u64) -> String {
    match std::time::UNIX_EPOCH.checked_add(std::time::Duration::from_secs(seconds)) {
        Some(time) => format_local_time(time),
        None => String::new(),
    }
}

/// Reads remote-known-hosts.json and fills the trusted hosts card.
fn refresh_known_hosts(app: &AppShell) {
    let rows = match app_data_base_directory() {
        Some(app_data_dir) => match crate::remote::load_known_hosts(&app_data_dir) {
            Ok(entries) => entries
                .into_iter()
                .map(|entry| KnownHostRow {
                    host: entry.host.into(),
                    port: entry.port as i32,
                    fingerprint: entry.fingerprint.into(),
                    key_type: entry.key_type.into(),
                    added_at: format_known_host_time(entry.added_at).into(),
                    kind: entry.kind.as_str().into(),
                })
                .collect::<Vec<KnownHostRow>>(),
            Err(_) => Vec::new(),
        },
        None => Vec::new(),
    };
    let count = rows.len() as i32;
    app.set_known_hosts(slint::ModelRc::new(slint::VecModel::<KnownHostRow>::from(rows)));
    app.set_known_host_count(count);
}

/// Batch 188: the extension registry (`user-extensions.json`) lives in the
/// user data directory; the unpacked extensions sit in the `extensions` folder
/// next to the user data directory.
fn extensions_registry_file_path() -> Option<std::path::PathBuf> {
    let directory = user_data_directory()?;
    let file_name = crate::user_storage_files_config::user_storage_files_config()
        .file_names
        .extensions
        .as_str();
    Some(directory.join(file_name))
}

fn extensions_directory() -> Option<std::path::PathBuf> {
    app_data_base_directory().map(|base| base.join("extensions"))
}

/// Batch 188: turns the `installedExtensions` object of the extension registry
/// into the rows of the "拓展功能" card. The manifest name wins over the id; an
/// entry whose manifest has no version still gets a row ("unknown"). The rows
/// are sorted by name so the list stays stable between refreshes.
fn extension_rows_from_registry(text: &str) -> Vec<ExtensionRow> {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(text) else {
        return Vec::new();
    };
    let Some(installed) = value.get("installedExtensions").and_then(|v| v.as_object()) else {
        return Vec::new();
    };
    let mut rows = installed
        .iter()
        .map(|(id, entry)| {
            let manifest = entry.get("manifest").and_then(|v| v.as_object());
            let name = manifest
                .and_then(|m| m.get("name"))
                .and_then(|v| v.as_str())
                .filter(|value| !value.trim().is_empty())
                .unwrap_or(id.as_str())
                .to_string();
            let version = manifest
                .and_then(|m| m.get("version"))
                .and_then(|v| v.as_str())
                .unwrap_or("unknown")
                .to_string();
            let detail = manifest
                .and_then(|m| m.get("description"))
                .and_then(|v| v.as_str())
                .or_else(|| entry.get("localSourcePath").and_then(|v| v.as_str()))
                .unwrap_or("")
                .to_string();
            let enabled = entry
                .get("enabled")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            ExtensionRow {
                id: id.clone().into(),
                name: name.into(),
                version: version.into(),
                detail: detail.into(),
                enabled,
            }
        })
        .collect::<Vec<ExtensionRow>>();
    rows.sort_by(|left, right| {
        left.name
            .to_lowercase()
            .cmp(&right.name.to_lowercase())
            .then_with(|| left.id.cmp(&right.id))
    });
    rows
}

/// Batch 192: the read only detail of one installed extension, assembled from
/// the same registry the "拓展功能" card lists. The native shell has no
/// extension runtime and never writes user-extensions.json, so the page only
/// formats the manifest metadata into one scrollable body of text.
struct ExtensionDetail {
    id: String,
    name: String,
    version: String,
    enabled: bool,
    body: String,
}

fn extension_manifest_field<'a>(
    manifest: Option<&'a serde_json::Map<String, serde_json::Value>>,
    key: &str,
) -> Option<&'a serde_json::Value> {
    manifest.and_then(|m| m.get(key))
}

fn extension_manifest_list(value: Option<&serde_json::Value>) -> Vec<String> {
    value
        .and_then(|v| v.as_array())
        .map(|items| {
            items
                .iter()
                .filter_map(|item| match item {
                    serde_json::Value::String(text) => {
                        let trimmed = text.trim();
                        if trimmed.is_empty() {
                            None
                        } else {
                            Some(trimmed.to_string())
                        }
                    }
                    _ => None,
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default()
}

fn extension_detail_from_registry(text: &str, id: &str) -> Option<ExtensionDetail> {
    let value = serde_json::from_str::<serde_json::Value>(text).ok()?;
    let entry = value.get("installedExtensions")?.get(id)?;
    let manifest = entry.get("manifest").and_then(|v| v.as_object());
    let name = extension_manifest_field(manifest, "name")
        .and_then(|v| v.as_str())
        .map(|value| value.trim())
        .filter(|value| !value.is_empty())
        .unwrap_or(id)
        .to_string();
    let version = extension_manifest_field(manifest, "version")
        .and_then(|v| v.as_str())
        .unwrap_or("unknown")
        .to_string();
    let enabled = entry
        .get("enabled")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let description = extension_manifest_field(manifest, "description")
        .and_then(|v| v.as_str())
        .map(|v| v.trim())
        .filter(|v| !v.is_empty())
        .unwrap_or("未提供描述")
        .to_string();
    let publisher = extension_manifest_field(manifest, "publisher")
        .and_then(|v| match v {
            serde_json::Value::String(text) => {
                Some(text.trim().to_string()).filter(|v| !v.is_empty())
            }
            serde_json::Value::Object(map) => map
                .get("name")
                .and_then(|v| v.as_str())
                .map(|v| v.trim().to_string())
                .filter(|v| !v.is_empty()),
            _ => None,
        })
        .unwrap_or_else(|| "未提供".to_string());
    let license = extension_manifest_field(manifest, "license")
        .and_then(|v| v.as_str())
        .map(|v| v.trim())
        .filter(|v| !v.is_empty())
        .unwrap_or("未提供")
        .to_string();
    let categories = extension_manifest_list(extension_manifest_field(manifest, "categories"));
    let categories = if categories.is_empty() {
        "未声明".to_string()
    } else {
        categories.join("、")
    };
    let permissions = extension_manifest_list(extension_manifest_field(manifest, "permissions"));
    let permissions = if permissions.is_empty() {
        "未声明".to_string()
    } else {
        permissions.join("、")
    };
    let activation_events =
        extension_manifest_list(extension_manifest_field(manifest, "activationEvents"));
    let activation_events = if activation_events.is_empty() {
        "未声明".to_string()
    } else {
        activation_events.join("、")
    };
    let commands = extension_manifest_field(manifest, "contributes")
        .and_then(|v| v.get("commands"))
        .and_then(|v| v.as_array())
        .map(|items| {
            items
                .iter()
                .filter_map(|item| {
                    let title = item
                        .get("title")
                        .and_then(|v| v.as_str())
                        .map(|v| v.trim())
                        .filter(|v| !v.is_empty());
                    let command_id = item
                        .get("id")
                        .and_then(|v| v.as_str())
                        .map(|v| v.trim())
                        .filter(|v| !v.is_empty());
                    match (title, command_id) {
                        (Some(title), _) => Some(title.to_string()),
                        (None, Some(command_id)) => Some(command_id.to_string()),
                        _ => None,
                    }
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let commands = if commands.is_empty() {
        "未声明".to_string()
    } else {
        format!("共 {} 条 — {}", commands.len(), commands.join("、"))
    };
    let repository = extension_manifest_field(manifest, "repository")
        .and_then(|v| match v {
            serde_json::Value::String(text) => {
                Some(text.trim().to_string()).filter(|v| !v.is_empty())
            }
            serde_json::Value::Object(map) => map
                .get("url")
                .and_then(|v| v.as_str())
                .map(|v| v.trim().to_string())
                .filter(|v| !v.is_empty()),
            _ => None,
        })
        .unwrap_or_else(|| "未提供".to_string());
    let local_source = entry
        .get("localSourcePath")
        .and_then(|v| v.as_str())
        .map(|v| v.trim())
        .filter(|v| !v.is_empty())
        .unwrap_or("无（非本地安装）")
        .to_string();
    let installed_at = entry
        .get("installedAt")
        .and_then(|v| v.as_u64())
        .map(format_remote_time)
        .unwrap_or_else(|| "未知".to_string());
    let auto_update = if entry.get("autoUpdate").and_then(|v| v.as_bool()) == Some(true) {
        "开启"
    } else {
        "关闭"
    };
    let body = format!(
        "描述\n{}\n\n发布者\n{}\n\n许可证\n{}\n\n分类\n{}\n\n权限\n{}\n\n激活事件\n{}\n\n贡献命令\n{}\n\n仓库\n{}\n\n本地来源\n{}\n\n安装时间\n{}\n\n自动更新\n{}",
        description,
        publisher,
        license,
        categories,
        permissions,
        activation_events,
        commands,
        repository,
        local_source,
        installed_at,
        auto_update
    );
    Some(ExtensionDetail {
        id: id.to_string(),
        name,
        version,
        enabled,
        body,
    })
}

/// Batch 192: opens the read only detail page of one installed extension. A
/// registry that cannot be read or an id that is not installed keeps the
/// current page and tells the user why.
fn show_extension_page(app: &AppShell, state: &Arc<Mutex<NavState>>, id: &str) {
    let text = extensions_registry_file_path()
        .and_then(|path| std::fs::read_to_string(&path).ok());
    let Some(text) = text else {
        push_toast(app, state, "打开失败", "读不到扩展注册表", "error");
        return;
    };
    let Some(detail) = extension_detail_from_registry(&text, id) else {
        push_toast(
            app,
            state,
            "找不到扩展",
            &format!("扩展 {id} 不在已安装列表里"),
            "error",
        );
        return;
    };
    app.set_extension_id(detail.id.into());
    app.set_extension_name(detail.name.into());
    app.set_extension_version(detail.version.into());
    app.set_extension_enabled(detail.enabled);
    app.set_extension_body(detail.body.into());
    app.set_active_page("extension".into());
}

/// Batch 188: refreshes the "拓展功能" card from the extension registry.
fn refresh_extensions(app: &AppShell) {
    let rows = match extensions_registry_file_path() {
        Some(path) => std::fs::read_to_string(&path)
            .map(|text| extension_rows_from_registry(&text))
            .unwrap_or_default(),
        None => Vec::new(),
    };
    let count = rows.len() as i32;
    app.set_extension_rows(slint::ModelRc::new(slint::VecModel::<ExtensionRow>::from(rows)));
    app.set_extension_count(count);
    let label = extensions_directory()
        .map(|dir| dir.display().to_string())
        .unwrap_or_default();
    app.set_extensions_dir_label(slint::SharedString::from(label));
}

/// Batch 188: the read-only status of the "实验性" card. The native shell starts
/// before the Tauri app exists, so the default file manager is detected with
/// the handle-free probe and the MCP mode is read from the access file the
/// main UI saves (`mcp-access.json`). The native shell never starts the MCP
/// server; the card only mirrors what the main UI would use.
fn refresh_experimental_status(app: &AppShell) {
    #[cfg(windows)]
    let available = crate::default_file_manager::default_file_manager_available();
    #[cfg(not(windows))]
    let available = false;
    #[cfg(windows)]
    let active = crate::default_file_manager::is_current_default_file_manager().unwrap_or(false);
    #[cfg(not(windows))]
    let active = false;
    let mcp_mode = app_data_base_directory()
        .map(|base| crate::mcp::auth::load_mode_in(&base))
        .unwrap_or_default();
    let label = match mcp_mode.as_str() {
        "readOnly" => "只读",
        "writable" => "可写",
        "askEachTime" => "每次审批",
        _ => "关闭",
    };
    app.set_default_file_manager_available(available);
    app.set_default_file_manager_active(active);
    app.set_mcp_mode_label(label.into());
}

/// Batch 188: the "打开扩展目录" button of the extensions card jumps to the
/// navigator page at the extensions folder, like the about card does for the
/// user data directory.
fn open_extensions_directory(app: &AppShell, state: &Arc<Mutex<NavState>>) {
    let Some(dir) = extensions_directory() else {
        push_toast(app, state, "打开失败", "无法解析扩展目录", "error");
        return;
    };
    if !dir.is_dir() {
        push_toast(app, state, "打开失败", "扩展目录不存在", "error");
        return;
    }
    app.set_active_page("navigator".into());
    navigate_to(app, state, &dir);
    push_toast(
        app,
        state,
        "已打开扩展目录",
        &dir.display().to_string(),
        "success",
    );
}

/// The user trusted an unknown host key: write the record, refresh the
/// settings list and retry the listing that failed.
fn confirm_remote_hostkey(
    app: &AppShell,
    state: &Arc<Mutex<NavState>>,
    remote_state: &Arc<Mutex<RemotePageState>>,
) {
    let pending = {
        let guard = remote_state.lock().unwrap();
        guard.pending_hostkey.clone()
    };
    let Some(pending) = pending else {
        clear_hostkey_dialog(app, remote_state);
        return;
    };
    // A changed key is never trusted from this dialog: the old record has to
    // be deleted first, so the new key is seen as a first-time one.
    if pending.changed {
        clear_hostkey_dialog(app, remote_state);
        return;
    }
    let Some(app_data_dir) = app_data_base_directory() else {
        push_toast(app, state, "信任失败", "找不到应用数据目录。", "error");
        return;
    };
    if pending.host.trim().is_empty() {
        push_toast(app, state, "信任失败", "不能信任一个没有地址的主机", "error");
        return;
    }
    if !crate::remote::fingerprint_matches_kind(&pending.fingerprint, pending.kind) {
        push_toast(
            app,
            state,
            "信任失败",
            crate::remote::fingerprint_shape_hint(pending.kind),
            "error",
        );
        return;
    }
    let entry = crate::remote::KnownHostEntry {
        host: pending.host.clone(),
        port: pending.port,
        fingerprint: pending.fingerprint.clone(),
        key_type: pending.key_type.clone(),
        added_at: 0,
        kind: pending.kind,
    };
    if let Err(error) = crate::remote::trust_host_key(&app_data_dir, entry) {
        push_toast(app, state, "信任失败", &error.message, "error");
        return;
    }
    clear_hostkey_dialog(app, remote_state);
    refresh_known_hosts(app);
    push_toast(
        app,
        state,
        "已信任主机",
        &format!("已信任 {}:{}，正在重新连接。", pending.host, pending.port),
        "success",
    );
    open_remote_directory(
        app,
        state,
        remote_state,
        &pending.connection_id,
        Some(pending.path.as_str()),
    );
}

/// The user forgot one trusted host key: delete only that (host, port, kind)
/// row and report which of the three outcomes happened.
fn forget_known_host(
    app: &AppShell,
    state: &Arc<Mutex<NavState>>,
    host: &str,
    port: i32,
    kind: &str,
) {
    use crate::remote::TrustKind;
    let kind = match kind {
        "ssh" => TrustKind::Ssh,
        "x509" => TrustKind::X509,
        other => {
            push_toast(
                app,
                state,
                "删除失败",
                &format!("不认识的信任类型：{other}"),
                "error",
            );
            return;
        }
    };
    let Ok(port) = u16::try_from(port) else {
        push_toast(app, state, "删除失败", "端口超出了有效范围。", "error");
        return;
    };
    let Some(app_data_dir) = app_data_base_directory() else {
        push_toast(app, state, "删除失败", "找不到应用数据目录。", "error");
        return;
    };
    match crate::remote::forget_host_key(&app_data_dir, host, port, kind) {
        Ok(true) => {
            refresh_known_hosts(app);
            push_toast(
                app,
                state,
                "已删除信任记录",
                &format!("已删除 {}:{port} 的信任记录。", host),
                "success",
            );
        }
        Ok(false) => {
            refresh_known_hosts(app);
            push_toast(
                app,
                state,
                "没有删除",
                "那条记录本来就不存在。",
                "warning",
            );
        }
        Err(error) => {
            push_toast(app, state, "删除失败", &error.message, "error");
        }
    }
}

/// Runs a write operation on the remote listing: the providers are
/// asynchronous, so the request goes to a background thread.
fn run_remote_write(
    ui: &AppShell,
    state: &Arc<Mutex<NavState>>,
    remote_state: &Arc<Mutex<RemotePageState>>,
    request: RemoteWriteRequest,
    protocol: crate::remote::RemoteProtocol,
    user_data_dir: std::path::PathBuf,
    app_data_dir: std::path::PathBuf,
) {
    let weak = ui.as_weak();
    let state = state.clone();
    let remote_state = remote_state.clone();
    std::thread::spawn(move || {
        use crate::remote::RemoteProvider;
        let runtime = match tokio::runtime::Builder::new_multi_thread().enable_all().build() {
            Ok(runtime) => runtime,
            Err(error) => {
                finish_remote_write(
                    &weak,
                    &state,
                    &remote_state,
                    request,
                    Err(crate::remote::RemoteError::unknown(format!(
                        "无法启动后台运行时：{error}"
                    ))),
                );
                return;
            }
        };
        let result = runtime.block_on(async {
            let provider =
                crate::remote::provider_with_protocol(protocol, &user_data_dir, &app_data_dir).await;
            match &request.action {
                RemoteWriteAction::MakeDir { remote_path } => provider
                    .make_dir(&request.connection_id, remote_path)
                    .await
                    .map(|()| RemoteWriteOutcome::Done),
                RemoteWriteAction::Rename { from_path, new_name } => provider
                    .rename_path(&request.connection_id, from_path, new_name)
                    .await
                    .map(|()| RemoteWriteOutcome::Done),
                // Batch 168: a directory is removed bottom-up by
                // `remote::remove_tree` (the providers still refuse a
                // non-empty directory), and the report is kept whole.
                RemoteWriteAction::Remove {
                    remote_path,
                    is_dir: true,
                } => {
                    let report = crate::remote::remove_tree(
                        provider.as_ref(),
                        &request.connection_id,
                        remote_path,
                    )
                    .await;
                    Ok(RemoteWriteOutcome::Removed(report))
                }
                RemoteWriteAction::Remove {
                    remote_path,
                    is_dir: false,
                } => provider
                    .remove_path(&request.connection_id, remote_path, false)
                    .await
                    .map(|()| RemoteWriteOutcome::Done),
            }
        });
        finish_remote_write(
            &weak,
            &state,
            &remote_state,
            request,
            result,
        );
    });
}

/// Batch 176: a removal that finishes while the failure dialog is already
/// open must add to the list instead of replacing it. Two overlapping
/// deletions run on separate threads (batch 168), so the second report used
/// to drop the failures the user was still reading, and its removed counter.
fn merge_removal_failures(
    dialog_open: bool,
    existing: Vec<(String, String)>,
    existing_removed: i32,
    report: &crate::remote::RemoteRemoveReport,
) -> (Vec<(String, String)>, i32) {
    let fresh: Vec<(String, String)> = report
        .failures
        .iter()
        .map(|failure| (failure.path.clone(), failure.message.clone()))
        .collect();
    if dialog_open {
        let mut rows = existing;
        rows.extend(fresh);
        (rows, existing_removed.saturating_add(report.removed as i32))
    } else {
        (fresh, report.removed as i32)
    }
}

/// Writes the outcome of a write operation back into the remote page.
fn finish_remote_write(
    weak: &slint::Weak<AppShell>,
    state: &Arc<Mutex<NavState>>,
    remote_state: &Arc<Mutex<RemotePageState>>,
    request: RemoteWriteRequest,
    result: Result<RemoteWriteOutcome, crate::remote::RemoteError>,
) {
    let weak = weak.clone();
    let state = state.clone();
    let remote_state = remote_state.clone();
    let _ = slint::invoke_from_event_loop(move || {
        let Some(app) = weak.upgrade() else {
            return;
        };
        match result {
            Ok(RemoteWriteOutcome::Removed(report)) => {
                // Batch 168: a directory deletion reports what really
                // happened. A partial deletion is a warning, never a success:
                // the user has to know that something is still there.
                if report.is_complete() {
                    let message = removal_success_message(&report);
                    push_toast(&app, &state, request.action.title(), &message, "success");
                } else {
                    for failure in &report.failures {
                        eprintln!(
                            "[native-ui] remote removal left behind: {} — {}",
                            failure.path, failure.message
                        );
                    }
                    let message = removal_partial_message(&report);
                    let title = format!("{}部分失败", request.action.title());
                    push_toast(&app, &state, &title, &message, "warning");
                    // Batch 170: the toast only names the first entry, so the
                    // full list is handed to the scrollable dialog as well.
                    // Batch 176: a second deletion can finish while this
                    // dialog is already open; merge its failures in instead of
                    // replacing the list the user is still reading.
                    use slint::Model as _;
                    let model = app.get_remote_remove_failures();
                    let mut existing = Vec::new();
                    for index in 0..model.row_count() {
                        if let Some(item) = model.row_data(index) {
                            existing.push((item.path.to_string(), item.message.to_string()));
                        }
                    }
                    let (rows, removed) = merge_removal_failures(
                        app.get_remote_remove_failures_open(),
                        existing,
                        app.get_remote_remove_failures_removed(),
                        &report,
                    );
                    let rows: Vec<RemoteRemoveFailureItem> = rows
                        .into_iter()
                        .map(|(path, message)| RemoteRemoveFailureItem {
                            path: path.into(),
                            message: message.into(),
                        })
                        .collect();
                    app.set_remote_remove_failures(slint::ModelRc::new(
                        slint::VecModel::<RemoteRemoveFailureItem>::from(rows),
                    ));
                    app.set_remote_remove_failures_removed(removed);
                    app.set_remote_remove_failures_open(true);
                }
                // The listing is loaded again, so whatever is left shows up.
                open_remote_directory(
                    &app,
                    &state,
                    &remote_state,
                    &request.connection_id,
                    Some(request.reload_path.as_str()),
                );
            }
            Ok(RemoteWriteOutcome::Done) => {
                push_toast(
                    &app,
                    &state,
                    request.action.title(),
                    &request.action.success_message(),
                    "success",
                );
                // The listing is loaded again, so the change is visible.
                open_remote_directory(
                    &app,
                    &state,
                    &remote_state,
                    &request.connection_id,
                    Some(request.reload_path.as_str()),
                );
            }
            Err(error) => {
                let title = format!("{}失败", request.action.title());
                let message = rewrite_remote_error_message(&error.message);
                push_toast(&app, &state, &title, &message, "error");
                // Batch 162: a host key failure opens the dialog.
                maybe_open_hostkey_dialog(
                    &app,
                    &remote_state,
                    &request.connection_id,
                    &error,
                    &request.reload_path,
                );
            }
        }
    });
}

// ---------------------------------------------------------------------------
// Batch 157: the transfer operations of the remote page (upload / download).
//
// The two transfers reuse the orchestration of `remote::transfer`
// (`upload_many` / `download_many`): the recursion, the "do not overwrite"
// rule and the counters live there and are shared with the Vue build, so
// there is exactly one implementation of "what does an upload do".
//
// Batch 158 adds the two controls that batch 157 left out:
//
// - **Cancel.** The transfer receives a `TransferCancel` token; the "取消"
//   button (or cancelling the conflict dialog) sets it. The orchestration
//   stops at the next checkpoint; FTP / FTPS / SFTP also stop between
//   chunks of a file and the half written remote file is deleted.
// - **Overwrite conflict dialog.** When the target already has an entry
//   with the same name the transfer thread asks the UI through a
//   `ConflictResolver`: the dialog offers 跳过 / 覆盖 / 全部覆盖 and the
//   outcome is recorded as `skipped(user_skipped)` when the user skips.
//
// The transfer runs on a background thread (the protocols are
// asynchronous) and reports its progress through the same event loop hop
// the write operations use.
// ---------------------------------------------------------------------------

/// Which way a transfer goes.
#[derive(Clone, Copy, PartialEq, Eq)]
enum RemoteTransferDirection {
    /// Local files → the remote directory that is listed.
    Upload,
    /// The selected remote entry → a local directory.
    Download,
}

impl RemoteTransferDirection {
    /// The title of the toast that reports the outcome.
    fn title(&self) -> &'static str {
        match self {
            RemoteTransferDirection::Upload => "上传",
            RemoteTransferDirection::Download => "下载",
        }
    }
}

/// A transfer with everything the background thread needs.
struct RemoteTransferRequest {
    direction: RemoteTransferDirection,
    connection_id: String,
    /// The remote directory that is listed again after an upload.
    remote_dir: String,
    /// The remote path that is downloaded ("" for an upload).
    remote_path: String,
    /// The local paths of an upload (empty for a download).
    local_paths: Vec<std::path::PathBuf>,
    /// The local target directory of a download (empty for an upload).
    local_dir: std::path::PathBuf,
}

/// The line that the remote page shows while a transfer runs.
fn format_transfer_progress(
    direction: RemoteTransferDirection,
    progress: &crate::remote::TransferProgress,
) -> String {
    let files = if progress.files_total > 0 {
        format!("{}/{} 个文件", progress.files_done, progress.files_total)
    } else {
        format!("{} 个文件", progress.files_done)
    };
    let bytes = format!(
        "{} / {}",
        format_size(progress.bytes_done),
        format_size(progress.bytes_total)
    );

    let mut text = format!("{}中 · {files} · {bytes}", direction.title());
    if !progress.current_path.is_empty() {
        text.push_str(" · ");
        text.push_str(&progress.current_path);
    }

    text
}

/// The toast that reports the outcome of a transfer.
fn format_transfer_report(
    direction: RemoteTransferDirection,
    report: &crate::remote::RemoteTransferReport,
) -> (String, String) {
    let title = if report.cancelled {
        format!("已取消{}", direction.title())
    } else {
        format!("{}完成", direction.title())
    };
    let mut message = format!(
        "已传输 {} 个文件（{}）",
        report.transferred_files,
        format_size(report.total_bytes)
    );
    if report.transferred_dirs > 0 {
        message.push_str(&format!("，新建 {} 个目录", report.transferred_dirs));
    }
    if !report.skipped.is_empty() {
        let all_already = report
            .skipped
            .iter()
            .all(|skip| skip.reason == crate::remote::RemoteTransferSkipReason::AlreadyExists);
        let why = if all_already {
            "同名文件已存在"
        } else {
            "同名文件已存在或你选择了跳过"
        };
        message.push_str(&format!("，跳过 {} 项（{why}）", report.skipped.len()));
    }
    if !report.failures.is_empty() {
        message.push_str(&format!("，失败 {} 项", report.failures.len()));
        if let Some(first) = report.failures.first() {
            message.push_str(&format!("：{} {}", first.path, first.message));
        }
    }
    if report.cancelled {
        message.push_str("，已取消");
    }

    (title, message)
}

/// Opens the file picker on a background thread and hands the result to
/// the continuation on the event loop.
///
/// The picker owns a modal message loop, so it must not run on the
/// thread of the Slint event loop — otherwise the whole window freezes
/// behind the dialog.
fn pick_paths_in_background(
    ui: &AppShell,
    state: &Arc<Mutex<NavState>>,
    folders: bool,
    failure_title: &'static str,
    on_picked: impl Fn(&AppShell, Vec<std::path::PathBuf>) + Send + 'static,
) {
    let owner = app_window_handle();
    let weak = ui.as_weak();
    let state = state.clone();
    std::thread::spawn(move || {
        let picked = if folders {
            file_picker::pick_folder(owner)
        } else {
            file_picker::pick_files(owner)
        };
        let _ = slint::invoke_from_event_loop(move || {
            let Some(app) = weak.upgrade() else {
                return;
            };
            match picked {
                Ok(file_picker::PickResult::Picked(paths)) => on_picked(&app, paths),
                Ok(file_picker::PickResult::Cancelled) => {
                    // The user closed the dialog: nothing happened, and
                    // nothing is reported. Batch 158: the "choosing…" state
                    // must be cleared here, otherwise the page stays stuck
                    // in "transfer running" with the action buttons hidden.
                    app.set_remote_progress_text("".into());
                    app.set_remote_transfer_running(false);
                }
                Err(message) => {
                    app.set_remote_progress_text("".into());
                    app.set_remote_transfer_running(false);
                    push_toast(&app, &state, failure_title, &message, "error");
                }
            }
        });
    });
}

/// The conflict resolver of the native shell (batch 158).
///
/// It is called **on the transfer thread**: it posts the conflict to the
/// event loop (which opens the dialog), then blocks on a channel until one
/// of the dialog callbacks answers. The event loop stays free while it
/// waits, because the transfer lives on its own thread.
struct NativeConflictResolver {
    ui: slint::Weak<AppShell>,
    remote_state: Arc<Mutex<RemotePageState>>,
}

impl crate::remote::ConflictResolver for NativeConflictResolver {
    fn resolve(&self, conflict: &crate::remote::ConflictInfo) -> crate::remote::ConflictDecision {
        let (sender, receiver) = std::sync::mpsc::channel();
        {
            let mut guard = self.remote_state.lock().unwrap();
            guard.pending_conflict = Some(sender);
        }

        let name = conflict.name.clone();
        let target = conflict.target_path.clone();
        let weak = self.ui.clone();
        let shown = slint::invoke_from_event_loop(move || {
            let Some(app) = weak.upgrade() else {
                return;
            };
            app.set_remote_conflict_name(name.into());
            app.set_remote_conflict_target(target.into());
            app.set_remote_conflict_open(true);
        });
        if shown.is_err() {
            let mut guard = self.remote_state.lock().unwrap();
            guard.pending_conflict = None;
            return crate::remote::ConflictDecision::Cancel;
        }

        // The window closed (sender dropped) or the transfer finished:
        // either way stop asking and cancel this conflict.
        receiver
            .recv()
            .unwrap_or(crate::remote::ConflictDecision::Cancel)
    }
}

/// Hands the answer of the conflict dialog back to the waiting transfer
/// thread and closes the dialog (batch 158).
fn answer_remote_conflict(
    app: &AppShell,
    remote_state: &Arc<Mutex<RemotePageState>>,
    decision: crate::remote::ConflictDecision,
) {
    let sender = {
        let mut guard = remote_state.lock().unwrap();
        guard.pending_conflict.take()
    };
    app.set_remote_conflict_open(false);
    app.set_remote_conflict_name("".into());
    app.set_remote_conflict_target("".into());
    if let Some(sender) = sender {
        let _ = sender.send(decision);
    }
}

/// Runs a transfer on a background thread.
fn run_remote_transfer(
    ui: &AppShell,
    state: &Arc<Mutex<NavState>>,
    remote_state: &Arc<Mutex<RemotePageState>>,
    request: RemoteTransferRequest,
    protocol: crate::remote::RemoteProtocol,
    user_data_dir: std::path::PathBuf,
    app_data_dir: std::path::PathBuf,
) {
    let weak = ui.as_weak();
    let state = state.clone();
    let remote_state = remote_state.clone();
    // Batch 158: the token the "取消" button (and the conflict dialog's
    // close path) sets. It lives in the page state so the callbacks on the
    // UI thread can reach the transfer.
    let cancel = crate::remote::TransferCancel::new();
    {
        let mut guard = remote_state.lock().unwrap();
        guard.transfer_cancel = Some(cancel.clone());
    }
    std::thread::spawn(move || {
        let runtime = match tokio::runtime::Builder::new_multi_thread().enable_all().build() {
            Ok(runtime) => runtime,
            Err(error) => {
                finish_remote_transfer(
                    &weak,
                    &state,
                    &remote_state,
                    request,
                    Err(crate::remote::RemoteError::unknown(format!(
                        "无法启动后台运行时：{error}"
                    ))),
                );
                return;
            }
        };
        let resolver = NativeConflictResolver {
            ui: weak.clone(),
            remote_state: remote_state.clone(),
        };
        let cancel_token = cancel.clone();
        let result = runtime.block_on(async {
            let provider =
                crate::remote::provider_with_protocol(protocol, &user_data_dir, &app_data_dir).await;

            // The provider reports the progress for every chunk, so the
            // snapshots are throttled here: a line that would not change
            // is not worth a hop through the event loop.
            let progress_weak = weak.clone();
            let direction = request.direction;
            let mut last_bytes = 0u64;
            let mut last_files = 0u64;
            let mut last_path = String::new();
            let progress = crate::remote::TransferProgressSink::new(move |snapshot| {
                let finished = snapshot.bytes_total > 0 && snapshot.bytes_done >= snapshot.bytes_total;
                let changed = snapshot.files_done != last_files
                    || snapshot.current_path != last_path
                    || finished
                    || snapshot.bytes_done.saturating_sub(last_bytes) >= 64 * 1024;
                if !changed {
                    return;
                }
                last_bytes = snapshot.bytes_done;
                last_files = snapshot.files_done;
                last_path = snapshot.current_path.clone();

                let text = format_transfer_progress(direction, &snapshot);
                // The closure of the sink is called again and again, so the
                // handle of the window is cloned instead of moved away.
                let inner_weak = progress_weak.clone();
                let _ = slint::invoke_from_event_loop(move || {
                    let Some(app) = inner_weak.upgrade() else {
                        return;
                    };
                    app.set_remote_progress_text(text.into());
                });
            });

            match request.direction {
                RemoteTransferDirection::Upload => {
                    // An empty overwrite set: every conflict goes through
                    // the dialog of batch 158 (never a silent overwrite).
                    let overwrite = std::collections::HashSet::new();
                    crate::remote::upload_many_controlled(
                        provider.as_ref(),
                        &request.connection_id,
                        crate::remote::UploadRequest {
                            local_paths: &request.local_paths,
                            remote_dir: &request.remote_dir,
                            overwrite_paths: &overwrite,
                            progress: Some(progress),
                        },
                        crate::remote::TransferOptions {
                            cancel: Some(cancel_token.clone()),
                            conflicts: Some(&resolver),
                        },
                    )
                    .await
                }
                RemoteTransferDirection::Download => {
                    let overwrite = std::collections::HashSet::new();
                    let remote_paths = vec![request.remote_path.clone()];
                    crate::remote::download_many_controlled(
                        provider.as_ref(),
                        &request.connection_id,
                        crate::remote::DownloadRequest {
                            remote_paths: &remote_paths,
                            local_dir: &request.local_dir,
                            overwrite_paths: &overwrite,
                            progress: Some(progress),
                        },
                        crate::remote::TransferOptions {
                            cancel: Some(cancel_token.clone()),
                            conflicts: Some(&resolver),
                        },
                    )
                    .await
                }
            }
        });
        finish_remote_transfer(
            &weak,
            &state,
            &remote_state,
            request,
            result,
        );
    });
}

/// Writes the outcome of a transfer back into the remote page.
fn finish_remote_transfer(
    weak: &slint::Weak<AppShell>,
    state: &Arc<Mutex<NavState>>,
    remote_state: &Arc<Mutex<RemotePageState>>,
    request: RemoteTransferRequest,
    result: Result<crate::remote::RemoteTransferReport, crate::remote::RemoteError>,
) {
    let weak = weak.clone();
    let state = state.clone();
    let remote_state = remote_state.clone();
    let _ = slint::invoke_from_event_loop(move || {
        let Some(app) = weak.upgrade() else {
            return;
        };
        app.set_remote_progress_text("".into());
        app.set_remote_transfer_running(false);
        app.set_remote_conflict_open(false);
        app.set_remote_conflict_name("".into());
        app.set_remote_conflict_target("".into());
        {
            // Drop the token and the reply channel: a conflict that is
            // still waiting unblocks with "cancel".
            let mut guard = remote_state.lock().unwrap();
            guard.transfer_cancel = None;
            guard.pending_conflict = None;
        }
        match result {
            Ok(report) => {
                let (title, message) = format_transfer_report(request.direction, &report);
                let kind = if report.cancelled {
                    "warning"
                } else if report.failures.is_empty() {
                    "success"
                } else {
                    "error"
                };
                push_toast(&app, &state, &title, &message, kind);
                // After an upload the listing is loaded again, so the new
                // files are visible without hunting for the refresh button.
                if request.direction == RemoteTransferDirection::Upload {
                    open_remote_directory(
                        &app,
                        &state,
                        &remote_state,
                        &request.connection_id,
                        Some(&request.remote_dir),
                    );
                }
            }
            Err(error) => {
                let title = format!("{}失败", request.direction.title());
                let message = rewrite_remote_error_message(&error.message);
                push_toast(&app, &state, &title, &message, "error");
                // Batch 162: a host key failure opens the dialog.
                maybe_open_hostkey_dialog(
                    &app,
                    &remote_state,
                    &request.connection_id,
                    &error,
                    &request.remote_dir,
                );
            }
        }
    });
}

/// Reads the connection table as a raw JSON document. A missing file is an
/// empty table, not an error: the first time the remote feature is used there
/// is no table at all.
fn read_connections_document(user_data_dir: &std::path::Path) -> Result<serde_json::Value, String> {
    let path = crate::remote::connections_path_in(user_data_dir);
    if !path.exists() {
        return Ok(serde_json::json!({ "connections": [] }));
    }
    let raw =
        std::fs::read_to_string(&path).map_err(|error| format!("读取连接表失败：{error}"))?;
    if raw.trim().is_empty() {
        return Ok(serde_json::json!({ "connections": [] }));
    }
    let document: serde_json::Value =
        serde_json::from_str(&raw).map_err(|error| format!("连接表不是合法的 JSON：{error}"))?;
    if !document.is_object() {
        return Err("连接表的顶层不是对象。".to_string());
    }
    Ok(document)
}

/// Writes the connection table back. The document goes to a temporary file that
/// is renamed over the original, so a crash never leaves a half written table
/// behind.
fn write_connections_document(
    user_data_dir: &std::path::Path,
    document: &serde_json::Value,
) -> Result<(), String> {
    let path = crate::remote::connections_path_in(user_data_dir);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| format!("创建连接表目录失败：{error}"))?;
    }
    let payload = serde_json::to_string_pretty(document)
        .map_err(|error| format!("序列化连接表失败：{error}"))?;
    let temporary = path.with_extension("tmp");
    std::fs::write(&temporary, payload)
        .map_err(|error| format!("写入连接表临时文件失败：{error}"))?;
    std::fs::rename(&temporary, &path).map_err(|error| format!("替换连接表失败：{error}"))?;
    Ok(())
}

/// The entries of the connection table. The key is the one the shared crate
/// reads ("connections"); an unknown top level key is left alone.
fn connections_entries(
    document: &mut serde_json::Value,
) -> Result<&mut Vec<serde_json::Value>, String> {
    let map = document
        .as_object_mut()
        .ok_or_else(|| "连接表的顶层不是对象。".to_string())?;
    if !map.contains_key("connections") {
        map.insert(
            "connections".to_string(),
            serde_json::Value::Array(Vec::new()),
        );
    }
    let entries = map
        .get_mut("connections")
        .ok_or_else(|| "连接表里没有 connections 键。".to_string())?;
    if !entries.is_array() {
        return Err("连接表里的 connections 不是数组。".to_string());
    }
    entries
        .as_array_mut()
        .ok_or_else(|| "连接表里的 connections 不是数组。".to_string())
}

/// Saves a connection and returns its id.
fn write_remote_connection(
    user_data_dir: &std::path::Path,
    app_data_dir: &std::path::Path,
    input: &RemoteFormInput,
) -> Result<String, String> {
    let protocol = remote_protocol_from_form(input.protocol.trim())
        .ok_or_else(|| "不支持的协议。".to_string())?;
    let name = input.name.trim().to_string();
    if name.is_empty() {
        return Err("连接名称不能为空。".to_string());
    }
    let host = input.host.trim().to_string();
    if host.is_empty() {
        return Err("服务器地址不能为空。".to_string());
    }
    let port = if input.port.trim().is_empty() {
        protocol.default_port()
    }
    else {
        let parsed = input
            .port
            .trim()
            .parse::<u16>()
            .map_err(|_| "端口必须是 1 到 65535 之间的数字。".to_string())?;
        if parsed == 0 {
            return Err("端口不能为 0。".to_string());
        }
        parsed
    };
    let initial_path = if input.initial_path.trim().is_empty() {
        "/".to_string()
    }
    else {
        crate::remote::normalize_remote_path(input.initial_path.trim())
            .ok_or_else(|| "初始目录含有不合法的段（不能是 . 或 ..）。".to_string())?
    };
    let local_path = {
        let trimmed = input.local_path.trim();
        if trimmed.is_empty() {
            None
        }
        else {
            Some(trimmed.to_string())
        }
    };

    // The connection that is edited, if any. Its id is kept, so the cipher of
    // the connection keeps its key.
    let existing = if input.edit_id.trim().is_empty() {
        None
    }
    else {
        let connections = crate::remote::load_connections(user_data_dir)
            .map_err(|error| format!("读取连接表失败：{error}"))?;
        let found = connections
            .into_iter()
            .find(|connection| connection.id == input.edit_id.trim())
            .ok_or_else(|| "这条连接已经不在了。".to_string())?;
        if remote_is_netdisk(found.protocol) {
            return Err("网盘连接由登录流程创建，请到设置页管理。".to_string());
        }
        Some(found)
    };

    let id = existing
        .as_ref()
        .map(|connection| connection.id.clone())
        .unwrap_or_else(|| uuid::Uuid::new_v4().simple().to_string());

    // Batch 166: "clear the saved password" is only meaningful while editing
    // an existing connection, and it wins over a typed password (same rule as
    // the `clearPassword` flag of the Vue shell). An empty password field
    // means "keep the stored password"; a new connection without a password
    // has no credential at all.
    let clear_password = input.clear_password && existing.is_some();
    let password_changed = !clear_password && !input.password.trim().is_empty();
    let previous_key = existing
        .as_ref()
        .and_then(|connection| connection.credential_key.clone());
    let credential_key = if clear_password {
        None
    }
    else if password_changed {
        Some(previous_key.clone().unwrap_or_else(|| id.clone()))
    }
    else {
        previous_key.clone()
    };

    let connection = crate::remote::RemoteConnection {
        id: id.clone(),
        name,
        protocol,
        host,
        port,
        username: input.username.trim().to_string(),
        initial_path,
        local_path,
        proxy: crate::remote::ProxyConfig::Direct,
        credential_key: credential_key.clone(),
        // The global search flag follows the connection. It is off by default:
        // indexing a net disk costs network and API quota.
        include_in_global_search: existing
            .as_ref()
            .map(|connection| connection.include_in_global_search)
            .unwrap_or(false),
    };
    connection
        .validate()
        .map_err(|error| format!("连接信息不合法：{}", error.message))?;

    // Write order is a hard constraint. A new password writes the cipher
    // first, then the table; clearing the password writes the table first,
    // then removes the cipher. (A cipher without a table entry is harmless;
    // a table entry pointing at a missing cipher breaks the connection.)
    //
    // Batch 166: the cipher belongs in the app data directory — that is the
    // directory every reader resolves credentials from (`registry::
    // resolve_connection` and the Tauri commands). Older builds of the native
    // shell wrote it into the user data directory by mistake; that copy is
    // removed as a leftover once the real one is in place.
    if password_changed {
        let key = credential_key.as_deref().unwrap_or(id.as_str());
        crate::remote::save_credential(app_data_dir, key, &input.password)
            .map_err(|error| format!("保存密码失败：{error}"))?;
        let _ = crate::remote::delete_credential(user_data_dir, key);
    }

    let mut document = read_connections_document(user_data_dir)?;
    let serialized =
        serde_json::to_value(&connection).map_err(|error| format!("序列化连接失败：{error}"))?;
    {
        let entries = connections_entries(&mut document)?;
        let mut replaced = false;
        for entry in entries.iter_mut() {
            if entry.get("id").and_then(|value| value.as_str()) == Some(id.as_str()) {
                *entry = serialized.clone();
                replaced = true;
                break;
            }
        }
        if !replaced {
            entries.push(serialized);
        }
    }
    write_connections_document(user_data_dir, &document)?;

    if clear_password {
        let mut keys = Vec::new();
        if let Some(key) = previous_key {
            keys.push(key);
        }
        if !keys.iter().any(|key| key == id.as_str()) {
            keys.push(id.clone());
        }
        for key in keys {
            delete_credential_from_both_dirs(user_data_dir, app_data_dir, &key);
        }
    }
    Ok(id)
}

/// Deletes a connection: the entry of the table first, the encrypted password
/// afterwards.
///
/// A cipher that cannot be removed is logged and left alone: without the entry
/// that pointed at it, it is unreadable data and not a broken connection.
/// Deletes a cipher from the app data directory (the real one) and from the
/// user data directory (the leftover of older native shell builds). A cipher
/// that cannot be removed is logged and left alone.
fn delete_credential_from_both_dirs(
    user_data_dir: &std::path::Path,
    app_data_dir: &std::path::Path,
    key: &str,
) {
    for dir in [app_data_dir, user_data_dir] {
        if let Err(error) = crate::remote::delete_credential(dir, key) {
            eprintln!(
                "[native-ui] the encrypted password of the deleted connection could not be removed: {error}"
            );
        }
    }
}

fn remove_remote_connection(
    user_data_dir: &std::path::Path,
    app_data_dir: &std::path::Path,
    id: &str,
) -> Result<(), String> {
    let mut document = read_connections_document(user_data_dir)?;
    let mut found = false;
    let mut removed_key: Option<String> = None;
    {
        let entries = connections_entries(&mut document)?;
        entries.retain(|entry| {
            let matches = entry.get("id").and_then(|value| value.as_str()) == Some(id);
            if matches {
                found = true;
                removed_key = entry
                    .get("credentialKey")
                    .and_then(|value| value.as_str())
                    .map(|value| value.to_string());
            }
            !matches
        });
    }
    if !found {
        return Err("这条连接已经不在了。".to_string());
    }
    write_connections_document(user_data_dir, &document)?;

    let mut keys = Vec::new();
    if let Some(key) = removed_key {
        keys.push(key);
    }
    if !keys.iter().any(|key| key == id) {
        keys.push(id.to_string());
    }
    for key in keys {
        delete_credential_from_both_dirs(user_data_dir, app_data_dir, &key);
    }
    Ok(())
}

/// Reads the connection table and pushes it into the three models of the
/// shell: the hover panel of the rail, the net disk list and the list of the
/// remote page.
fn refresh_remote_connection_models(app: &AppShell, user_data_dir: &std::path::Path) {
    let remote = load_remote_connections(user_data_dir);
    app.set_remote_count(remote.servers.len() as i32);
    app.set_remote_entries(slint::ModelRc::new(slint::VecModel::<RemoteConnectionEntry>::from(
        remote.servers,
    )));
    app.set_remote_netdisk_count(remote.netdisk.len() as i32);
    app.set_remote_netdisk_entries(
        slint::ModelRc::new(slint::VecModel::<RemoteConnectionEntry>::from(remote.netdisk)),
    );
    app.set_remote_connection_count(remote.all.len() as i32);
    app.set_remote_connections(slint::ModelRc::new(slint::VecModel::<RemoteConnectionEntry>::from(
        remote.all,
    )));
}

/// Opens the form for a new connection.
fn open_remote_form_new(app: &AppShell) {
    app.set_remote_form_error("".into());
    app.set_remote_form_edit_id("".into());
    app.set_remote_form_name("".into());
    app.set_remote_form_protocol("sftp".into());
    app.set_remote_form_host("".into());
    app.set_remote_form_port("".into());
    app.set_remote_form_user("".into());
    app.set_remote_form_password("".into());
    app.set_remote_form_initial_path("".into());
    app.set_remote_form_local_path("".into());
    app.set_remote_form_clear_password(false);
    app.set_remote_form_can_clear_password(false);
    app.set_remote_form_title("新建远程连接".into());
    app.set_remote_form_open(true);
}

/// Opens the form for a connection that is already saved. The password is not
/// read back: an empty password field means "keep the stored password".
fn open_remote_form_edit(
    app: &AppShell,
    user_data_dir: &std::path::Path,
    id: &str,
) -> Result<(), String> {
    let connections = crate::remote::load_connections(user_data_dir)
        .map_err(|error| format!("读取连接表失败：{error}"))?;
    let connection = connections
        .into_iter()
        .find(|connection| connection.id == id)
        .ok_or_else(|| "这条连接已经不在了。".to_string())?;
    if remote_is_netdisk(connection.protocol) {
        return Err("网盘连接由登录流程创建，请到设置页管理。".to_string());
    }
    app.set_remote_form_error("".into());
    app.set_remote_form_edit_id(connection.id.clone().into());
    app.set_remote_form_name(connection.name.clone().into());
    app.set_remote_form_protocol(connection.protocol.as_str().into());
    app.set_remote_form_host(connection.host.clone().into());
    app.set_remote_form_port(connection.port.to_string().into());
    app.set_remote_form_user(connection.username.clone().into());
    app.set_remote_form_password("".into());
    app.set_remote_form_initial_path(connection.initial_path.clone().into());
    app.set_remote_form_local_path(connection.local_path.clone().unwrap_or_default().into());
    app.set_remote_form_clear_password(false);
    app.set_remote_form_can_clear_password(connection.credential_key.is_some());
    app.set_remote_form_title("编辑远程连接".into());
    app.set_remote_form_open(true);
    Ok(())
}

/// Reads the form back and saves it. A failure leaves the form open with the
/// error on it, so the user does not have to type everything again.
fn save_remote_form(
    app: &AppShell,
    state: &Arc<Mutex<NavState>>,
    user_data_dir: &std::path::Path,
    app_data_dir: &std::path::Path,
) {
    let input = RemoteFormInput {
        edit_id: app.get_remote_form_edit_id().to_string(),
        name: app.get_remote_form_name().to_string(),
        protocol: app.get_remote_form_protocol().to_string(),
        host: app.get_remote_form_host().to_string(),
        port: app.get_remote_form_port().to_string(),
        username: app.get_remote_form_user().to_string(),
        password: app.get_remote_form_password().to_string(),
        initial_path: app.get_remote_form_initial_path().to_string(),
        local_path: app.get_remote_form_local_path().to_string(),
        clear_password: app.get_remote_form_clear_password(),
    };
    match write_remote_connection(user_data_dir, app_data_dir, &input) {
        Ok(_) => {
            app.set_remote_form_error("".into());
            app.set_remote_form_password("".into());
            app.set_remote_form_clear_password(false);
            app.set_remote_form_can_clear_password(false);
            app.set_remote_form_open(false);
            refresh_remote_connection_models(app, user_data_dir);
            push_toast(app, state, "已保存", "远程连接已保存。", "success");
        }
        Err(message) => {
            app.set_remote_form_error(message.into());
        }
    }
}

/// Opens the confirmation of the deletion of a connection.
fn open_remote_delete_confirm(
    app: &AppShell,
    user_data_dir: &std::path::Path,
    id: &str,
) -> Result<(), String> {
    let connections = crate::remote::load_connections(user_data_dir)
        .map_err(|error| format!("读取连接表失败：{error}"))?;
    let connection = connections
        .into_iter()
        .find(|connection| connection.id == id)
        .ok_or_else(|| "这条连接已经不在了。".to_string())?;
    app.set_remote_delete_id(connection.id.clone().into());
    app.set_remote_delete_name(connection.name.clone().into());
    app.set_remote_delete_open(true);
    Ok(())
}

/// Deletes the connection the confirmation is about.
fn confirm_remote_delete(
    app: &AppShell,
    state: &Arc<Mutex<NavState>>,
    user_data_dir: &std::path::Path,
    app_data_dir: &std::path::Path,
) {
    let id = app.get_remote_delete_id().to_string();
    app.set_remote_delete_open(false);
    app.set_remote_delete_id("".into());
    app.set_remote_delete_name("".into());
    match remove_remote_connection(user_data_dir, app_data_dir, &id) {
        Ok(()) => {
            refresh_remote_connection_models(app, user_data_dir);
            push_toast(app, state, "已删除", "远程连接已删除。", "success");
        }
        Err(message) => {
            push_toast(app, state, "删除失败", &message, "error");
        }
    }
}

fn run_native_ui(
    theme_id: Option<&str>,
    renderer: &str,
    expanded: bool,
    active_page: &str,
    directory: &std::path::Path,
    density: Option<&str>,
    view_mode: Option<&str>,
) {
    crate::app_user_model_id::apply();

    if let Err(error) = slint::BackendSelector::new()
        .renderer_name(renderer.to_string())
        .select()
    {
        eprintln!("[native-ui] failed to select renderer '{renderer}': {error}");
    }

    let ui = match AppShell::new() {
        Ok(ui) => ui,
        Err(error) => {
            eprintln!("[native-ui] failed to create window: {error}");
            return;
        }
    };

    let _ = ui
        .window()
        .set_size(slint::LogicalSize::new(1280.0, 720.0));

    // Batch 125: an explicit command line flag wins, then the value stored in
    // `user-settings.json`, then the default.
    let stored = load_persisted_settings();
    let theme_value = theme_id.unwrap_or(stored.theme.as_str()).to_string();
    let density_value = density.unwrap_or(stored.density.as_str()).to_string();
    let view_value = view_mode.unwrap_or(stored.view_mode.as_str()).to_string();

    ui.global::<Theme>().set_theme_id(theme_value.as_str().into());
    ui.set_sidebar_expanded(expanded);
    ui.set_active_page(active_page.into());
    ui.set_density_tier(density_value.as_str().into());
    ui.set_view_mode(view_value.as_str().into());
    ui.set_info_panel_visible(stored.info_panel_visible);
    ui.set_focus_on_drive_connected(stored.focus_window_on_drive_connected);
    // Search card (batch 130): the two global search switches.
    ui.set_parallel_scan_enabled(stored.parallel_scan);
    ui.set_auto_reindex_enabled(stored.auto_reindex_when_idle);
    // Search card numeric rows (batch 131/132): scan depth, result limit,
    // and the auto reindex period.
    ui.set_scan_depth(stored.scan_depth);
    ui.set_result_limit(stored.result_limit);
    ui.set_auto_scan_period_minutes(stored.auto_scan_period_minutes);
    // Tabs card (batch 129): the default directory row shows the stored
    // startup folder, or the fallback note when that folder is gone.
    ui.set_default_directory_label(slint::SharedString::from(default_directory_label(
        &stored.default_directory,
    )));
    let stored_default = normalize_default_directory(&stored.default_directory);
    if !stored_default.is_empty() && !std::path::Path::new(&stored_default).is_dir() {
        eprintln!(
            "[native-ui] stored default directory not found: {stored_default}; using fallback"
        );
    }

    let initial_tab = TabSnapshot {
        id: 0,
        directory: directory.to_path_buf(),
        back: Vec::new(),
        forward: Vec::new(),
    };
    let mut initial = NavState {
        directory: directory.to_path_buf(),
        back: Vec::new(),
        forward: Vec::new(),
        selected_index: -1,
        selected_count: 0,
        show_hidden: stored.show_hidden,
        visible_kinds: [true; 4],
        toasts: Vec::new(),
        next_toast_id: 0,
        expanded: std::collections::HashSet::new(),
        sort_mode: stored.sort_mode,
        density: density_value.clone(),
        view_mode: view_value.clone(),
        theme: theme_value.clone(),
        shortcuts: stored.shortcuts,
        focus_on_drive_connected: stored.focus_window_on_drive_connected,
        default_directory: stored.default_directory.clone(),
        parallel_scan: stored.parallel_scan,
        auto_reindex_when_idle: stored.auto_reindex_when_idle,
        scan_depth: stored.scan_depth,
        result_limit: stored.result_limit,
        auto_scan_period_minutes: stored.auto_scan_period_minutes,
        local_name_operation: None,
        pending_delete: Vec::new(),
        file_clipboard: None,
        tabs: vec![initial_tab],
        active_tab: 0,
        next_tab_id: 1,
        archive: None,
        archive_selected: None,
        pending_extract: None,
        // Batch 198: no preview body is open yet.
        archive_preview: None,
        // Batch 201: no archive password and no password dialog yet.
        archive_password: None,
        pending_password: None,
        archive_pending_delete: None,
        dialog_purpose: DialogPurpose::OpenPath,
    };
    // The tree opens the chain of the starting folder so the folder is visible.
    for path in tree_chain(directory) {
        initial
            .expanded
            .insert(path.to_string_lossy().to_string());
    }
    let state = Arc::new(Mutex::new(initial));
    refresh_view(&ui, &state);

    // The drive hover panel (batch 152) shows the drives of the machine, and
    // the network drives card of the settings (batch 165) shows the mapped
    // shares. Both lists are filled here and refreshed after a mount, an
    // unmount or a manual refresh.
    refresh_drive_models(&ui);

    // The personal hover panel (batch 153) shows the personal directories of
    // the profile: the built-in ones plus the custom ones of the settings.
    // The list is read once at start-up and stays as is while the window
    // lives.
    let personal = personal_directory_entries();
    ui.set_personal_count(personal.len() as i32);
    ui.set_personal_entries(slint::ModelRc::new(slint::VecModel::<PersonalEntry>::from(
        personal
            .into_iter()
            .map(|directory| PersonalEntry {
                id: directory.id.into(),
                title: directory.title.into(),
                path: directory.path.into(),
                icon_kind: directory.icon_kind.into(),
            })
            .collect::<Vec<PersonalEntry>>(),
    )));

    // The quick access page (batch 212) shows the favorites of the Vue
    // build. The list is read once at start-up; the page only renders it.
    let dashboard_state = Arc::new(Mutex::new(DashboardState::default()));
    refresh_favorite_models(&ui, &dashboard_state);

    // The remote hover panel and the remote page (batch 154) show the
    // saved remote connections: the net disks and the servers.
    let remote_state = Arc::new(Mutex::new(RemotePageState::default()));
    if let Some(data_dir) = user_data_directory() {
        refresh_remote_connection_models(&ui, &data_dir);
    }
    refresh_known_hosts(&ui);
    refresh_extensions(&ui);
    refresh_experimental_status(&ui);
    ui.set_remote_status("选一个连接来查看它的内容".into());

    // The display options popup carries a snapshot of the current state.
    let options = display_items(&state.lock().unwrap());
    ui.set_display_item_count(options.len() as i32);
    ui.set_display_items(slint::ModelRc::new(slint::VecModel::<PopupItem>::from(options)));

    // The sort dropdown carries a snapshot of the sort order in use.
    let sorts = sort_items(&state.lock().unwrap());
    ui.set_sort_item_count(sorts.len() as i32);
    ui.set_sort_items(slint::ModelRc::new(slint::VecModel::<PopupItem>::from(sorts)));
    ui.set_sort_label(slint::SharedString::from(stored.sort_mode.label()));

    // The density select carries a snapshot of the density in use.
    let densities = density_items(&state.lock().unwrap());
    ui.set_density_item_count(densities.len() as i32);
    ui.set_density_items(slint::ModelRc::new(slint::VecModel::<PopupItem>::from(densities)));
    ui.set_density_label(slint::SharedString::from(density_label(&density_value)));

    // The settings page opens on its first category with the switch matching
    // the state of the display options popup (batch 122). The stored value is
    // shown again after a restart (batch 125).
    ui.set_settings_category("general".into());
    ui.set_show_hidden_setting(stored.show_hidden);

    // The shortcut switches of the settings page restore the stored state
    // (batch 123 / 125).
    ui.set_kb_back_enabled(stored.shortcuts[0]);
    ui.set_kb_forward_enabled(stored.shortcuts[1]);
    ui.set_kb_up_enabled(stored.shortcuts[2]);
    ui.set_kb_refresh_enabled(stored.shortcuts[3]);
    ui.set_kb_select_all_enabled(stored.shortcuts[4]);
    ui.set_kb_clear_selection_enabled(stored.shortcuts[5]);

    // The about card shows the version of the binary and the stats card
    // shows the resolved user data directory (batch 124).
    ui.set_app_version_label(
        slint::SharedString::from(format!("当前版本: {}", env!("CARGO_PKG_VERSION"))),
    );
    if let Some(data_dir) = user_data_directory() {
        ui.set_user_data_dir(slint::SharedString::from(data_dir.display().to_string()));
    }
    // The thumbnail cache row of the storage card shows the current totals on
    // open (batch 128); the stats call walks both cache folders once.
    ui.set_thumbnail_cache_label(slint::SharedString::from(match thumbnail_cache_stats() {
        Ok(stats) => thumbnail_cache_summary(&stats),
        Err(error) => {
            eprintln!("[native-ui] thumbnail-cache stats failed: {error}");
            THUMBNAIL_CACHE_UNAVAILABLE.to_string()
        }
    }));

    // The theme select of the settings page carries a snapshot of the theme
    // in use.
    let themes = theme_items(&state.lock().unwrap());
    ui.set_theme_item_count(themes.len() as i32);
    ui.set_theme_items(slint::ModelRc::new(slint::VecModel::<PopupItem>::from(themes)));
    ui.set_theme_label(slint::SharedString::from(theme_label(&theme_value)));

    // The default view select of the settings page mirrors the view mode.
    let views = view_items(&state.lock().unwrap());
    ui.set_view_item_count(views.len() as i32);
    ui.set_view_items(slint::ModelRc::new(slint::VecModel::<PopupItem>::from(views)));
    ui.set_view_label(slint::SharedString::from(view_label(&view_value)));

    // The context menu is a fixed action set of the native shell; it is pushed
    // once because the entries never change while the window lives.
    let menu: Vec<MenuItem> = menu_items();
    ui.set_menu_item_count(menu.len() as i32);
    ui.set_menu_items(slint::ModelRc::new(slint::VecModel::<MenuItem>::from(menu)));

    ui.on_drag_window(|| {
        begin_window_drag();
    });

    {
        let weak = ui.as_weak();
        ui.on_minimize(move || {
            if let Some(app) = weak.upgrade() {
                let _ = app.window().set_minimized(true);
            }
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_toggle_maximize(move || {
            if let Some(app) = weak.upgrade() {
                let window = app.window();
                let maximized = window.is_maximized();
                let _ = window.set_maximized(!maximized);
            }
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_close(move || {
            if let Some(app) = weak.upgrade() {
                let _ = app.window().hide();
            }
            let _ = slint::quit_event_loop();
        });
    }

    // ---- navigator page wiring ----
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_path_activated(move |path| {
            let Some(app) = weak.upgrade() else {
                return;
            };
            // The tree is the new context: a path that was typed into the
            // address bar but never confirmed is dropped.
            cancel_combo_draft(&app, &state);
            navigate_to(&app, &state, std::path::Path::new(path.as_str()));
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_entry_activated(move |path| {
            let Some(app) = weak.upgrade() else {
                return;
            };
            // The user works on the file list now: a path that was typed into
            // the address bar but never confirmed is dropped.
            cancel_combo_draft(&app, &state);
            let target = std::path::PathBuf::from(path.as_str());
            if target.is_dir() {
                navigate_to(&app, &state, &target);
            }
            else if is_browsable_archive(&target) {
                // Batch 191: double clicking an archive opens the read only
                // archive browser page instead of asking the system to open it.
                // Batch 201: the password of the previous archive does not
                // belong to the archive that is opened now.
                {
                    let mut guard = state.lock().unwrap();
                    guard.archive_password = None;
                    guard.pending_password = None;
                }
                let archive_path = target.display().to_string().replace('\\', "/");
                if open_archive_path(&app, &state, archive_path, String::new(), None) {
                    app.set_active_page("archive".into());
                }
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_row_selected(move |index| {
            let Some(app) = weak.upgrade() else {
                return;
            };
            // The user works on the file list now: a path that was typed into
            // the address bar but never confirmed is dropped.
            cancel_combo_draft(&app, &state);
            {
                let mut guard = state.lock().unwrap();
                guard.selected_index = index;
                guard.selected_count = 1;
            }
            app.set_selected_index(index);
            app.set_selected_count(1);
            let text: slint::SharedString = format!("已选择 {} 项", 1).into();
            app.set_selected_text(text);
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_select_all(move || {
            let Some(app) = weak.upgrade() else {
                return;
            };
            let total = app.get_total_count();
            {
                let mut guard = state.lock().unwrap();
                guard.selected_index = -1;
                guard.selected_count = total;
            }
            app.set_selected_index(-1);
            app.set_selected_count(total);
            let text: slint::SharedString = format!("已选择 {} 项", total).into();
            app.set_selected_text(text);
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_clear_selection(move || {
            let Some(app) = weak.upgrade() else {
                return;
            };
            {
                let mut guard = state.lock().unwrap();
                guard.selected_index = -1;
                guard.selected_count = 0;
            }
            app.set_selected_index(-1);
            app.set_selected_count(0);
            let text: slint::SharedString = String::new().into();
            app.set_selected_text(text);
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_navigate_back(move || {
            if let Some(app) = weak.upgrade() {
                cancel_combo_draft(&app, &state);
                go_back(&app, &state);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_navigate_forward(move || {
            if let Some(app) = weak.upgrade() {
                cancel_combo_draft(&app, &state);
                go_forward(&app, &state);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_navigate_up(move || {
            if let Some(app) = weak.upgrade() {
                cancel_combo_draft(&app, &state);
                go_up(&app, &state);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_tab_selected(move |id| {
            if let Some(app) = weak.upgrade() {
                cancel_combo_draft(&app, &state);
                select_tab(&app, &state, id);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_tab_new(move || {
            if let Some(app) = weak.upgrade() {
                cancel_combo_draft(&app, &state);
                open_new_tab(&app, &state);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_tab_close(move |id| {
            if let Some(app) = weak.upgrade() {
                cancel_combo_draft(&app, &state);
                close_tab(&app, &state, id);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_refresh(move || {
            if let Some(app) = weak.upgrade() {
                cancel_combo_draft(&app, &state);
                refresh_view(&app, &state);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_view_mode_requested(move |mode| {
            let Some(app) = weak.upgrade() else {
                return;
            };
            // The view changes, the directory does not: a path that was typed
            // into the address bar but never confirmed is dropped.
            cancel_combo_draft(&app, &state);
            let value = mode.as_str().to_string();
            {
                let mut guard = state.lock().unwrap();
                guard.view_mode = value.clone();
            }
            app.set_view_mode(mode);
            // The default view select of the settings page mirrors the same
            // state as the switch of the navigator toolbar.
            app.set_view_label(slint::SharedString::from(view_label(&value)));
            let views = view_items(&state.lock().unwrap());
            app.set_view_items(slint::ModelRc::new(slint::VecModel::<PopupItem>::from(views)));
            persist_settings(
                &app,
                &state,
                vec![(
                    KEY_VIEW_TYPE,
                    serde_json::json!({
                        "name": value.as_str(),
                        "title": view_layout_title(&value),
                    }),
                )],
            );
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_display_options_requested(move || {
            let Some(app) = weak.upgrade() else {
                return;
            };
            let open = !app.get_display_menu_visible();
            app.set_display_menu_visible(open);
            if open {
                // Only one popup is open at a time.
                app.set_sort_menu_visible(false);
                app.set_density_menu_visible(false);
                app.set_combo_menu_visible(false);
                app.set_theme_menu_visible(false);
                app.set_view_menu_visible(false);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_display_option_toggled(move |id, checked| {
            let Some(app) = weak.upgrade() else {
                return;
            };
            {
                let mut guard = state.lock().unwrap();
                match id.as_str() {
                    "dir" => guard.visible_kinds[0] = checked,
                    "image" => guard.visible_kinds[1] = checked,
                    "video" => guard.visible_kinds[2] = checked,
                    "other" => guard.visible_kinds[3] = checked,
                    "hidden" => guard.show_hidden = checked,
                    _ => {}
                }
            }
            if id.as_str() == "hidden" {
                // The switch of the settings page mirrors the same state.
                app.set_show_hidden_setting(checked);
                persist_settings(
                    &app,
                    &state,
                    vec![(KEY_SHOW_HIDDEN, serde_json::json!(checked))],
                );
            }
            // The check marks are a snapshot, so the list is rebuilt.
            let options = display_items(&state.lock().unwrap());
            app.set_display_items(slint::ModelRc::new(slint::VecModel::<PopupItem>::from(options)));
            refresh_view(&app, &state);
        });
    }

    // ---- tree and sort wiring (batch 120) ----
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_tree_node_toggled(move |path| {
            let Some(app) = weak.upgrade() else {
                return;
            };
            {
                let mut guard = state.lock().unwrap();
                let key = path.as_str().to_string();
                if !guard.expanded.remove(&key) {
                    guard.expanded.insert(key);
                }
            }
            // Only the tree changes: the file list keeps what it shows.
            let (directory, show_hidden, expanded) = {
                let guard = state.lock().unwrap();
                (
                    guard.directory.clone(),
                    guard.show_hidden,
                    guard.expanded.clone(),
                )
            };
            let tree: Vec<TreeNode> = collect_tree(&directory, &expanded, show_hidden)
                .into_iter()
                .map(|node| TreeNode {
                    label: node.label.into(),
                    path: node.path.into(),
                    depth: node.depth,
                    expanded: node.expanded,
                    is_dir: node.is_dir,
                    has_children: node.has_children,
                })
                .collect();
            app.set_tree_nodes(slint::ModelRc::new(slint::VecModel::<TreeNode>::from(tree)));
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_sort_menu_toggled(move || {
            let Some(app) = weak.upgrade() else {
                return;
            };
            let open = !app.get_sort_menu_visible();
            app.set_sort_menu_visible(open);
            if open {
                // Only one popup is open at a time.
                app.set_display_menu_visible(false);
                app.set_density_menu_visible(false);
                app.set_combo_menu_visible(false);
                app.set_theme_menu_visible(false);
                app.set_view_menu_visible(false);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_sort_selected(move |id| {
            let Some(app) = weak.upgrade() else {
                return;
            };
            let Some(mode) = SortMode::from_id(id.as_str()) else {
                return;
            };
            {
                let mut guard = state.lock().unwrap();
                guard.sort_mode = mode;
            }
            app.set_sort_label(slint::SharedString::from(mode.label()));
            app.set_sort_menu_visible(false);
            // The check mark is a snapshot, so the items are rebuilt.
            let sorts = sort_items(&state.lock().unwrap());
            app.set_sort_items(slint::ModelRc::new(slint::VecModel::<PopupItem>::from(sorts)));
            let (column, direction) = match mode {
                SortMode::Name => ("name", "asc"),
                SortMode::Size => ("size", "desc"),
                SortMode::Date => ("modified", "desc"),
            };
            persist_settings(
                &app,
                &state,
                vec![
                    (KEY_LIST_SORT_COLUMN, serde_json::json!(column)),
                    (KEY_LIST_SORT_DIRECTION, serde_json::json!(direction)),
                    (KEY_GRID_SORT_COLUMN, serde_json::json!(column)),
                    (KEY_GRID_SORT_DIRECTION, serde_json::json!(direction)),
                ],
            );
            refresh_view(&app, &state);
        });
    }

    // ---- density select and path combobox wiring (batch 121) ----
    {
        let weak = ui.as_weak();
        ui.on_density_menu_toggled(move || {
            let Some(app) = weak.upgrade() else {
                return;
            };
            let open = !app.get_density_menu_visible();
            app.set_density_menu_visible(open);
            if open {
                // Only one popup is open at a time.
                app.set_sort_menu_visible(false);
                app.set_display_menu_visible(false);
                app.set_combo_menu_visible(false);
                app.set_theme_menu_visible(false);
                app.set_view_menu_visible(false);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_density_selected(move |id| {
            let Some(app) = weak.upgrade() else {
                return;
            };
            let tier = id.as_str().to_string();
            if !DENSITY_TIERS.contains(&tier.as_str()) {
                return;
            }
            {
                let mut guard = state.lock().unwrap();
                guard.density = tier.clone();
            }
            // The row height of the list follows the tier, so the list needs
            // no rebuild.
            app.set_density_tier(tier.as_str().into());
            app.set_density_label(slint::SharedString::from(density_label(&tier)));
            app.set_density_menu_visible(false);
            let densities = density_items(&state.lock().unwrap());
            app.set_density_items(slint::ModelRc::new(slint::VecModel::<PopupItem>::from(densities)));
            persist_settings(
                &app,
                &state,
                vec![(KEY_DENSITY, serde_json::json!(tier))],
            );
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_combo_toggled(move || {
            let Some(app) = weak.upgrade() else {
                return;
            };
            let open = !app.get_combo_menu_visible();
            let text = app.get_combo_text();
            let suggestions = path_suggestions(&state.lock().unwrap(), text.as_str());
            let has_items = !suggestions.is_empty();
            app.set_combo_item_count(suggestions.len() as i32);
            app.set_combo_items(slint::ModelRc::new(slint::VecModel::<PopupItem>::from(suggestions)));
            // A list without a row is not opened: the bubble would be empty.
            app.set_combo_menu_visible(open && has_items);
            if open && has_items {
                app.set_sort_menu_visible(false);
                app.set_display_menu_visible(false);
                app.set_density_menu_visible(false);
                app.set_theme_menu_visible(false);
                app.set_view_menu_visible(false);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_combo_text_changed(move |text| {
            let Some(app) = weak.upgrade() else {
                return;
            };
            let suggestions = path_suggestions(&state.lock().unwrap(), text.as_str());
            let has_items = !suggestions.is_empty();
            app.set_combo_item_count(suggestions.len() as i32);
            app.set_combo_items(slint::ModelRc::new(slint::VecModel::<PopupItem>::from(suggestions)));
            // The list of the suggestions follows the typing. A list without a
            // row is not opened: the bubble would be empty.
            app.set_combo_menu_visible(has_items);
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_combo_item_selected(move |path| {
            let Some(app) = weak.upgrade() else {
                return;
            };
            app.set_combo_menu_visible(false);
            navigate_to(&app, &state, std::path::Path::new(path.as_str()));
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_combo_accepted(move |text| {
            let Some(app) = weak.upgrade() else {
                return;
            };
            let trimmed = text.trim();
            if trimmed.is_empty() {
                // An empty field is not a path: the address bar falls back to
                // the directory the browser is in.
                cancel_combo_draft(&app, &state);
                return;
            }
            // A relative name is resolved against the directory the browser
            // shows, so typing "zeta" opens the child "zeta" of that folder.
            // A path that carries a drive prefix is left to Windows: it means
            // "the current folder of that drive".
            let raw = std::path::PathBuf::from(trimmed);
            let has_drive_prefix = matches!(
                raw.components().next(),
                Some(std::path::Component::Prefix(_))
            );
            let target = if raw.is_absolute() || has_drive_prefix {
                raw
            } else {
                let base = { state.lock().unwrap().directory.clone() };
                base.join(raw)
            };
            if target.is_dir() {
                app.set_combo_menu_visible(false);
                navigate_to(&app, &state, &target);
            }
            else {
                // The path was not accepted: the address bar falls back to the
                // directory the browser is in instead of showing a path that
                // is not the one in the window.
                cancel_combo_draft(&app, &state);
                push_toast(&app, &state, "打开失败", "目录不存在", "error");
            }
        });
    }

    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_combo_cancel(move || {
            let Some(app) = weak.upgrade() else {
                return;
            };
            cancel_combo_draft(&app, &state);
        });
    }

    // ---- settings page wiring (batch 122) ----
    {
        let weak = ui.as_weak();
        ui.on_theme_menu_toggled(move || {
            let Some(app) = weak.upgrade() else {
                return;
            };
            let open = !app.get_theme_menu_visible();
            app.set_theme_menu_visible(open);
            if open {
                // Only one popup is open at a time.
                app.set_sort_menu_visible(false);
                app.set_display_menu_visible(false);
                app.set_density_menu_visible(false);
                app.set_combo_menu_visible(false);
                app.set_view_menu_visible(false);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_theme_selected(move |id| {
            let Some(app) = weak.upgrade() else {
                return;
            };
            let theme_id = id.as_str().to_string();
            if !THEME_IDS.contains(&theme_id.as_str()) {
                return;
            }
            {
                let mut guard = state.lock().unwrap();
                guard.theme = theme_id.clone();
            }
            // The theme global drives the palette of every surface, so the
            // whole window recolors as soon as it is written.
            app.global::<Theme>().set_theme_id(theme_id.as_str().into());
            app.set_theme_label(slint::SharedString::from(theme_label(&theme_id)));
            app.set_theme_menu_visible(false);
            let themes = theme_items(&state.lock().unwrap());
            app.set_theme_items(slint::ModelRc::new(slint::VecModel::<PopupItem>::from(themes)));
            persist_settings(
                &app,
                &state,
                vec![
                    (KEY_THEME, serde_json::json!(vue_theme_id(&theme_id))),
                    (KEY_NATIVE_THEME, serde_json::json!(theme_id)),
                ],
            );
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_view_menu_toggled(move || {
            let Some(app) = weak.upgrade() else {
                return;
            };
            let open = !app.get_view_menu_visible();
            app.set_view_menu_visible(open);
            if open {
                // Only one popup is open at a time.
                app.set_sort_menu_visible(false);
                app.set_display_menu_visible(false);
                app.set_density_menu_visible(false);
                app.set_combo_menu_visible(false);
                app.set_theme_menu_visible(false);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_view_selected(move |id| {
            let Some(app) = weak.upgrade() else {
                return;
            };
            let mode = id.as_str().to_string();
            if mode != "list" && mode != "grid" {
                return;
            }
            {
                let mut guard = state.lock().unwrap();
                guard.view_mode = mode.clone();
            }
            app.set_view_mode(mode.as_str().into());
            app.set_view_label(slint::SharedString::from(view_label(&mode)));
            app.set_view_menu_visible(false);
            let views = view_items(&state.lock().unwrap());
            app.set_view_items(slint::ModelRc::new(slint::VecModel::<PopupItem>::from(views)));
            persist_settings(
                &app,
                &state,
                vec![(
                    KEY_VIEW_TYPE,
                    serde_json::json!({
                        "name": mode.as_str(),
                        "title": view_layout_title(&mode),
                    }),
                )],
            );
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_hidden_setting_toggled(move |checked| {
            let Some(app) = weak.upgrade() else {
                return;
            };
            {
                let mut guard = state.lock().unwrap();
                guard.show_hidden = checked;
            }
            app.set_show_hidden_setting(checked);
            persist_settings(
                &app,
                &state,
                vec![(KEY_SHOW_HIDDEN, serde_json::json!(checked))],
            );
            // The display options popup carries the same switch.
            let options = display_items(&state.lock().unwrap());
            app.set_display_items(slint::ModelRc::new(slint::VecModel::<PopupItem>::from(options)));
            refresh_view(&app, &state);
        });
    }

    // ---- info panel visibility (batch 126) ----
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_info_panel_toggled(move |visible| {
            let Some(app) = weak.upgrade() else {
                return;
            };
            persist_settings(
                &app,
                &state,
                vec![(KEY_INFO_PANEL_VISIBLE, serde_json::json!(visible))],
            );
        });
    }

    // ---- search: global search switches (batch 130) ----
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_parallel_scan_toggled(move |checked| {
            let Some(app) = weak.upgrade() else {
                return;
            };
            {
                let mut guard = state.lock().unwrap();
                guard.parallel_scan = checked;
            }
            app.set_parallel_scan_enabled(checked);
            persist_settings(
                &app,
                &state,
                vec![(KEY_GLOBAL_SEARCH_PARALLEL_SCAN, serde_json::json!(checked))],
            );
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_auto_reindex_toggled(move |checked| {
            let Some(app) = weak.upgrade() else {
                return;
            };
            {
                let mut guard = state.lock().unwrap();
                guard.auto_reindex_when_idle = checked;
            }
            app.set_auto_reindex_enabled(checked);
            persist_settings(
                &app,
                &state,
                vec![(KEY_GLOBAL_SEARCH_AUTO_REINDEX, serde_json::json!(checked))],
            );
        });
    }

    // ---- search: global search numeric rows (batch 131) ----
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_scan_depth_changed(move |value| {
            let Some(app) = weak.upgrade() else {
                return;
            };
            let clamped = clamp_scan_depth(value);
            {
                let mut guard = state.lock().unwrap();
                guard.scan_depth = clamped;
            }
            app.set_scan_depth(clamped);
            persist_settings(
                &app,
                &state,
                vec![(KEY_GLOBAL_SEARCH_SCAN_DEPTH, serde_json::json!(clamped))],
            );
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_result_limit_changed(move |value| {
            let Some(app) = weak.upgrade() else {
                return;
            };
            let clamped = clamp_result_limit(value);
            {
                let mut guard = state.lock().unwrap();
                guard.result_limit = clamped;
            }
            app.set_result_limit(clamped);
            persist_settings(
                &app,
                &state,
                vec![(KEY_GLOBAL_SEARCH_RESULT_LIMIT, serde_json::json!(clamped))],
            );
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_auto_scan_period_changed(move |value| {
            let Some(app) = weak.upgrade() else {
                return;
            };
            let clamped = clamp_auto_scan_period_minutes(value);
            {
                let mut guard = state.lock().unwrap();
                guard.auto_scan_period_minutes = clamped;
            }
            app.set_auto_scan_period_minutes(clamped);
            persist_settings(
                &app,
                &state,
                vec![(KEY_GLOBAL_SEARCH_AUTO_SCAN_PERIOD, serde_json::json!(clamped))],
            );
        });
    }

    // ---- storage: drive detection and autoplay (batch 127) ----
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_focus_on_drive_toggled(move |checked| {
            let Some(app) = weak.upgrade() else {
                return;
            };
            {
                let mut guard = state.lock().unwrap();
                guard.focus_on_drive_connected = checked;
            }
            app.set_focus_on_drive_connected(checked);
            persist_settings(
                &app,
                &state,
                vec![(KEY_FOCUS_ON_DRIVE_CONNECTED, serde_json::json!(checked))],
            );
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_open_autoplay(move || {
            let Some(app) = weak.upgrade() else {
                return;
            };
            if open_windows_settings("ms-settings:autoplay") {
                push_toast(
                    &app,
                    &state,
                    "已打开自动播放设置",
                    "ms-settings:autoplay",
                    "success",
                );
            }
            else {
                push_toast(&app, &state, "打开失败", "无法打开自动播放设置", "error");
            }
        });
    }

    // ---- storage: thumbnail cache (batch 128) ----
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_clear_thumbnail_cache(move || {
            let Some(app) = weak.upgrade() else {
                return;
            };
            let Some(base) = app_data_base_directory() else {
                push_toast(&app, &state, "清理失败", "无法解析应用数据目录", "error");
                return;
            };
            match crate::image_thumbnails::clear_thumbnail_cache_in_app_data_dir(&base) {
                Ok(()) => {
                    match thumbnail_cache_stats() {
                        Ok(stats) => {
                            let summary = thumbnail_cache_summary(&stats);
                            app.set_thumbnail_cache_label(summary.as_str().into());
                            push_toast(&app, &state, "已清除缩略图缓存", &summary, "success");
                        }
                        Err(error) => {
                            eprintln!("[native-ui] thumbnail-cache stats failed after clear: {error}");
                            app.set_thumbnail_cache_label(THUMBNAIL_CACHE_UNAVAILABLE.into());
                            push_toast(
                                &app,
                                &state,
                                "已清除缩略图缓存",
                                "缓存已清空",
                                "success",
                            );
                        }
                    }
                }
                Err(error) => {
                    eprintln!("[native-ui] clear-thumbnail-cache failed: {error}");
                    app.set_thumbnail_cache_label(THUMBNAIL_CACHE_UNAVAILABLE.into());
                    push_toast(&app, &state, "清理失败", &error, "error");
                }
            }
        });
    }

    // ---- tabs: default directory (batch 129) ----
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_change_default_directory(move || {
            let Some(app) = weak.upgrade() else {
                return;
            };
            let prefill = {
                let mut guard = state.lock().unwrap();
                guard.dialog_purpose = DialogPurpose::DefaultDirectory;
                let stored = normalize_default_directory(&guard.default_directory);
                if stored.is_empty() {
                    guard.directory.display().to_string()
                }
                else {
                    stored
                }
            };
            app.set_dialog_title(slint::SharedString::from("默认目录"));
            app.set_dialog_message(slint::SharedString::from(
                "输入原生界面启动时要打开的文件夹路径，按 Enter 保存；留空则恢复用户主目录。",
            ));
            app.set_dialog_confirm_label(slint::SharedString::from("保存"));
            // The dialog takes over the window: a path that was typed into the
            // address bar but never confirmed is dropped.
            cancel_combo_draft(&app, &state);
            app.set_dialog_path(prefill.into());
            app.set_dialog_visible(true);
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_reset_default_directory(move || {
            let Some(app) = weak.upgrade() else {
                return;
            };
            save_default_directory(&app, &state, "");
        });
    }

    // ---- keyboard shortcuts (batch 123) ----
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_shortcut_toggled(move |id, checked| {
            let Some(app) = weak.upgrade() else {
                return;
            };
            let Some(index) = SHORTCUT_IDS.iter().position(|entry| *entry == id.as_str()) else {
                return;
            };
            {
                let mut guard = state.lock().unwrap();
                guard.shortcuts[index] = checked;
            }
            match index {
                0 => app.set_kb_back_enabled(checked),
                1 => app.set_kb_forward_enabled(checked),
                2 => app.set_kb_up_enabled(checked),
                3 => app.set_kb_refresh_enabled(checked),
                4 => app.set_kb_select_all_enabled(checked),
                5 => app.set_kb_clear_selection_enabled(checked),
                _ => {}
            }
            persist_settings(
                &app,
                &state,
                vec![(SHORTCUT_SETTING_KEYS[index], serde_json::json!(checked))],
            );
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_shortcut_triggered(move |id| {
            let Some(app) = weak.upgrade() else {
                return;
            };
            if let Some(action) = match id.as_str() {
                "new_folder" => Some("new-folder"),
                "copy" => Some("copy"),
                "cut" => Some("cut"),
                "paste" => Some("paste"),
                "rename" => Some("rename"),
                "delete" => Some("delete"),
                _ => None,
            } {
                execute_local_action(&app, &state, action, "");
                return;
            }
            // A switch that is off makes the key scope reject the key, but the
            // state is checked again so a stale key event cannot fire it.
            let active = {
                let guard = state.lock().unwrap();
                SHORTCUT_IDS
                    .iter()
                    .position(|entry| *entry == id.as_str())
                    .map(|index| guard.shortcuts[index])
                    .unwrap_or(false)
            };
            if !active {
                return;
            }
            match id.as_str() {
                "back" => go_back(&app, &state),
                "forward" => go_forward(&app, &state),
                "up" => go_up(&app, &state),
                "refresh" => refresh_view(&app, &state),
                "select_all" => app.invoke_select_all(),
                "clear_selection" => app.invoke_clear_selection(),
                _ => {}
            }
        });
    }

    // ---- stats and about cards (batch 124) ----
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_open_user_data(move || {
            let Some(app) = weak.upgrade() else {
                return;
            };
            let Some(dir) = user_data_directory() else {
                push_toast(&app, &state, "打开失败", "无法解析数据目录", "error");
                return;
            };
            if !dir.is_dir() {
                push_toast(&app, &state, "打开失败", "数据目录不存在", "error");
                return;
            }
            app.set_active_page("navigator".into());
            navigate_to(&app, &state, &dir);
            push_toast(
                &app,
                &state,
                "已打开数据目录",
                &dir.display().to_string(),
                "success",
            );
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_open_link(move |target| {
            let Some(app) = weak.upgrade() else {
                return;
            };
            let url = target.as_str();
            if !is_allowed_external_url(url) {
                return;
            }
            if open_with_default_app(std::path::Path::new(url)) {
                push_toast(&app, &state, "已打开链接", url, "success");
            }
            else {
                push_toast(&app, &state, "打开失败", url, "error");
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_copy_version_info(move || {
            let Some(app) = weak.upgrade() else {
                return;
            };
            let text = format!("FluxFile {}", env!("CARGO_PKG_VERSION"));
            if copy_to_clipboard(&text) {
                push_toast(&app, &state, "已复制版本信息", text.as_str(), "success");
            }
            else {
                push_toast(&app, &state, "复制失败", "剪贴板不可用", "error");
            }
        });
    }

    // ---- online update check (batch 193) ----
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_check_for_update(move || {
            let Some(app) = weak.upgrade() else {
                return;
            };
            // 已经有一个检查在跑时不再重复发起（避免两个线程同时回写状态）。
            if app.get_update_checking() {
                return;
            }
            start_update_check(&app, &state);
        });
    }

    // ---- quick access page (batch 212) ----
    {
        let weak = ui.as_weak();
        let dashboard_state = dashboard_state.clone();
        ui.on_favorite_category_selected(move |id| {
            if let Some(app) = weak.upgrade() {
                {
                    let mut guard = dashboard_state.lock().unwrap();
                    guard.selected_category = id.to_string();
                }
                refresh_favorite_models(&app, &dashboard_state);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_favorite_activated(move |path| {
            let Some(app) = weak.upgrade() else {
                return;
            };
            let target = std::path::PathBuf::from(path.to_string());
            if target.is_dir() {
                navigate_to(&app, &state, &target);
                app.set_active_page("navigator".into());
                push_toast(&app, &state, "已打开收藏", &path, "success");
            }
            else {
                push_toast(&app, &state, "打开失败", &path, "error");
            }
        });
    }

    // ---- changelog page (batch 190) ----
    {
        let weak = ui.as_weak();
        ui.on_open_changelog(move || {
            if let Some(app) = weak.upgrade() {
                show_changelog_page(&app, 0);
            }
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_changelog_entry_selected(move |index| {
            if let Some(app) = weak.upgrade() {
                let entries = parse_changelog(BUNDLED_CHANGELOG);
                let chosen = if index < 0 { 0usize } else { index as usize };
                apply_changelog_entry(&app, &entries, chosen);
            }
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_changelog_back(move || {
            if let Some(app) = weak.upgrade() {
                app.set_active_page("settings".into());
                app.set_settings_category("about".into());
            }
        });
    }

    // ---- archive browser page (batch 191) ----
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_archive_back(move || {
            let Some(app) = weak.upgrade() else {
                return;
            };
            {
                let mut guard = state.lock().unwrap();
                guard.archive = None;
                // Batch 196: the selection and the pending extraction belong
                // to the archive page that is closed.
                guard.archive_selected = None;
                guard.pending_extract = None;
                // Batch 198: the preview body belongs to the closed page.
                guard.archive_preview = None;
                // Batch 201: so do the password and the pending password
                // action of the archive.
                guard.archive_password = None;
                guard.pending_password = None;
                guard.archive_pending_delete = None;
            }
            app.set_password_dialog_visible(false);
            app.set_archive_selected_index(-1);
            app.set_active_page("navigator".into());
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_archive_up(move || {
            let Some(app) = weak.upgrade() else {
                return;
            };
            let current = { state.lock().unwrap().archive.clone() };
            let Some(current) = current else {
                return;
            };
            if current.inner_path.is_empty() {
                {
                    let mut guard = state.lock().unwrap();
                    guard.archive = None;
                    // Batch 196: the selection belongs to the closed page.
                    guard.archive_selected = None;
                    guard.pending_extract = None;
                    // Batch 198: the preview body belongs to the closed page.
                    guard.archive_preview = None;
                    // Batch 201: the password belongs to the closed page too.
                    guard.archive_password = None;
                    guard.pending_password = None;
                    guard.archive_pending_delete = None;
                }
                app.set_password_dialog_visible(false);
                app.set_archive_selected_index(-1);
                app.set_active_page("navigator".into());
                return;
            }
            let parent = current
                .inner_path
                .rsplit_once('/')
                .map(|(dir, _)| dir.to_string())
                .unwrap_or_default();
            let password = { state.lock().unwrap().archive_password.clone() };
            open_archive_path(
                &app,
                &state,
                current.archive_path,
                parent,
                password.as_deref(),
            );
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        // Batch 195: a double click opens the entry. A folder is entered, a
        // file is shown in the read only preview panel.
        ui.on_archive_entry_open(move |index| {
            let Some(app) = weak.upgrade() else {
                return;
            };
            let entry = {
                let guard = state.lock().unwrap();
                guard
                    .archive
                    .as_ref()
                    .and_then(|browse| browse.entries.get(index as usize).cloned())
            };
            let Some(entry) = entry else {
                return;
            };
            if !entry.is_dir {
                open_archive_preview(&app, &state, &entry);
                return;
            }
            let (archive_path, inner) = {
                let guard = state.lock().unwrap();
                match guard.archive.as_ref() {
                    Some(browse) => (browse.archive_path.clone(), browse.inner_path.clone()),
                    None => return,
                }
            };
            let next = if inner.is_empty() {
                entry.name.to_string()
            }
            else {
                format!("{inner}/{}", entry.name)
            };
            let password = { state.lock().unwrap().archive_password.clone() };
            if open_archive_path(&app, &state, archive_path, next, password.as_deref()) {
                app.set_active_page("archive".into());
            }
        });
    }
    {
        // Batch 195: the preview panel is closed; the listing stays as it is.
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_archive_preview_close(move || {
            if let Some(app) = weak.upgrade() {
                app.set_archive_preview_visible(false);
                app.set_archive_preview_page(0);
                app.set_archive_preview_page_count(1);
                app.set_archive_preview_page_label("".into());
            }
            // Batch 198: the decoded body is dropped with the panel.
            state.lock().unwrap().archive_preview = None;
        });
    }
    {
        // Batch 198: turn to another page of the preview body. The body was
        // decoded once, so only the page is cut again.
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_archive_preview_page_set(move |page| {
            let Some(app) = weak.upgrade() else {
                return;
            };
            let content = { state.lock().unwrap().archive_preview.clone() };
            let Some(content) = content else {
                return;
            };
            let page = page.max(0) as usize;
            let preview = crate::archive::preview::paginate(&content, page);
            apply_archive_preview(&app, &preview);
        });
    }
    {
        // Batch 196: a single click selects a row of the archive listing; the
        // selection is what the extraction writes.
        let state = state.clone();
        ui.on_archive_entry_select(move |index| {
            let inner = {
                let guard = state.lock().unwrap();
                guard
                    .archive
                    .as_ref()
                    .and_then(|browse| browse.entries.get(index as usize))
                    .and_then(archive_row_inner_path)
            };
            state.lock().unwrap().archive_selected = inner;
        });
    }
    {
        // Batch 204: rename the selected entry inside the archive. The shared
        // name dialog collects the new name; the write happens on confirm.
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_archive_entry_rename(move || {
            let Some(app) = weak.upgrade() else {
                return;
            };
            let target = {
                let guard = state.lock().unwrap();
                match guard.archive.as_ref() {
                    Some(browse) => guard
                        .archive_selected
                        .clone()
                        .map(|inner_path| (browse.archive_path.clone(), inner_path)),
                    None => None,
                }
            };
            let Some((archive_path, inner_path)) = target else {
                push_toast(
                    &app,
                    &state,
                    "未选择条目",
                    "请先在列表中选中要重命名的条目。",
                    "info",
                );
                return;
            };
            let leaf = inner_path
                .rsplit('/')
                .next()
                .unwrap_or(inner_path.as_str())
                .to_string();
            state.lock().unwrap().local_name_operation =
                Some(LocalNameOperation::ArchiveRename {
                    archive_path,
                    inner_path,
                });
            app.set_local_name_title("重命名归档条目".into());
            app.set_local_name_value(leaf.into());
            app.set_local_name_error("".into());
            app.set_local_name_open(true);
        });
    }
    {
        // Batch 205: create a new folder inside the archive. The folder is
        // created in the archive folder the page is showing (the archive root
        // when the page is at the top); the write happens on confirm.
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_archive_entry_new_folder(move || {
            let Some(app) = weak.upgrade() else {
                return;
            };
            let target = {
                let guard = state.lock().unwrap();
                guard
                    .archive
                    .as_ref()
                    .map(|browse| (browse.archive_path.clone(), browse.inner_path.clone()))
            };
            let Some((archive_path, parent_inner)) = target else {
                push_toast(
                    &app,
                    &state,
                    "未打开归档",
                    "请先打开一个归档再新建目录。",
                    "info",
                );
                return;
            };
            state.lock().unwrap().local_name_operation =
                Some(LocalNameOperation::ArchiveMkdir {
                    archive_path,
                    parent_inner,
                });
            app.set_local_name_title("新建归档目录".into());
            app.set_local_name_value("".into());
            app.set_local_name_error("".into());
            app.set_local_name_open(true);
        });
    }
    {
        // Batch 204: delete the selected entry inside the archive. The shared
        // confirmation asks first; the write happens on confirm.
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_archive_entry_delete(move || {
            let Some(app) = weak.upgrade() else {
                return;
            };
            let target = {
                let guard = state.lock().unwrap();
                let archive_path = match guard.archive.as_ref() {
                    Some(browse) => browse.archive_path.clone(),
                    None => return,
                };
                let Some(inner_path) = guard.archive_selected.clone() else {
                    return;
                };
                let row = guard.archive.as_ref().and_then(|browse| {
                    browse
                        .entries
                        .iter()
                        .find(|entry| {
                            archive_row_inner_path(entry).as_deref()
                                == Some(inner_path.as_str())
                        })
                        .map(|entry| (entry.name.to_string(), entry.is_dir))
                });
                row.map(|(name, is_dir)| (archive_path, inner_path, name, is_dir))
            };
            let Some((archive_path, inner_path, name, is_dir)) = target else {
                push_toast(
                    &app,
                    &state,
                    "未选择条目",
                    "请先在列表中选中要删除的条目。",
                    "info",
                );
                return;
            };
            state.lock().unwrap().archive_pending_delete = Some(ArchivePendingDelete {
                archive_path,
                inner_path,
                name: name.clone(),
            });
            app.set_archive_delete_name(name.into());
            app.set_archive_delete_is_dir(is_dir);
            app.set_archive_delete_open(true);
        });
    }
    {
        // Batch 204: the delete confirmation of the archive page.
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_archive_delete_confirmed(move || {
            let Some(app) = weak.upgrade() else {
                return;
            };
            app.set_archive_delete_open(false);
            let pending = { state.lock().unwrap().archive_pending_delete.take() };
            let Some(pending) = pending else {
                return;
            };
            if let Err(message) = crate::archive::write::delete_archive_entry(
                std::path::Path::new(&pending.archive_path),
                &pending.inner_path,
            ) {
                push_toast(&app, &state, "删除失败", &message, "error");
                return;
            }
            let (current_inner, password) = {
                let mut guard = state.lock().unwrap();
                let current_inner = guard
                    .archive
                    .as_ref()
                    .filter(|browse| {
                        browse.archive_path.as_str() == pending.archive_path.as_str()
                    })
                    .map(|browse| browse.inner_path.clone())
                    .unwrap_or_default();
                (current_inner, guard.archive_password.clone())
            };
            // Batch 206: deleting the last entry of an implicit folder
            // removes the folder itself, so the reload falls back to the
            // nearest existing parent instead of failing with a toast.
            if reopen_archive_after_write(
                &app,
                &state,
                &pending.archive_path,
                &current_inner,
                password.as_deref(),
            ) {
                app.set_active_page("archive".into());
            }
            push_toast(&app, &state, "已删除", &pending.name, "success");
        });
    }
    {
        // Batch 204: the delete confirmation is declined; nothing is written.
        let state = state.clone();
        ui.on_archive_delete_cancelled(move || {
            state.lock().unwrap().archive_pending_delete = None;
        });
    }
    {
        // Batch 196: the "extract to..." button opens the shared path dialog.
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_archive_extract_to_dialog(move || {
            let Some(app) = weak.upgrade() else {
                return;
            };
            open_archive_extract_target_dialog(&app, &state);
        });
    }
    {
        // Batch 196: the "extract into a folder with the same name" button.
        // It always writes the whole archive.
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_archive_extract_same_folder(move || {
            let Some(app) = weak.upgrade() else {
                return;
            };
            let archive_path = {
                let guard = state.lock().unwrap();
                match guard.archive.as_ref() {
                    Some(browse) => browse.archive_path.clone(),
                    None => return,
                }
            };
            let password = { state.lock().unwrap().archive_password.clone() };
            let pending = PendingExtract {
                destination: archive_same_name_dir(&archive_path),
                archive_path,
                inner_paths: Vec::new(),
                password,
            };
            plan_archive_extract(&app, &state, pending);
        });
    }
    {
        // Batch 196: the overwrite confirmation of the archive page.
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_archive_extract_confirm_accept(move || {
            let Some(app) = weak.upgrade() else {
                return;
            };
            app.set_archive_extract_confirm_visible(false);
            run_archive_extract(&app, &state);
        });
    }
    {
        // Batch 196: the overwrite confirmation is declined; nothing is
        // written.
        let weak = ui.as_weak();
        ui.on_archive_extract_confirm_cancel(move || {
            if let Some(app) = weak.upgrade() {
                app.set_archive_extract_confirm_visible(false);
            }
        });
    }
    {
        // Batch 201: the password dialog of an encrypted archive.
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_password_dialog_confirm(move |password| {
            let Some(app) = weak.upgrade() else {
                return;
            };
            confirm_archive_password(&app, &state, password.as_str());
        });
    }
    {
        // Batch 201: the password dialog is declined; nothing is retried.
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_password_dialog_cancel(move || {
            if let Some(app) = weak.upgrade() {
                app.set_password_dialog_visible(false);
                app.set_password_dialog_error("".into());
                app.set_password_dialog_input("".into());
            }
            state.lock().unwrap().pending_password = None;
        });
    }

    // ---- drive hover panel (batch 152) ----
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_drive_clicked(move |path| {
            if let Some(app) = weak.upgrade() {
                open_drive(&app, &state, path.as_str());
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        // The native shell has no tab strip yet, so a middle click opens the
        // drive in the navigator page, same as the left click.
        ui.on_drive_middle_clicked(move |path| {
            if let Some(app) = weak.upgrade() {
                open_drive(&app, &state, path.as_str());
            }
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_drives_close_requested(move || {
            if let Some(app) = weak.upgrade() {
                app.set_drives_panel_open(false);
            }
        });
    }

    // ---- personal hover panel (batch 153) ----
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_personal_clicked(move |path| {
            if let Some(app) = weak.upgrade() {
                open_personal_directory(&app, &state, path.as_str());
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        // The native shell has no tab strip yet, so a middle click opens the
        // directory in the navigator page, same as the left click.
        ui.on_personal_middle_clicked(move |path| {
            if let Some(app) = weak.upgrade() {
                open_personal_directory(&app, &state, path.as_str());
            }
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_personal_close_requested(move || {
            if let Some(app) = weak.upgrade() {
                app.set_personal_panel_open(false);
            }
        });
    }

    // ---- remote hover panel and remote page (batch 154) ----
    {
        let weak = ui.as_weak();
        let state = state.clone();
        let remote_state = remote_state.clone();
        ui.on_remote_clicked(move |id| {
            if let Some(app) = weak.upgrade() {
                open_remote_directory(&app, &state, &remote_state, id.as_str(), None);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        let remote_state = remote_state.clone();
        // The native shell has no tab strip yet, so a middle click opens the
        // connection in the remote page, same as the left click.
        ui.on_remote_middle_clicked(move |id| {
            if let Some(app) = weak.upgrade() {
                open_remote_directory(&app, &state, &remote_state, id.as_str(), None);
            }
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_remote_settings_clicked(move || {
            if let Some(app) = weak.upgrade() {
                app.set_remote_panel_open(false);
                app.set_active_page("remote".into());
            }
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_remote_add_clicked(move || {
            if let Some(app) = weak.upgrade() {
                app.set_remote_panel_open(false);
                app.set_active_page("remote".into());
                // Batch 155: the "＋" button of the remote page opens the
                // form of a new connection.
                open_remote_form_new(&app);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_remote_form_edit_requested(move |id| {
            let Some(app) = weak.upgrade() else {
                return;
            };
            let Some(data_dir) = user_data_directory() else {
                return;
            };
            if let Err(message) = open_remote_form_edit(&app, &data_dir, id.as_str()) {
                push_toast(&app, &state, "无法编辑这条连接", &message, "error");
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_remote_form_save(move || {
            let Some(app) = weak.upgrade() else {
                return;
            };
            let Some(data_dir) = user_data_directory() else {
                return;
            };
            let Some(app_data_dir) = app_data_base_directory() else {
                push_toast(&app, &state, "保存失败", "找不到应用数据目录。", "error");
                return;
            };
            save_remote_form(&app, &state, &data_dir, &app_data_dir);
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_remote_form_cancel(move || {
            if let Some(app) = weak.upgrade() {
                app.set_remote_form_error("".into());
                app.set_remote_form_password("".into());
                app.set_remote_form_clear_password(false);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_remote_delete_requested(move |id| {
            let Some(app) = weak.upgrade() else {
                return;
            };
            let Some(data_dir) = user_data_directory() else {
                return;
            };
            if let Err(message) = open_remote_delete_confirm(&app, &data_dir, id.as_str()) {
                push_toast(&app, &state, "无法删除这条连接", &message, "error");
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_remote_delete_confirmed(move || {
            let Some(app) = weak.upgrade() else {
                return;
            };
            let Some(data_dir) = user_data_directory() else {
                return;
            };
            let Some(app_data_dir) = app_data_base_directory() else {
                push_toast(&app, &state, "删除失败", "找不到应用数据目录。", "error");
                return;
            };
            confirm_remote_delete(&app, &state, &data_dir, &app_data_dir);
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_remote_delete_cancelled(move || {
            if let Some(app) = weak.upgrade() {
                app.set_remote_delete_id("".into());
                app.set_remote_delete_name("".into());
            }
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_remote_network_clicked(move || {
            // Batch 165: the "网络驱动器" item of the remote hover panel opens
            // the remote category of the settings page, where the drives are
            // listed and mounted.
            if let Some(app) = weak.upgrade() {
                app.set_remote_panel_open(false);
                app.set_active_page("settings".into());
                app.set_settings_category("remote".into());
                refresh_known_hosts(&app);
                refresh_drive_models(&app);
            }
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_remote_close_requested(move || {
            if let Some(app) = weak.upgrade() {
                app.set_remote_panel_open(false);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        let remote_state = remote_state.clone();
        ui.on_remote_connection_activated(move |id| {
            if let Some(app) = weak.upgrade() {
                open_remote_directory(&app, &state, &remote_state, id.as_str(), None);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        let remote_state = remote_state.clone();
        ui.on_remote_entry_activated(move |path| {
            if let Some(app) = weak.upgrade() {
                open_remote_entry(&app, &state, &remote_state, path.as_str());
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        let remote_state = remote_state.clone();
        ui.on_remote_refresh_requested(move || {
            let Some(app) = weak.upgrade() else {
                return;
            };
            let (connection_id, path) = {
                let guard = remote_state.lock().unwrap();
                (guard.connection_id.clone(), guard.path.clone())
            };
            if connection_id.is_empty() {
                push_toast(
                    &app,
                    &state,
                    "还没有打开连接",
                    "先选一个远程连接，再刷新它的目录。",
                    "info",
                );
                return;
            }
            open_remote_directory(&app, &state, &remote_state, &connection_id, Some(&path));
        });
    }

    // ---- remote write operations (batch 156) ----
    {
        let weak = ui.as_weak();
        ui.on_remote_entry_selected(move |path| {
            if let Some(app) = weak.upgrade() {
                app.set_remote_selected_path(path.into());
            }
        });
    }
    {
        let weak = ui.as_weak();
        let remote_state = remote_state.clone();
        ui.on_remote_new_dir_requested(move || {
            let Some(app) = weak.upgrade() else {
                return;
            };
            let pending = {
                let mut guard = remote_state.lock().unwrap();
                let connection_id = guard.connection_id.clone();
                let parent = guard.path.clone();
                if connection_id.is_empty() {
                    None
                }
                else {
                    let pending = PendingRemoteWrite::NewDir { connection_id, parent };
                    guard.pending = Some(pending.clone());
                    Some(pending)
                }
            };
            if pending.is_none() {
                return;
            }
            app.set_remote_name_title("新建目录".into());
            app.set_remote_name_value("".into());
            app.set_remote_name_error("".into());
            app.set_remote_name_open(true);
        });
    }
    {
        let weak = ui.as_weak();
        let remote_state = remote_state.clone();
        ui.on_remote_rename_requested(move || {
            let Some(app) = weak.upgrade() else {
                return;
            };
            let selected = app.get_remote_selected_path().to_string();
            if selected.is_empty() {
                return;
            }
            let Some((connection_id, remote_path)) = split_remote_url(&selected) else {
                return;
            };
            let Ok((parent, name)) = crate::remote::split_remote_parent_and_name(&remote_path)
            else {
                return;
            };
            {
                let mut guard = remote_state.lock().unwrap();
                guard.pending = Some(PendingRemoteWrite::Rename {
                    connection_id,
                    from_path: remote_path,
                    name: name.clone(),
                    parent,
                });
            }
            app.set_remote_name_title("重命名".into());
            app.set_remote_name_value(name.into());
            app.set_remote_name_error("".into());
            app.set_remote_name_open(true);
        });
    }
    {
        let weak = ui.as_weak();
        let remote_state = remote_state.clone();
        ui.on_remote_delete_entry_requested(move || {
            let Some(app) = weak.upgrade() else {
                return;
            };
            let selected = app.get_remote_selected_path().to_string();
            if selected.is_empty() {
                return;
            }
            let Some(row) = remote_selected_row(&remote_state, &selected) else {
                return;
            };
            app.set_remote_entry_delete_name(row.name.into());
            // Batch 168: a folder is removed with everything inside it, so
            // the confirmation has to say so.
            app.set_remote_entry_delete_is_dir(row.is_dir);
            app.set_remote_entry_delete_open(true);
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        let remote_state = remote_state.clone();
        ui.on_remote_name_confirmed(move || {
            let Some(app) = weak.upgrade() else {
                return;
            };
            let value = app.get_remote_name_value().to_string();
            // The name is checked locally: an illegal name must not cost a
            // second on the network.
            if let Err(error) = crate::remote::validate_remote_entry_name(&value) {
                app.set_remote_name_error(error.message.clone().into());
                return;
            }
            let pending = {
                let mut guard = remote_state.lock().unwrap();
                guard.pending.take()
            };
            let Some(pending) = pending else {
                return;
            };
            let (connection_id, parent, action) = match pending {
                PendingRemoteWrite::NewDir { connection_id, parent } => {
                    let remote_path = crate::remote::join_remote_parent_and_name(&parent, &value);
                    (
                        connection_id,
                        parent,
                        RemoteWriteAction::MakeDir { remote_path },
                    )
                }
                PendingRemoteWrite::Rename {
                    connection_id,
                    from_path,
                    name: _,
                    parent,
                } => (
                    connection_id,
                    parent,
                    RemoteWriteAction::Rename {
                        from_path,
                        new_name: value,
                    },
                ),
            };
            let Some(protocol) = remote_connection_protocol(&connection_id) else {
                push_toast(&app, &state, "操作失败", "找不到这条远程连接的协议。", "error");
                return;
            };
            let Some(user_data_dir) = user_data_directory() else {
                push_toast(&app, &state, "操作失败", "找不到用户数据目录。", "error");
                return;
            };
            let Some(app_data_dir) = app_data_base_directory() else {
                push_toast(&app, &state, "操作失败", "找不到应用数据目录。", "error");
                return;
            };
            app.set_remote_name_open(false);
            app.set_remote_name_error("".into());
            let request = RemoteWriteRequest {
                connection_id,
                reload_path: parent,
                action,
            };
            run_remote_write(
                &app,
                &state,
                &remote_state,
                request,
                protocol,
                user_data_dir,
                app_data_dir,
            );
        });
    }
    {
        let weak = ui.as_weak();
        let remote_state = remote_state.clone();
        ui.on_remote_name_cancelled(move || {
            if let Some(app) = weak.upgrade() {
                app.set_remote_name_error("".into());
            }
            let mut guard = remote_state.lock().unwrap();
            guard.pending = None;
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        let remote_state = remote_state.clone();
        ui.on_remote_entry_delete_confirmed(move || {
            let Some(app) = weak.upgrade() else {
                return;
            };
            let selected = app.get_remote_selected_path().to_string();
            let Some((connection_id, remote_path)) = split_remote_url(&selected) else {
                return;
            };
            let Ok((parent, _name)) = crate::remote::split_remote_parent_and_name(&remote_path)
            else {
                return;
            };
            let is_dir = remote_selected_row(&remote_state, &selected)
                .map(|row| row.is_dir)
                .unwrap_or(false);
            let Some(protocol) = remote_connection_protocol(&connection_id) else {
                push_toast(&app, &state, "删除失败", "找不到这条远程连接的协议。", "error");
                return;
            };
            let Some(user_data_dir) = user_data_directory() else {
                push_toast(&app, &state, "删除失败", "找不到用户数据目录。", "error");
                return;
            };
            let Some(app_data_dir) = app_data_base_directory() else {
                push_toast(&app, &state, "删除失败", "找不到应用数据目录。", "error");
                return;
            };
            app.set_remote_entry_delete_open(false);
            app.set_remote_entry_delete_is_dir(false);
            let request = RemoteWriteRequest {
                connection_id,
                reload_path: parent,
                action: RemoteWriteAction::Remove { remote_path, is_dir },
            };
            run_remote_write(
                &app,
                &state,
                &remote_state,
                request,
                protocol,
                user_data_dir,
                app_data_dir,
            );
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_remote_entry_delete_cancelled(move || {
            if let Some(app) = weak.upgrade() {
                app.set_remote_entry_delete_name("".into());
                app.set_remote_entry_delete_is_dir(false);
            }
        });
    }

    // ---- remote transfers (batch 157) ----
    {
        let weak = ui.as_weak();
        let state = state.clone();
        let remote_state = remote_state.clone();
        ui.on_remote_upload_requested(move || {
            let Some(app) = weak.upgrade() else {
                return;
            };
            let (connection_id, remote_dir) = {
                let guard = remote_state.lock().unwrap();
                (guard.connection_id.clone(), guard.path.clone())
            };
            if connection_id.is_empty() {
                push_toast(
                    &app,
                    &state,
                    "上传失败",
                    "先选一个远程连接，再上传文件。",
                    "error",
                );
                return;
            }
            let Some(protocol) = remote_connection_protocol(&connection_id) else {
                push_toast(&app, &state, "上传失败", "找不到这条远程连接的协议。", "error");
                return;
            };
            let Some(user_data_dir) = user_data_directory() else {
                push_toast(&app, &state, "上传失败", "找不到用户数据目录。", "error");
                return;
            };
            let Some(app_data_dir) = app_data_base_directory() else {
                push_toast(&app, &state, "上传失败", "找不到应用数据目录。", "error");
                return;
            };

            app.set_remote_progress_text("正在选择要上传的文件…".into());
            app.set_remote_transfer_running(true);

            let state_for_pick = state.clone();
            let remote_state_for_pick = remote_state.clone();
            pick_paths_in_background(
                &app,
                &state,
                false,
                "上传失败",
                move |app, paths| {
                    let request = RemoteTransferRequest {
                        direction: RemoteTransferDirection::Upload,
                        connection_id: connection_id.clone(),
                        remote_dir: remote_dir.clone(),
                        remote_path: String::new(),
                        local_paths: paths,
                        local_dir: std::path::PathBuf::new(),
                    };
                    run_remote_transfer(
                        app,
                        &state_for_pick,
                        &remote_state_for_pick,
                        request,
                        protocol,
                        user_data_dir.clone(),
                        app_data_dir.clone(),
                    );
                },
            );
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        let remote_state = remote_state.clone();
        ui.on_remote_download_requested(move || {
            let Some(app) = weak.upgrade() else {
                return;
            };
            let selected = app.get_remote_selected_path().to_string();
            if selected.is_empty() {
                push_toast(
                    &app,
                    &state,
                    "下载失败",
                    "先选中一个条目，再下载它。",
                    "error",
                );
                return;
            }
            let Some((connection_id, remote_path)) = split_remote_url(&selected) else {
                push_toast(&app, &state, "下载失败", "这个条目不是远程文件。", "error");
                return;
            };
            let Some(protocol) = remote_connection_protocol(&connection_id) else {
                push_toast(&app, &state, "下载失败", "找不到这条远程连接的协议。", "error");
                return;
            };
            let Some(user_data_dir) = user_data_directory() else {
                push_toast(&app, &state, "下载失败", "找不到用户数据目录。", "error");
                return;
            };
            let Some(app_data_dir) = app_data_base_directory() else {
                push_toast(&app, &state, "下载失败", "找不到应用数据目录。", "error");
                return;
            };

            app.set_remote_progress_text("正在选择下载位置…".into());
            app.set_remote_transfer_running(true);

            let state_for_pick = state.clone();
            let remote_state_for_pick = remote_state.clone();
            pick_paths_in_background(
                &app,
                &state,
                true,
                "下载失败",
                move |app, folders| {
                    let Some(local_dir) = folders.into_iter().next() else {
                        return;
                    };
                    let request = RemoteTransferRequest {
                        direction: RemoteTransferDirection::Download,
                        connection_id: connection_id.clone(),
                        remote_dir: String::new(),
                        remote_path: remote_path.clone(),
                        local_paths: Vec::new(),
                        local_dir,
                    };
                    run_remote_transfer(
                        app,
                        &state_for_pick,
                        &remote_state_for_pick,
                        request,
                        protocol,
                        user_data_dir.clone(),
                        app_data_dir.clone(),
                    );
                },
            );
        });
    }

    // ---- remote transfer cancel + conflict dialog (batch 158) ----
    {
        let weak = ui.as_weak();
        let remote_state = remote_state.clone();
        ui.on_remote_transfer_cancel_requested(move || {
            let Some(app) = weak.upgrade() else {
                return;
            };
            let token = {
                let guard = remote_state.lock().unwrap();
                guard.transfer_cancel.clone()
            };
            if let Some(token) = token {
                token.cancel();
                app.set_remote_progress_text("正在取消…".into());
            }
        });
    }
    {
        let weak = ui.as_weak();
        let remote_state = remote_state.clone();
        ui.on_remote_conflict_skip(move || {
            if let Some(app) = weak.upgrade() {
                answer_remote_conflict(&app, &remote_state, crate::remote::ConflictDecision::Skip);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let remote_state = remote_state.clone();
        ui.on_remote_conflict_overwrite(move || {
            if let Some(app) = weak.upgrade() {
                answer_remote_conflict(
                    &app,
                    &remote_state,
                    crate::remote::ConflictDecision::Overwrite,
                );
            }
        });
    }
    {
        let weak = ui.as_weak();
        let remote_state = remote_state.clone();
        ui.on_remote_conflict_overwrite_all(move || {
            if let Some(app) = weak.upgrade() {
                answer_remote_conflict(
                    &app,
                    &remote_state,
                    crate::remote::ConflictDecision::OverwriteAll,
                );
            }
        });
    }
    {
        let weak = ui.as_weak();
        let remote_state = remote_state.clone();
        ui.on_remote_conflict_cancelled(move || {
            let Some(app) = weak.upgrade() else {
                return;
            };
            let token = {
                let guard = remote_state.lock().unwrap();
                guard.transfer_cancel.clone()
            };
            if let Some(token) = token {
                token.cancel();
                app.set_remote_progress_text("正在取消…".into());
            }
            answer_remote_conflict(&app, &remote_state, crate::remote::ConflictDecision::Cancel);
        });
    }

    // ---- host key trust and trusted hosts (batch 162) ----
    {
        let weak = ui.as_weak();
        let state = state.clone();
        let remote_state = remote_state.clone();
        ui.on_remote_hostkey_confirmed(move || {
            if let Some(app) = weak.upgrade() {
                confirm_remote_hostkey(&app, &state, &remote_state);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let remote_state = remote_state.clone();
        ui.on_remote_hostkey_cancelled(move || {
            if let Some(app) = weak.upgrade() {
                clear_hostkey_dialog(&app, &remote_state);
            }
        });
    }
    {
        // Batch 170: dismissing the partial-removal list clears it and
        // closes the dialog; the warning toast stays until its own timeout.
        let weak = ui.as_weak();
        ui.on_remote_remove_failures_dismissed(move || {
            if let Some(app) = weak.upgrade() {
                app.set_remote_remove_failures_open(false);
                app.set_remote_remove_failures(slint::ModelRc::new(
                    slint::VecModel::<RemoteRemoveFailureItem>::from(Vec::new()),
                ));
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_known_host_forget(move |host, port, kind| {
            if let Some(app) = weak.upgrade() {
                forget_known_host(&app, &state, host.as_str(), port, kind.as_str());
            }
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_known_hosts_refresh(move || {
            if let Some(app) = weak.upgrade() {
                refresh_known_hosts(&app);
            }
        });
    }
    // ---- extensions and experimental settings cards (batch 188) ----
    {
        let weak = ui.as_weak();
        ui.on_extensions_refresh(move || {
            if let Some(app) = weak.upgrade() {
                refresh_extensions(&app);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_open_extensions_dir(move || {
            if let Some(app) = weak.upgrade() {
                open_extensions_directory(&app, &state);
            }
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_experimental_status_refresh(move || {
            if let Some(app) = weak.upgrade() {
                refresh_experimental_status(&app);
            }
        });
    }
    // ---- extension detail page (batch 192) ----
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_extension_selected(move |id| {
            if let Some(app) = weak.upgrade() {
                show_extension_page(&app, &state, id.as_str());
            }
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_extension_back(move || {
            if let Some(app) = weak.upgrade() {
                app.set_active_page("settings".into());
                app.set_settings_category("extensions".into());
            }
        });
    }

    // ---- network drives (batch 165) ----
    {
        let weak = ui.as_weak();
        ui.on_network_drives_refresh(move || {
            if let Some(app) = weak.upgrade() {
                refresh_drive_models(&app);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_network_drive_unmount(move |path, mount_point| {
            if let Some(app) = weak.upgrade() {
                unmount_network_drive(&app, &state, path.to_string(), mount_point.to_string());
            }
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_network_mount_open(move || {
            if let Some(app) = weak.upgrade() {
                open_network_mount(&app);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_network_mount_save(move || {
            if let Some(app) = weak.upgrade() {
                save_network_mount(&app, &state);
            }
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_network_mount_cancel(move || {
            if let Some(app) = weak.upgrade() {
                app.set_network_mount_error("".into());
                app.set_network_mount_password("".into());
            }
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_network_mount_scan_requested(move || {
            if let Some(app) = weak.upgrade() {
                start_network_scan(&app);
            }
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_network_share_picked(move |host, share| {
            if let Some(app) = weak.upgrade() {
                network_share_picked(&app, host.as_str(), share.as_str());
            }
        });
    }

    // ---- overlay wiring (batch 118) ----
    {
        let weak = ui.as_weak();
        ui.on_context_menu_requested(move |path, x, y| {
            let Some(app) = weak.upgrade() else {
                return;
            };
            app.set_menu_target(path);
            app.set_menu_x(x);
            app.set_menu_y(y);
            app.set_menu_visible(true);
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_toast_dismissed(move |id| {
            if let Some(app) = weak.upgrade() {
                dismiss_toast(&app, &state, id);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_menu_action(move |action, target| {
            if let Some(app) = weak.upgrade() {
                handle_menu_action(&app, &state, action.as_str(), target.as_str());
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_dialog_confirm(move |path| {
            let Some(app) = weak.upgrade() else {
                return;
            };
            let purpose = { state.lock().unwrap().dialog_purpose };
            if purpose == DialogPurpose::ExtractTarget {
                // Batch 196: the archive extraction keeps the dialog open when
                // the target folder cannot be used, so the path can be fixed.
                confirm_archive_extract_target(&app, &state, path.as_str());
                return;
            }
            app.set_dialog_visible(false);
            if purpose == DialogPurpose::DefaultDirectory {
                save_default_directory(&app, &state, path.as_str());
                return;
            }
            let trimmed = path.trim();
            if trimmed.is_empty() {
                return;
            }
            // The same rule as the address box: a relative name is resolved
            // against the directory the browser shows.
            let raw = std::path::PathBuf::from(trimmed);
            let has_drive_prefix = matches!(
                raw.components().next(),
                Some(std::path::Component::Prefix(_))
            );
            let target = if raw.is_absolute() || has_drive_prefix {
                raw
            } else {
                let base = { state.lock().unwrap().directory.clone() };
                base.join(raw)
            };
            if target.is_dir() {
                navigate_to(&app, &state, &target);
                push_toast(&app, &state, "已打开文件夹", trimmed, "success");
            }
            else {
                push_toast(&app, &state, "打开失败", "目录不存在", "error");
            }
        });
    }
    // ---- batch 186: toolbar callbacks, local file dialogs, global search ----
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_toolbar_share_clicked(move || {
            let Some(app) = weak.upgrade() else {
                return;
            };
            let directory = { state.lock().unwrap().directory.clone() };
            let directory_text = directory.to_string_lossy().to_string();
            if copy_to_clipboard(&directory_text) {
                push_toast(&app, &state, "已复制当前路径", &directory_text, "success");
            } else {
                push_toast(&app, &state, "分享失败", "剪贴板不可用", "error");
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_toolbar_status_center_clicked(move || {
            let Some(app) = weak.upgrade() else {
                return;
            };
            let directory = { state.lock().unwrap().directory.clone() };
            let description = format!(
                "当前目录：{} · 共 {} 项 · 已选 {} 项",
                directory.display(),
                app.get_total_count(),
                app.get_selected_count()
            );
            push_toast(&app, &state, "状态中心", &description, "info");
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_toolbar_search_clicked(move || {
            if let Some(app) = weak.upgrade() {
                app.set_active_page(slint::SharedString::from("search"));
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_local_name_confirmed(move || {
            if let Some(app) = weak.upgrade() {
                confirm_local_name(&app, &state);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_local_name_cancelled(move || {
            if let Some(app) = weak.upgrade() {
                state.lock().unwrap().local_name_operation = None;
                app.set_local_name_error(slint::SharedString::new());
                app.set_local_name_open(false);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_local_delete_confirmed(move || {
            if let Some(app) = weak.upgrade() {
                confirm_local_delete(&app, &state);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_local_delete_cancelled(move || {
            if let Some(app) = weak.upgrade() {
                state.lock().unwrap().pending_delete.clear();
                app.set_local_delete_open(false);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_search_query_submitted(move |query| {
            if let Some(app) = weak.upgrade() {
                run_global_search(&app, &state, query.as_str().to_string());
            }
        });
    }
    {
        let weak = ui.as_weak();
        let state = state.clone();
        ui.on_search_result_activated(move |path| {
            if let Some(app) = weak.upgrade() {
                activate_search_result(&app, &state, path.as_str());
            }
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_search_close_requested(move || {
            if let Some(app) = weak.upgrade() {
                app.set_active_page(slint::SharedString::from("navigator"));
            }
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_search_cancel_requested(move || {
            if let Some(app) = weak.upgrade() {
                app.set_active_page(slint::SharedString::from("navigator"));
            }
        });
    }

    // ---- drive connection detection (batch 127) ----
    // The drive roots are polled rather than listening for device
    // notifications: a new root exists as soon as the drive is mounted (or a
    // `subst` mapping is created). The initial set never fires.
    {
        let weak = ui.as_weak();
        let state = state.clone();
        std::thread::spawn(move || {
            let mut known = read_drive_roots();
            loop {
                std::thread::sleep(std::time::Duration::from_millis(1500));
                let current = read_drive_roots();
                let added: Vec<String> = current
                    .iter()
                    .filter(|root| !known.contains(root))
                    .cloned()
                    .collect();
                known = current;
                if added.is_empty() {
                    continue;
                }
                let should_focus = state.lock().unwrap().focus_on_drive_connected;
                let message = added.join("、");
                eprintln!("[native-ui] drive-connected: {message} focus={should_focus}");
                let weak = weak.clone();
                let state = state.clone();
                let _ = slint::invoke_from_event_loop(move || {
                    let Some(app) = weak.upgrade() else {
                        return;
                    };
                    let focused = should_focus && focus_app_window();
                    let description = if focused {
                        format!("{message} · 已聚焦窗口")
                    }
                    else if should_focus {
                        format!("{message} · 聚焦窗口失败")
                    }
                    else {
                        message.clone()
                    };
                    push_toast(&app, &state, "检测到新驱动器", description.as_str(), "info");
                });
            }
        });
    }

    if let Err(error) = ui.run() {
        eprintln!("[native-ui] event loop error: {error}");
    }
}

#[cfg(target_os = "windows")]
fn begin_window_drag() {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::ReleaseCapture;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        FindWindowW, GetForegroundWindow, SendMessageW, HTCAPTION, WM_NCLBUTTONDOWN,
    };

    unsafe {
        let title: Vec<u16> = "FluxFile\0".encode_utf16().collect();
        let mut hwnd = FindWindowW(std::ptr::null(), title.as_ptr());
        if hwnd.is_null() {
            hwnd = GetForegroundWindow();
        }
        if !hwnd.is_null() {
            ReleaseCapture();
            SendMessageW(hwnd, WM_NCLBUTTONDOWN, HTCAPTION as usize, 0);
        }
    }
}

#[cfg(not(target_os = "windows"))]
fn begin_window_drag() {
    // Window dragging on non-Windows targets is not wired up in this batch.
}

/// Batch 190: the changelog that ships with the application. The native
/// changelog page shows it without a network request.
const BUNDLED_CHANGELOG: &str = include_str!("../../public/changelog/ch/changelog.md");

/// Batch 190: turns `## [version] - date` into `version · date`.
fn format_changelog_title(raw: &str) -> String {
    let trimmed = raw.trim();
    let (version, rest) = match trimmed.strip_prefix('[').and_then(|text| text.split_once(']')) {
        Some((version, rest)) => (version.trim().to_string(), rest.trim()),
        None => (trimmed.to_string(), ""),
    };
    let rest = rest.trim_start_matches('-').trim();
    if rest.is_empty() {
        version
    }
    else {
        format!("{version} · {rest}")
    }
}

/// Batch 190: strips the markdown decoration of the body so the Slint Text can
/// show it as plain text, and drops the headings the page already shows.
fn clean_changelog_body(lines: &[String]) -> String {
    let mut out: Vec<String> = Vec::new();
    for raw in lines {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            if out.last().map(|line| !line.is_empty()).unwrap_or(false) {
                out.push(String::new());
            }
            continue;
        }
        if trimmed.starts_with("# 更新日志") || trimmed.starts_with("### 改了什么") {
            continue;
        }
        let cleaned = trimmed
            .replace("**摘要：**", "摘要：")
            .replace("**摘要**:", "摘要：")
            .replace("**新增**", "新增 · ")
            .replace("**变更**", "变更 · ")
            .replace("**修复**", "修复 · ")
            .replace("**", "");
        let cleaned = cleaned
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        if !cleaned.is_empty() {
            out.push(cleaned);
        }
    }
    while out.last().map(|line| line.is_empty()).unwrap_or(false) {
        out.pop();
    }
    out.join("\n")
}

/// Batch 190: parses the bundled changelog markdown into one entry per version.
fn parse_changelog(markdown: &str) -> Vec<ChangelogEntry> {
    let mut entries: Vec<ChangelogEntry> = Vec::new();
    let mut title: Option<String> = None;
    let mut body_lines: Vec<String> = Vec::new();
    for line in markdown.lines() {
        if let Some(rest) = line.strip_prefix("## ") {
            if let Some(current) = title.take() {
                let body = clean_changelog_body(&body_lines);
                entries.push(ChangelogEntry {
                    title: current.into(),
                    body: body.into(),
                });
            }
            body_lines.clear();
            title = Some(format_changelog_title(rest));
        }
        else if title.is_some() {
            body_lines.push(line.to_string());
        }
    }
    if let Some(current) = title.take() {
        let body = clean_changelog_body(&body_lines);
        entries.push(ChangelogEntry {
            title: current.into(),
            body: body.into(),
        });
    }
    entries
}

/// Batch 190: shows the changelog entry `index` on the page.
fn apply_changelog_entry(app: &AppShell, entries: &[ChangelogEntry], index: usize) {
    if entries.is_empty() {
        app.set_changelog_index(-1);
        app.set_changelog_title("".into());
        app.set_changelog_body("".into());
        return;
    }
    let chosen = index.min(entries.len() - 1);
    let entry = &entries[chosen];
    app.set_changelog_index(chosen as i32);
    app.set_changelog_title(entry.title.clone());
    app.set_changelog_body(entry.body.clone());
}

/// Batch 190: parses the bundled changelog, fills the model and switches to the
/// changelog page with the entry `index` selected.
fn show_changelog_page(app: &AppShell, index: usize) {
    let entries = parse_changelog(BUNDLED_CHANGELOG);
    app.set_changelog_entries(slint::ModelRc::new(slint::VecModel::<ChangelogEntry>::from(
        entries.clone(),
    )));
    apply_changelog_entry(app, &entries, index);
    app.set_active_page("changelog".into());
}

/// Batch 191: whether the file name ends with a browsable archive suffix. The
/// suffix has to leave something before it, `.zip` alone is not a name.
fn archive_suffix_matches(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    crate::archive::browse::BROWSABLE_ARCHIVE_SUFFIXES
        .iter()
        .any(|suffix| lower.len() > suffix.len() && lower.ends_with(suffix))
}

/// Batch 191: whether `path` names a browsable archive file.
fn is_browsable_archive(path: &std::path::Path) -> bool {
    path.file_name()
        .map(|name| archive_suffix_matches(&name.to_string_lossy()))
        .unwrap_or(false)
}

/// Batch 191: builds the Slint rows of the archive browser from the entries of
/// one archive folder. A folder shows its item count when the reader knows it,
/// a file shows its size.
fn archive_rows(entries: &[crate::dir_reader::types::DirEntry]) -> Vec<ArchiveRow> {
    entries
        .iter()
        .map(|entry| ArchiveRow {
            name: entry.name.clone().into(),
            detail: if entry.is_dir {
                match entry.item_count {
                    Some(count) => format!("{count} 项"),
                    None => "文件夹".to_string(),
                }
            }
            else {
                format_size(entry.size)
            }
            .into(),
            is_dir: entry.is_dir,
            path: entry.path.clone().into(),
        })
        .collect()
}

/// Batch 199: turns a failure of the archive backend into a Chinese sentence.
///
/// The backend reports its failures in English, while the interface speaks
/// Chinese. Every known backend sentence gets its own Chinese wording; the
/// original text goes to the log, not to the screen.
fn archive_error_message(raw: &str) -> String {
    let lower = raw.to_ascii_lowercase();
    if lower.contains("password") || lower.contains("encrypt") {
        return "这个归档条目已加密，需要密码才能读取。".to_string();
    }
    if lower.starts_with("failed to read archive entry")
        || lower.starts_with("failed to read entry")
        || lower.starts_with("failed to read zip entry")
        || lower.starts_with("failed to read tar entry")
        || lower.starts_with("failed to read rar entry")
    {
        return "这个归档条目无法读取，可能已损坏。".to_string();
    }
    if lower.starts_with("failed to read archive metadata") {
        return "这个归档文件的信息无法读取，可能已损坏。".to_string();
    }
    if lower.starts_with("failed to read archive")
        || lower.starts_with("failed to read zip archive")
        || lower.starts_with("failed to read tar archive")
        || lower.starts_with("failed to read 7z archive")
        || lower.starts_with("failed to read rar archive")
    {
        return "这个归档文件无法读取，可能已损坏或不是受支持的格式。".to_string();
    }
    ARCHIVE_ERROR_FALLBACK.to_string()
}

/// Batch 199: the wording of the generic fallback of the archive backend.
const ARCHIVE_ERROR_FALLBACK: &str = "归档操作失败。";

/// Batch 200: turns a failure of the extraction backend into a Chinese sentence.
///
/// The extraction chain puts the raw backend sentence into the description of
/// the toast ("Failed to write '...'", "Unsafe archive entry path: ..."), while
/// the interface speaks Chinese. Every known sentence gets its own Chinese
/// wording; the original text goes to the log, not to the screen.
fn archive_extract_error_message(raw: &str) -> String {
    let lower = raw.to_ascii_lowercase();
    if lower.contains("password") || lower.contains("encrypt") {
        return "这个归档条目已加密，需要密码才能读取。".to_string();
    }
    if lower.starts_with("failed to write") {
        return "文件写入目标文件夹失败，请检查权限或磁盘空间。".to_string();
    }
    if lower.starts_with("failed to create destination")
        || lower.starts_with("failed to create folder")
    {
        return "目标文件夹无法创建，请检查路径或权限。".to_string();
    }
    if lower.starts_with("unsafe archive entry path")
        || lower.starts_with("empty archive entry path")
    {
        return "这个归档包含无法安全写出的条目，已停止解压。".to_string();
    }
    if lower.starts_with("archive entry was truncated") {
        return "这个归档条目不完整，可能已损坏。".to_string();
    }
    if lower.starts_with("archive file not found") {
        return "找不到这个归档文件。".to_string();
    }
    if lower.starts_with("invalid archive path") {
        return "这个归档条目的路径无效。".to_string();
    }
    if lower.starts_with("failed to open rar archive")
        || lower.starts_with("failed to open archive")
    {
        return "这个归档文件无法读取，可能已损坏或不是受支持的格式。".to_string();
    }
    let mapped = archive_error_message(raw);
    if mapped == ARCHIVE_ERROR_FALLBACK {
        return "解压失败，请检查目标文件夹的权限和磁盘空间。".to_string();
    }
    mapped
}

/// Batch 201: whether an archive failure asks for a password, and which kind.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum PasswordErrorKind {
    Required,
    Wrong,
}

/// Batch 201: recognises the password failures of the archive backend.
///
/// The backend marks them with `__ARCHIVE_PASSWORD_REQUIRED__` /
/// `__ARCHIVE_WRONG_PASSWORD__`; the English sentences of the crates stay as
/// a fallback.
fn archive_password_error_kind(raw: &str) -> Option<PasswordErrorKind> {
    let lower = raw.to_ascii_lowercase();
    if raw.contains("__ARCHIVE_WRONG_PASSWORD__")
        || lower.contains("provided password is incorrect")
        || lower.contains("invalid password")
        || lower.contains("incorrect password")
        || lower.contains("wrong password")
        || lower.contains("maybe bad password")
    {
        return Some(PasswordErrorKind::Wrong);
    }
    if raw.contains("__ARCHIVE_PASSWORD_REQUIRED__")
        || lower.contains("password required")
        || lower.contains("password")
        || lower.contains("encrypt")
    {
        return Some(PasswordErrorKind::Required);
    }
    None
}

/// Batch 201: shows the password dialog and remembers what to retry.
fn prompt_archive_password(
    app: &AppShell,
    state: &Arc<Mutex<NavState>>,
    action: PendingPassword,
    message: &str,
    wrong_password: bool,
) {
    state.lock().unwrap().pending_password = Some(action);
    app.set_password_dialog_title("输入密码".into());
    app.set_password_dialog_message(message.into());
    app.set_password_dialog_error(
        if wrong_password {
            "密码不正确，请重新输入。"
        }
        else {
            ""
        }
        .into(),
    );
    app.set_password_dialog_input("".into());
    app.set_password_dialog_confirm_label("确定".into());
    app.set_password_dialog_visible(true);
}

/// Batch 201: the archive protocol path of an inner folder (empty = root).
fn archive_full_path(archive_path: &str, inner_path: &str) -> String {
    if inner_path.is_empty() {
        archive_path.to_string()
    }
    else {
        format!("{archive_path}/{inner_path}")
    }
}

/// Batch 201: the user confirmed the password dialog. The action that needed
/// the password is retried with the typed text; a wrong password keeps the
/// dialog open with the Chinese error line.
fn confirm_archive_password(app: &AppShell, state: &Arc<Mutex<NavState>>, input: &str) {
    let candidate = input.to_string();
    if candidate.is_empty() {
        app.set_password_dialog_error("请输入密码。".into());
        app.set_password_dialog_input("".into());
        return;
    }
    let action = { state.lock().unwrap().pending_password.clone() };
    let Some(action) = action else {
        app.set_password_dialog_visible(false);
        return;
    };

    match action {
        PendingPassword::OpenArchive { archive_path, inner_path } => {
            let full = archive_full_path(&archive_path, &inner_path);
            match crate::archive::browse::read_archive_dir_with_password(
                &full,
                false,
                true,
                Some(&candidate),
            ) {
                Ok(_) => {
                    state.lock().unwrap().archive_password = Some(candidate.clone());
                    app.set_password_dialog_visible(false);
                    app.set_password_dialog_error("".into());
                    app.set_password_dialog_input("".into());
                    open_archive_path(app, state, archive_path, inner_path, Some(&candidate));
                    app.set_active_page("archive".into());
                }
                Err(message) => {
                    handle_password_retry_failure(app, state, &message, "无法打开归档")
                }
            }
        }
        PendingPassword::Preview(entry) => {
            match crate::archive::preview::read_preview_content_with_password(
                entry.path.as_str(),
                Some(&candidate),
            ) {
                Ok(content) => {
                    {
                        let mut guard = state.lock().unwrap();
                        guard.archive_password = Some(candidate.clone());
                        guard.pending_password = None;
                        guard.archive_preview = Some(content.clone());
                    }
                    app.set_password_dialog_visible(false);
                    app.set_password_dialog_error("".into());
                    app.set_password_dialog_input("".into());
                    let preview = crate::archive::preview::paginate(&content, 0);
                    apply_archive_preview(app, &preview);
                }
                Err(message) => handle_password_retry_failure(app, state, &message, "无法预览"),
            }
        }
        PendingPassword::Extract => {
            let pending = {
                let mut guard = state.lock().unwrap();
                guard.archive_password = Some(candidate.clone());
                guard.pending_password = None;
                if let Some(pending) = guard.pending_extract.as_mut() {
                    pending.password = Some(candidate.clone());
                }
                guard.pending_extract.clone()
            };
            app.set_password_dialog_visible(false);
            app.set_password_dialog_error("".into());
            app.set_password_dialog_input("".into());
            if let Some(pending) = pending {
                plan_archive_extract(app, state, pending);
            }
        }
    }
}

/// Batch 201: a retry of the password dialog failed. A password failure
/// keeps the dialog open with the Chinese error line; any other failure
/// closes the dialog and shows the usual toast.
fn handle_password_retry_failure(
    app: &AppShell,
    state: &Arc<Mutex<NavState>>,
    message: &str,
    toast_title: &str,
) {
    if archive_password_error_kind(message).is_some() {
        eprintln!("[native-ui] archive password retry failed: {message}");
        app.set_password_dialog_error("密码不正确，请重新输入。".into());
        app.set_password_dialog_input("".into());
        app.set_password_dialog_visible(true);
        return;
    }
    eprintln!("[native-ui] archive password retry failed: {message}");
    app.set_password_dialog_visible(false);
    app.set_password_dialog_error("".into());
    app.set_password_dialog_input("".into());
    state.lock().unwrap().pending_password = None;
    push_toast(
        app,
        state,
        toast_title,
        &archive_error_message(message),
        "error",
    );
}

/// Batch 191: reads one folder of the archive and fills the archive browser.
/// The root folder passes an empty inner path. Returns whether the read
/// succeeded; a failed read keeps the current page and shows a toast.
/// Batch 201: `password` is the password of an encrypted archive; a password
/// failure opens the password dialog instead of the toast.
fn open_archive_path(
    app: &AppShell,
    state: &Arc<Mutex<NavState>>,
    archive_path: String,
    inner_path: String,
    password: Option<&str>,
) -> bool {
    match try_open_archive_path(app, state, &archive_path, &inner_path, password) {
        Ok(()) => true,
        Err(message) => {
            if let Some(kind) = archive_password_error_kind(&message) {
                eprintln!("[native-ui] archive open needs password: {message}");
                prompt_archive_password(
                    app,
                    state,
                    PendingPassword::OpenArchive { archive_path, inner_path },
                    "这个归档已加密，需要密码才能打开。",
                    kind == PasswordErrorKind::Wrong,
                );
                return false;
            }
            eprintln!("[native-ui] archive open failed: {message}");
            push_toast(
                app,
                state,
                "无法打开归档",
                &archive_error_message(&message),
                "error",
            );
            false
        }
    }
}

/// Batch 206: reads one folder of the archive and fills the archive browser.
/// The backend message is handed back instead of turned into a toast, so a
/// reload after a write can try the parent folder without a stray error.
fn try_open_archive_path(
    app: &AppShell,
    state: &Arc<Mutex<NavState>>,
    archive_path: &str,
    inner_path: &str,
    password: Option<&str>,
) -> Result<(), String> {
    let full = archive_full_path(archive_path, inner_path);
    let contents =
        crate::archive::browse::read_archive_dir_with_password(&full, false, true, password)?;
    let rows = archive_rows(&contents.entries);
    let count = rows.len() as i32;
    let name = std::path::Path::new(archive_path)
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_else(|| archive_path.to_string());
    let location = if inner_path.is_empty() {
        "/".to_string()
    }
    else {
        format!("/{inner_path}")
    };
    {
        let mut guard = state.lock().unwrap();
        guard.archive = Some(ArchiveBrowse {
            archive_path: archive_path.to_string(),
            inner_path: inner_path.to_string(),
            entries: rows.clone(),
        });
        // Batch 196: the selection belongs to the listing that is
        // replaced, so it is dropped here.
        guard.archive_selected = None;
        // Batch 198: the preview body belongs to the listing that is
        // replaced, so it is dropped here too.
        guard.archive_preview = None;
        // Batch 201: the password that opened the listing is kept for
        // its children and its entries.
        guard.pending_password = None;
        guard.archive_password = password.map(str::to_string);
        // Batch 204: a pending delete confirmation belongs to the
        // listing that is replaced.
        guard.archive_pending_delete = None;
    }
    app.set_password_dialog_visible(false);
    app.set_password_dialog_error("".into());
    app.set_password_dialog_input("".into());
    app.set_archive_rows(slint::ModelRc::new(slint::VecModel::<ArchiveRow>::from(rows)));
    app.set_archive_count(count);
    app.set_archive_name(name.into());
    app.set_archive_location(location.into());
    // Batch 195: a preview of the previous folder does not belong to
    // the listing that replaces it.
    app.set_archive_preview_visible(false);
    // Batch 204: so does the selected row of the listing.
    app.set_archive_selected_index(-1);
    Ok(())
}

/// Batch 206: the folders to try when the open folder of an archive listing
/// is reloaded, starting with itself. A folder that has no entry of its own
/// disappears from the archive with its last entry, so the walk up to the
/// archive root (the empty string) is the fall back.
fn archive_inner_fallback_paths(current_inner: &str) -> Vec<String> {
    let normalized = current_inner.trim_matches('/');
    let mut paths = vec![normalized.to_string()];
    let mut cursor = normalized;
    while let Some(index) = cursor.rfind('/') {
        cursor = &cursor[..index];
        paths.push(cursor.to_string());
    }
    if !cursor.is_empty() {
        paths.push(String::new());
    }
    paths
}

/// Batch 206: reloads the archive listing after a write (rename, delete,
/// mkdir). When the open folder no longer exists in the archive, the nearest
/// existing parent is opened, so deleting the last entry of an implicit
/// folder ends on the parent listing with a single success toast instead of
/// a stale listing plus "无法打开归档".
fn reopen_archive_after_write(
    app: &AppShell,
    state: &Arc<Mutex<NavState>>,
    archive_path: &str,
    current_inner: &str,
    password: Option<&str>,
) -> bool {
    for candidate in archive_inner_fallback_paths(current_inner) {
        match try_open_archive_path(app, state, archive_path, &candidate, password) {
            Ok(()) => return true,
            Err(message) => {
                // A password wall is not cured by a parent folder.
                if archive_password_error_kind(&message).is_some() {
                    return open_archive_path(
                        app,
                        state,
                        archive_path.to_string(),
                        candidate,
                        password,
                    );
                }
            }
        }
    }
    open_archive_path(
        app,
        state,
        archive_path.to_string(),
        current_inner.to_string(),
        password,
    )
}

/// Batch 195: shows the read only preview of a file inside the archive.
///
/// The text is read straight out of the archive stream; nothing is written
/// to the disk. A binary entry has no text and says so.
/// Batch 201: an encrypted entry asks for the password first.
fn open_archive_preview(app: &AppShell, state: &Arc<Mutex<NavState>>, entry: &ArchiveRow) {
    let password = { state.lock().unwrap().archive_password.clone() };
    match crate::archive::preview::read_preview_content_with_password(
        entry.path.as_str(),
        password.as_deref(),
    ) {
        Ok(content) => {
            // Batch 198: the decoded body is kept, so the pages can be cut
            // from it without reading the archive again.
            state.lock().unwrap().archive_preview = Some(content.clone());
            let preview = crate::archive::preview::paginate(&content, 0);
            apply_archive_preview(app, &preview);
        }
        Err(message) => {
            if let Some(kind) = archive_password_error_kind(&message) {
                eprintln!("[native-ui] archive preview needs password: {message}");
                prompt_archive_password(
                    app,
                    state,
                    PendingPassword::Preview(entry.clone()),
                    "这个归档条目已加密，需要密码才能预览。",
                    kind == PasswordErrorKind::Wrong,
                );
                return;
            }
            eprintln!("[native-ui] archive preview failed: {message}");
            push_toast(
                app,
                state,
                "无法预览",
                &archive_error_message(&message),
                "error",
            );
        }
    }
}

/// Batch 198: puts one page of the archive preview into the interface.
///
/// The title, the body, the note and the paging bar all come from the
/// backend, so the label always matches what is really shown.
fn apply_archive_preview(app: &AppShell, preview: &crate::archive::preview::ArchivePreview) {
    let subtitle = if preview.encoding.is_empty() {
        format_size(preview.size)
    }
    else {
        format!("{} · {}", format_size(preview.size), preview.encoding)
    };
    let (body, note) = if preview.binary {
        (String::new(), "这是二进制文件，无法预览文本内容。".to_string())
    }
    else if preview.text.is_empty() {
        (String::new(), "这个文件是空的。".to_string())
    }
    else {
        // Batch 197: the note is built by the backend, so it always
        // matches the amount that is really shown.
        (preview.text.clone(), preview.note.clone())
    };
    app.set_archive_preview_title(preview.name.clone().into());
    app.set_archive_preview_subtitle(subtitle.into());
    app.set_archive_preview_body(body.into());
    app.set_archive_preview_note(note.into());
    app.set_archive_preview_page(preview.page as i32);
    app.set_archive_preview_page_count(preview.page_count as i32);
    app.set_archive_preview_page_label(archive_preview_page_label(preview).into());
    app.set_archive_preview_visible(true);
}

/// Batch 198: the label of the paging bar.
///
/// A body of one single line is counted in characters, otherwise the lines
/// are the better measure.
fn archive_preview_page_label(preview: &crate::archive::preview::ArchivePreview) -> String {
    if preview.total_lines <= 1 {
        format!(
            "第 {}/{} 页 · 共 {} 字符",
            preview.page + 1,
            preview.page_count,
            preview.total_chars
        )
    }
    else {
        format!(
            "第 {}/{} 页 · 共 {} 行",
            preview.page + 1,
            preview.page_count,
            preview.total_lines
        )
    }
}

// ---------------------------------------------------------------------------
// Batch 196: the write actions of the archive page.
//
// The archive page was read only until this batch. It now writes the content
// of an archive into a folder on the disk. The rules:
//
//   * the target folder must exist; a wrong path is reported and the shared
//     path dialog stays open, so the path can be corrected;
//   * files that already exist in the target folder need a confirmation;
//   * the extraction runs in a background thread and the result comes back
//     as a toast.
// ---------------------------------------------------------------------------

/// Batch 196: the inner path of a row of the archive listing, relative to
/// the archive root.
fn archive_row_inner_path(entry: &ArchiveRow) -> Option<String> {
    let parsed = crate::archive::browse::parse_archive_path(entry.path.as_str())?;
    if parsed.inner_path.is_empty() {
        return None;
    }
    Some(parsed.inner_path)
}

/// Batch 196: the folder that holds the archive file.
fn archive_parent_dir(archive_path: &str) -> std::path::PathBuf {
    std::path::Path::new(archive_path)
        .parent()
        .map(|parent| parent.to_path_buf())
        .unwrap_or_default()
}

/// Batch 196: the folder of the "extract into a folder with the same name"
/// action. It sits next to the archive.
fn archive_same_name_dir(archive_path: &str) -> std::path::PathBuf {
    let stem = std::path::Path::new(archive_path)
        .file_stem()
        .map(|stem| stem.to_string_lossy().to_string())
        .filter(|stem| !stem.is_empty())
        .unwrap_or_else(|| "extracted".to_string());
    archive_parent_dir(archive_path).join(stem)
}

/// Batch 196: opens the shared path dialog to pick the target folder of an
/// extraction. The dialog is prefilled with the folder that holds the
/// archive, which is the most likely target.
fn open_archive_extract_target_dialog(app: &AppShell, state: &Arc<Mutex<NavState>>) {
    let archive_path = {
        let mut guard = state.lock().unwrap();
        let archive_path = match guard.archive.as_ref() {
            Some(browse) => browse.archive_path.clone(),
            None => return,
        };
        let selection = guard
            .archive_selected
            .clone()
            .into_iter()
            .collect::<Vec<String>>();
        guard.dialog_purpose = DialogPurpose::ExtractTarget;
        let password = guard.archive_password.clone();
        guard.pending_extract = Some(PendingExtract {
            archive_path: archive_path.clone(),
            inner_paths: selection,
            destination: std::path::PathBuf::new(),
            password,
        });
        archive_path
    };

    let parent = archive_parent_dir(&archive_path);
    app.set_dialog_title(slint::SharedString::from("解压到"));
    app.set_dialog_message(slint::SharedString::from(
        "输入要解压到的文件夹路径，按 Enter 确认。",
    ));
    app.set_dialog_confirm_label(slint::SharedString::from("解压"));
    app.set_dialog_path(parent.to_string_lossy().to_string().into());
    app.set_dialog_visible(true);
}

/// Batch 196: the user confirmed the target folder in the shared path
/// dialog. A folder that does not exist is reported and the dialog stays
/// open, so the path can be corrected.
fn confirm_archive_extract_target(
    app: &AppShell,
    state: &Arc<Mutex<NavState>>,
    raw: &str,
) {
    let Some(mut pending) = state.lock().unwrap().pending_extract.clone() else {
        return;
    };

    let trimmed = raw.trim();
    if trimmed.is_empty() {
        push_toast(app, state, "解压失败", "请选择目标文件夹", "error");
        return;
    }

    let candidate = std::path::PathBuf::from(trimmed);
    let target = if candidate.is_absolute() {
        candidate
    } else {
        archive_parent_dir(&pending.archive_path).join(candidate)
    };
    if !target.is_dir() {
        push_toast(app, state, "解压失败", "目标文件夹不存在", "error");
        return;
    }

    app.set_dialog_visible(false);
    pending.destination = target;
    plan_archive_extract(app, state, pending);
}

/// Batch 196: writes the extraction into the target folder. Files that
/// already exist there need a confirmation first.
/// Batch 201: an encrypted archive asks for the password first.
fn plan_archive_extract(app: &AppShell, state: &Arc<Mutex<NavState>>, pending: PendingExtract) {
    let inner_paths = if pending.inner_paths.is_empty() {
        match crate::archive::extract_selection::archive_file_inner_paths_with_password(
            &pending.archive_path,
            pending.password.as_deref(),
        ) {
            Ok(paths) => paths,
            Err(message) => {
                if let Some(kind) = archive_password_error_kind(&message) {
                    eprintln!("[extract] password needed: {message}");
                    state.lock().unwrap().pending_extract = Some(pending);
                    prompt_archive_password(
                        app,
                        state,
                        PendingPassword::Extract,
                        "这个归档已加密，需要密码才能解压。",
                        kind == PasswordErrorKind::Wrong,
                    );
                    return;
                }
                eprintln!("[extract] {}", message);
                push_toast(
                    app,
                    state,
                    "解压失败",
                    &archive_extract_error_message(&message),
                    "error",
                );
                return;
            }
        }
    } else {
        pending.inner_paths.clone()
    };

    let plan = match crate::archive::extract_selection::plan_archive_extraction_with_password(
        &pending.archive_path,
        &inner_paths,
        &pending.destination,
        pending.password.as_deref(),
    ) {
        Ok(plan) => plan,
        Err(message) => {
            if let Some(kind) = archive_password_error_kind(&message) {
                eprintln!("[extract] password needed: {message}");
                state.lock().unwrap().pending_extract = Some(pending);
                prompt_archive_password(
                    app,
                    state,
                    PendingPassword::Extract,
                    "这个归档已加密，需要密码才能解压。",
                    kind == PasswordErrorKind::Wrong,
                );
                return;
            }
            eprintln!("[extract] {}", message);
            push_toast(
                app,
                state,
                "解压失败",
                &archive_extract_error_message(&message),
                "error",
            );
            return;
        }
    };

    let mut pending = pending;
    pending.inner_paths = inner_paths;
    state.lock().unwrap().pending_extract = Some(pending);

    if plan.collisions.is_empty() {
        run_archive_extract(app, state);
        return;
    }

    let text = format!(
        "目标文件夹已有 {} 个同名文件，覆盖它们？",
        plan.collisions.len()
    );
    app.set_archive_extract_confirm_text(text.into());
    app.set_archive_extract_confirm_visible(true);
}

/// Batch 196: runs the extraction in a background thread; the result comes
/// back as a toast.
/// Batch 201: the password of an encrypted archive travels with the pending
/// extraction; a password failure comes back to the password dialog.
fn run_archive_extract(app: &AppShell, state: &Arc<Mutex<NavState>>) {
    let Some(pending) = state.lock().unwrap().pending_extract.clone() else {
        return;
    };

    let weak = app.as_weak();
    let state = state.clone();
    std::thread::spawn(move || {
        let result =
            crate::archive::extract_selection::extract_archive_selection_to_directory_with_password(
                &pending.archive_path,
                &pending.inner_paths,
                &pending.destination,
                None,
                pending.password.as_deref(),
            );
        let destination = pending.destination.to_string_lossy().to_string();
        let _ = slint::invoke_from_event_loop(move || {
            let Some(app) = weak.upgrade() else {
                return;
            };
            app.set_archive_extract_confirm_visible(false);
            match result {
                Ok(count) => {
                    let message = format!("已解压 {count} 项到 {destination}");
                    app.set_password_dialog_visible(false);
                    app.set_password_dialog_error("".into());
                    state.lock().unwrap().pending_password = None;
                    push_toast(&app, &state, "解压完成", &message, "success");
                }
                Err(message) => {
                    if let Some(kind) = archive_password_error_kind(&message) {
                        eprintln!("[extract] password error: {message}");
                        prompt_archive_password(
                            &app,
                            &state,
                            PendingPassword::Extract,
                            "这个归档已加密，需要密码才能解压。",
                            kind == PasswordErrorKind::Wrong,
                        );
                    }
                    else {
                        eprintln!("[extract] {}", message);
                        push_toast(
                            &app,
                            &state,
                            "解压失败",
                            &archive_extract_error_message(&message),
                            "error",
                        );
                    }
                }
            }
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;
    use std::path::PathBuf;


    // Batch 199: the archive backend speaks English, while the interface
    // speaks Chinese. These tests lock the Chinese wording down, because the
    // error toast showed the raw backend sentence in the acceptance round of
    // batch 199.

    #[test]
    fn archive_error_message_speaks_chinese_for_every_known_backend_sentence() {
        let sentences = [
            "Failed to read archive: invalid Zip archive",
            "Failed to read archive entry: boom",
            "Failed to read entry: boom",
            "Failed to read zip entry: boom",
            "Failed to read tar entry: boom",
            "Failed to read rar entry: boom",
            "Failed to read archive metadata: boom",
            "Failed to read 7z archive: boom",
            "Failed to read rar archive: boom",
            "Failed to read tar archive: boom",
            "Failed to read entry: invalid password",
            "something else entirely",
        ];
        for sentence in sentences {
            let message = archive_error_message(sentence);
            assert!(
                !message.chars().any(|letter| letter.is_ascii_alphabetic()),
                "the message still carries English letters: {message}"
            );
        }
        assert_eq!(
            archive_error_message("Failed to read archive: invalid Zip archive"),
            "这个归档文件无法读取，可能已损坏或不是受支持的格式。"
        );
        assert_eq!(
            archive_error_message("Failed to read entry: boom"),
            "这个归档条目无法读取，可能已损坏。"
        );
        assert_eq!(
            archive_error_message("Failed to read archive metadata: boom"),
            "这个归档文件的信息无法读取，可能已损坏。"
        );
        assert_eq!(
            archive_error_message("Failed to read entry: invalid password"),
            "这个归档条目已加密，需要密码才能读取。"
        );
        assert_eq!(archive_error_message("something else entirely"), "归档操作失败。");
    }

    // Batch 206: the real machine round deleted the last entry of the
    // implicit folder docs/nested2 of a zip. The folder vanished with that
    // entry, so the reload of the open folder failed with "无法打开归档" and
    // the listing stayed stale. The reload now walks up to the archive root.
    #[test]
    fn archive_inner_fallback_paths_walk_up_to_the_archive_root() {
        assert_eq!(
            archive_inner_fallback_paths("docs/nested2"),
            vec![
                "docs/nested2".to_string(),
                "docs".to_string(),
                String::new(),
            ]
        );
        assert_eq!(
            archive_inner_fallback_paths("docs"),
            vec!["docs".to_string(), String::new()]
        );
        assert_eq!(archive_inner_fallback_paths(""), vec![String::new()]);
        assert_eq!(
            archive_inner_fallback_paths("/a/b/c/"),
            vec![
                "a/b/c".to_string(),
                "a/b".to_string(),
                "a".to_string(),
                String::new(),
            ]
        );
        assert_eq!(
            archive_inner_fallback_paths("中文目录/子目录"),
            vec![
                "中文目录/子目录".to_string(),
                "中文目录".to_string(),
                String::new(),
            ]
        );
    }

    // Batch 207: the defect of batch 206 gets a regression test at the
    // archive level. Deleting the last entry of a folder that has no
    // directory header takes that folder away with the entry, so the reload
    // of the open folder failed and the listing stayed stale. The test
    // writes a real zip, deletes the only entry of an implicit inner folder
    // and checks that the folder is gone with the entry while the reload
    // candidate chain lands on the parent folder.
    #[test]
    fn deleting_the_last_entry_of_an_implicit_folder_falls_back_to_the_parent() {
        use std::io::Write as _;

        let temp = tempfile::tempdir().expect("temp dir");
        let path = temp.path().join("implicit.zip");
        {
            // No directory header, the shape `Compress-Archive` and
            // `ZipFile.CreateFromDirectory` produce on Windows.
            let file = std::fs::File::create(&path).expect("zip file");
            let mut writer = zip::ZipWriter::new(file);
            let options = zip::write::SimpleFileOptions::default();
            for (name, body) in [
                ("docs/readme.txt", "readme body"),
                ("docs/nested/inner.txt", "inner body"),
                ("top.txt", "top body"),
            ] {
                writer.start_file(name, options).expect("entry");
                writer.write_all(body.as_bytes()).expect("body");
            }
            writer.finish().expect("finish");
        }
        let archive_path = path.to_string_lossy().replace('\\', "/");

        // The implicit inner folder is browsable before the delete.
        let before = crate::archive::browse::read_archive_dir(
            &archive_full_path(&archive_path, "docs/nested"),
            false,
            false,
        )
        .expect("inner folder before the delete");
        let before_names: Vec<&str> =
            before.entries.iter().map(|entry| entry.name.as_str()).collect();
        assert_eq!(before_names, vec!["inner.txt"]);

        // Delete the only entry of the implicit folder.
        crate::archive::write::delete_archive_entry(&path, "docs/nested/inner.txt")
            .expect("delete the last entry");

        // The entry is really gone from the archive file, the other entries
        // are kept.
        {
            let file = std::fs::File::open(&path).expect("zip file");
            let mut archive = zip::ZipArchive::new(file).expect("zip archive");
            let mut names = Vec::new();
            for index in 0..archive.len() {
                let entry = archive.by_index(index).expect("entry");
                names.push(entry.name().to_string());
            }
            assert!(names.contains(&"docs/readme.txt".to_string()), "names={names:?}");
            assert!(names.contains(&"top.txt".to_string()), "names={names:?}");
            assert!(
                !names.contains(&"docs/nested/inner.txt".to_string()),
                "names={names:?}"
            );
        }

        // The implicit folder disappears with its last entry ...
        let gone = crate::archive::browse::read_archive_dir(
            &archive_full_path(&archive_path, "docs/nested"),
            false,
            false,
        )
        .expect_err("the implicit folder must be gone");
        assert!(
            gone.contains("does not exist in archive"),
            "message={gone}"
        );

        // ... while the parent folder keeps its other entry.
        let parent = crate::archive::browse::read_archive_dir(
            &archive_full_path(&archive_path, "docs"),
            false,
            false,
        )
        .expect("parent folder");
        let parent_names: Vec<&str> =
            parent.entries.iter().map(|entry| entry.name.as_str()).collect();
        assert_eq!(parent_names, vec!["readme.txt"]);

        // The reload after the write opens the first folder that still
        // exists, so the listing ends on the parent instead of a folder that
        // is no longer in the archive.
        let candidates = archive_inner_fallback_paths("docs/nested");
        let first_existing = candidates
            .iter()
            .find(|candidate| {
                crate::archive::browse::read_archive_dir(
                    &archive_full_path(&archive_path, candidate),
                    false,
                    false,
                )
                .is_ok()
            })
            .cloned();
        assert_eq!(first_existing, Some("docs".to_string()));
    }

    // Batch 208: the shape of the batch 207 regression test, extended to the
    // tar family (plain tar and gzip wrapped tar). The tar rewrite is a
    // different code path than the zip one (the entries travel through a tar
    // builder and a compressor instead of a raw zip copy), so the implicit
    // folder has to be pinned there as well.
    fn build_implicit_tar_bytes() -> Vec<u8> {
        let mut builder = tar::Builder::new(Vec::new());
        for (name, body) in [
            ("docs/readme.txt", "readme body"),
            ("docs/nested/inner.txt", "inner body"),
            ("top.txt", "top body"),
        ] {
            let mut header = tar::Header::new_gnu();
            header.set_size(body.len() as u64);
            header.set_mode(0o644);
            header.set_entry_type(tar::EntryType::Regular);
            header.set_path(name).expect("tar path");
            builder.append_data(&mut header, name, body.as_bytes()).expect("tar entry");
        }
        builder.into_inner().expect("tar bytes")
    }

    fn write_implicit_tar_fixture(path: &std::path::Path) {
        use std::io::Write as _;

        let bytes = build_implicit_tar_bytes();
        let name = path.to_string_lossy().to_string();
        if name.ends_with(".tar.gz") {
            let mut encoder =
                flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
            encoder.write_all(&bytes).expect("gzip body");
            std::fs::write(path, encoder.finish().expect("gzip finish")).expect("write fixture");
        }
        else if name.ends_with(".tar.bz2") {
            let mut encoder =
                bzip2::write::BzEncoder::new(Vec::new(), bzip2::Compression::default());
            encoder.write_all(&bytes).expect("bzip2 body");
            std::fs::write(path, encoder.finish().expect("bzip2 finish")).expect("write fixture");
        }
        else if name.ends_with(".tar.xz") {
            let mut encoder = xz2::write::XzEncoder::new(Vec::new(), 6);
            encoder.write_all(&bytes).expect("xz body");
            std::fs::write(path, encoder.finish().expect("xz finish")).expect("write fixture");
        }
        else {
            std::fs::write(path, &bytes).expect("write fixture");
        }
    }

    fn read_tar_entry_names(path: &std::path::Path) -> Vec<String> {
        let file = std::fs::File::open(path).expect("tar file");
        let name = path.to_string_lossy().to_string();
        let reader: Box<dyn std::io::Read> = if name.ends_with(".tar.gz") {
            Box::new(flate2::read::GzDecoder::new(file))
        }
        else if name.ends_with(".tar.bz2") {
            Box::new(bzip2::read::BzDecoder::new(file))
        }
        else if name.ends_with(".tar.xz") {
            Box::new(xz2::read::XzDecoder::new(file))
        }
        else {
            Box::new(file)
        };
        let mut archive = tar::Archive::new(reader);
        let mut names = Vec::new();
        for entry in archive.entries().expect("tar entries") {
            let entry = entry.expect("tar entry");
            names.push(String::from_utf8_lossy(entry.path_bytes().as_ref()).into_owned());
        }
        names
    }

    #[test]
    fn deleting_the_last_entry_of_an_implicit_folder_falls_back_to_the_parent_in_tar_archives() {
        for suffix in [".tar", ".tar.gz", ".tar.bz2", ".tar.xz"] {
            let temp = tempfile::tempdir().expect("temp dir");
            let path = temp.path().join(format!("implicit{suffix}"));
            write_implicit_tar_fixture(&path);
            let archive_path = path.to_string_lossy().replace('\\', "/");

            // The implicit inner folder is browsable before the delete.
            let before = crate::archive::browse::read_archive_dir(
                &archive_full_path(&archive_path, "docs/nested"),
                false,
                false,
            )
            .expect("inner folder before the delete");
            let before_names: Vec<&str> =
                before.entries.iter().map(|entry| entry.name.as_str()).collect();
            assert_eq!(before_names, vec!["inner.txt"], "suffix={suffix}");

            // Delete the only entry of the implicit folder.
            crate::archive::write::delete_archive_entry(&path, "docs/nested/inner.txt")
                .expect("delete the last entry");

            // The entry is really gone from the archive file, the other entries
            // are kept.
            let names = read_tar_entry_names(&path);
            assert!(names.contains(&"docs/readme.txt".to_string()), "suffix={suffix} names={names:?}");
            assert!(names.contains(&"top.txt".to_string()), "suffix={suffix} names={names:?}");
            assert!(
                !names.contains(&"docs/nested/inner.txt".to_string()),
                "suffix={suffix} names={names:?}"
            );

            // The implicit folder disappears with its last entry ...
            let gone = crate::archive::browse::read_archive_dir(
                &archive_full_path(&archive_path, "docs/nested"),
                false,
                false,
            )
            .expect_err("the implicit folder must be gone");
            assert!(
                gone.contains("does not exist in archive"),
                "suffix={suffix} message={gone}"
            );

            // ... while the parent folder keeps its other entry.
            let parent = crate::archive::browse::read_archive_dir(
                &archive_full_path(&archive_path, "docs"),
                false,
                false,
            )
            .expect("parent folder");
            let parent_names: Vec<&str> =
                parent.entries.iter().map(|entry| entry.name.as_str()).collect();
            assert_eq!(parent_names, vec!["readme.txt"], "suffix={suffix}");

            // The reload after the write opens the first folder that still
            // exists, so the listing ends on the parent instead of a folder
            // that is no longer in the archive.
            let candidates = archive_inner_fallback_paths("docs/nested");
            let first_existing = candidates
                .iter()
                .find(|candidate| {
                    crate::archive::browse::read_archive_dir(
                        &archive_full_path(&archive_path, candidate),
                        false,
                        false,
                    )
                    .is_ok()
                })
                .cloned();
            assert_eq!(first_existing, Some("docs".to_string()), "suffix={suffix}");
        }
    }

    // Batch 208: the neighbouring boundary of the batch 207 defect. Renaming
    // the last entry of an implicit folder keeps the folder alive (the entry
    // is still below it), so the reload must stay in the same folder instead
    // of falling back to the parent. Without this test a fix that falls back
    // to the parent on every write would look green.
    #[test]
    fn renaming_the_last_entry_of_an_implicit_folder_keeps_the_folder() {
        use std::io::Write as _;

        let temp = tempfile::tempdir().expect("temp dir");
        let path = temp.path().join("implicit.zip");
        {
            let file = std::fs::File::create(&path).expect("zip file");
            let mut writer = zip::ZipWriter::new(file);
            let options = zip::write::SimpleFileOptions::default();
            for (name, body) in [
                ("docs/readme.txt", "readme body"),
                ("docs/nested/inner.txt", "inner body"),
                ("top.txt", "top body"),
            ] {
                writer.start_file(name, options).expect("entry");
                writer.write_all(body.as_bytes()).expect("body");
            }
            writer.finish().expect("finish");
        }
        let archive_path = path.to_string_lossy().replace('\\', "/");

        crate::archive::write::rename_archive_entry(&path, "docs/nested/inner.txt", "renamed.txt")
            .expect("rename the last entry");

        // The entry really moved, the other entries are kept.
        {
            let file = std::fs::File::open(&path).expect("zip file");
            let mut archive = zip::ZipArchive::new(file).expect("zip archive");
            let mut names = Vec::new();
            for index in 0..archive.len() {
                let entry = archive.by_index(index).expect("entry");
                names.push(entry.name().to_string());
            }
            assert!(names.contains(&"docs/nested/renamed.txt".to_string()), "names={names:?}");
            assert!(!names.contains(&"docs/nested/inner.txt".to_string()), "names={names:?}");
            assert!(names.contains(&"docs/readme.txt".to_string()), "names={names:?}");
            assert!(names.contains(&"top.txt".to_string()), "names={names:?}");
        }

        // The implicit folder is still there and lists the renamed entry.
        let after = crate::archive::browse::read_archive_dir(
            &archive_full_path(&archive_path, "docs/nested"),
            false,
            false,
        )
        .expect("inner folder after the rename");
        let after_names: Vec<&str> = after.entries.iter().map(|entry| entry.name.as_str()).collect();
        assert_eq!(after_names, vec!["renamed.txt"]);

        // The reload stays in the same folder, no fallback to the parent.
        let candidates = archive_inner_fallback_paths("docs/nested");
        let first_existing = candidates
            .iter()
            .find(|candidate| {
                crate::archive::browse::read_archive_dir(
                    &archive_full_path(&archive_path, candidate),
                    false,
                    false,
                )
                .is_ok()
            })
            .cloned();
        assert_eq!(first_existing, Some("docs/nested".to_string()));
    }

    // Batch 208: the third neighbouring boundary. Creating a folder inside an
    // archive and deleting it right away must give the archive back exactly as
    // it was, otherwise the empty folder leaves a ghost entry behind that the
    // next listing would still show.
    fn write_implicit_zip_fixture(path: &std::path::Path) {
        use std::io::Write as _;

        let file = std::fs::File::create(path).expect("zip file");
        let mut writer = zip::ZipWriter::new(file);
        let options = zip::write::SimpleFileOptions::default();
        for (name, body) in [
            ("docs/readme.txt", "readme body"),
            ("docs/nested/inner.txt", "inner body"),
            ("top.txt", "top body"),
        ] {
            writer.start_file(name, options).expect("entry");
            writer.write_all(body.as_bytes()).expect("body");
        }
        writer.finish().expect("finish");
    }

    fn read_archive_entry_names(path: &std::path::Path) -> Vec<String> {
        if path.to_string_lossy().ends_with(".zip") {
            let file = std::fs::File::open(path).expect("zip file");
            let mut archive = zip::ZipArchive::new(file).expect("zip archive");
            let mut names = Vec::new();
            for index in 0..archive.len() {
                let entry = archive.by_index(index).expect("entry");
                names.push(entry.name().to_string());
            }
            names
        }
        else {
            read_tar_entry_names(path)
        }
    }

    #[test]
    fn creating_and_deleting_a_folder_leaves_the_archive_untouched() {
        for suffix in [".zip", ".tar", ".tar.gz", ".tar.bz2", ".tar.xz"] {
            let temp = tempfile::tempdir().expect("temp dir");
            let path = temp.path().join(format!("fixture{suffix}"));
            if suffix == ".zip" {
                write_implicit_zip_fixture(&path);
            }
            else {
                write_implicit_tar_fixture(&path);
            }
            let archive_path = path.to_string_lossy().replace('\\', "/");
            let before = read_archive_entry_names(&path);

            // Create a folder inside the archive.
            crate::archive::write::create_directory_in_archive(&path, "docs", "fresh")
                .expect("create a folder");

            let created = read_archive_entry_names(&path);
            assert!(
                created
                    .iter()
                    .any(|name| name.trim_end_matches('/') == "docs/fresh"),
                "suffix={suffix} names={created:?}"
            );

            // The new folder shows up in the listing of its parent.
            let parent = crate::archive::browse::read_archive_dir(
                &archive_full_path(&archive_path, "docs"),
                false,
                false,
            )
            .expect("parent folder");
            let parent_names: Vec<&str> =
                parent.entries.iter().map(|entry| entry.name.as_str()).collect();
            assert!(
                parent_names.contains(&"fresh"),
                "suffix={suffix} names={parent_names:?}"
            );

            // Delete the folder again.
            crate::archive::write::delete_archive_entry(&path, "docs/fresh")
                .expect("delete the folder");

            // The archive holds exactly the entries it held before.
            let after = read_archive_entry_names(&path);
            assert_eq!(after, before, "suffix={suffix}");

            // The parent folder lists the original children again.
            let parent = crate::archive::browse::read_archive_dir(
                &archive_full_path(&archive_path, "docs"),
                false,
                false,
            )
            .expect("parent folder after the delete");
            let parent_names: Vec<&str> =
                parent.entries.iter().map(|entry| entry.name.as_str()).collect();
            assert_eq!(
                parent_names,
                vec!["nested", "readme.txt"],
                "suffix={suffix} names={parent_names:?}"
            );
        }
    }

    // Batch 200: the extraction chain put the raw English sentence of the
    // backend into the toast of a failed extraction. These tests lock the
    // Chinese wording down.

    #[test]
    fn archive_extract_error_message_speaks_chinese_for_every_known_backend_sentence() {
        let sentences = [
            "Archive file not found: C:/tmp/sample.zip",
            "Invalid archive path: C:/tmp/sample.zip/bad",
            "Unsafe archive entry path: ../evil.txt",
            "Empty archive entry path",
            "Failed to create destination: Access denied",
            "Failed to create folder: Access denied",
            "Failed to write 'C:/tmp/out/notes.txt': Access denied",
            "Archive entry was truncated while reading: payload/data/notes.txt",
            "Failed to read zip entry: boom",
            "Failed to read rar entry: boom",
            "Failed to open rar archive: boom",
            "Failed to read entry: invalid password",
            "something else entirely",
        ];
        for sentence in sentences {
            let message = archive_extract_error_message(sentence);
            assert!(
                !message.chars().any(|letter| letter.is_ascii_alphabetic()),
                "the message still carries English letters: {message}"
            );
        }
        assert_eq!(
            archive_extract_error_message("Failed to write 'C:/tmp/out/notes.txt': boom"),
            "文件写入目标文件夹失败，请检查权限或磁盘空间。"
        );
        assert_eq!(
            archive_extract_error_message("Unsafe archive entry path: ../evil.txt"),
            "这个归档包含无法安全写出的条目，已停止解压。"
        );
        assert_eq!(
            archive_extract_error_message("Archive file not found: C:/tmp/sample.zip"),
            "找不到这个归档文件。"
        );
        assert_eq!(
            archive_extract_error_message("Failed to read rar entry: boom"),
            "这个归档条目无法读取，可能已损坏。"
        );
        assert_eq!(
            archive_extract_error_message("something else entirely"),
            "解压失败，请检查目标文件夹的权限和磁盘空间。"
        );
    }


    // Batch 141: the address bar suggests the sub folders of the current
    // directory. These tests lock that behaviour down, because a fixture made
    // of files instead of folders kept the suggestion bubble closed in batch
    // 140 and cost a whole acceptance round.

    #[test]
    fn suggestion_filter_uses_the_last_segment_of_the_typed_text() {
        assert_eq!(suggestion_filter("", "C:\\Users"), "");
        assert_eq!(suggestion_filter("C:\\Users", "C:\\Users"), "");
        assert_eq!(suggestion_filter("C:\\Us", "C:\\Users"), "us");
        assert_eq!(
            suggestion_filter("  C:\\Users\\Duanyi\\zz  ", "C:\\Users"),
            "zz"
        );
    }

    #[test]
    fn matching_sub_folders_lists_folders_and_never_files() {
        let temp = tempfile::tempdir().expect("temp dir");
        std::fs::create_dir(temp.path().join("b141-sub")).expect("folder");
        std::fs::write(temp.path().join("b141-file.txt"), b"x").expect("file");

        let matched = matching_sub_folders(temp.path(), "b141");

        assert_eq!(matched.len(), 1);
        assert_eq!(matched[0].1, "b141-sub");
        assert!(matched[0].0.to_lowercase().contains("b141-sub"));
    }

    #[test]
    fn matching_sub_folders_returns_nothing_for_a_file_only_match() {
        let temp = tempfile::tempdir().expect("temp dir");
        std::fs::write(temp.path().join("b141-file.txt"), b"x").expect("file");

        assert!(matching_sub_folders(temp.path(), "b141").is_empty());
    }

    #[test]
    fn matching_sub_folders_matches_the_filter_case_insensitively() {
        let temp = tempfile::tempdir().expect("temp dir");
        std::fs::create_dir(temp.path().join("B141-Mixed")).expect("folder");
        std::fs::write(temp.path().join("b141-file.txt"), b"x").expect("file");

        let matched = matching_sub_folders(temp.path(), "b141");

        assert_eq!(matched.len(), 1);
        assert_eq!(matched[0].1, "B141-Mixed");
    }

    #[test]
    fn matching_sub_folders_cuts_the_list_at_eight_entries() {
        let temp = tempfile::tempdir().expect("temp dir");
        for index in 0..10 {
            std::fs::create_dir(temp.path().join(format!("b141-{index:02}")))
                .expect("folder");
        }

        let matched = matching_sub_folders(temp.path(), "b141");

        assert_eq!(matched.len(), 8);
        assert_eq!(matched[0].1, "b141-00");
        assert_eq!(matched[7].1, "b141-07");
    }
    #[test]
    fn normalize_default_directory_trims_and_unquotes() {
        assert_eq!(normalize_default_directory("  C:\\Files  "), "C:\\Files");
        assert_eq!(normalize_default_directory("\"C:\\Files\"\r\n"), "C:\\Files");
        assert_eq!(normalize_default_directory("  \"  \" "), "");
        assert_eq!(normalize_default_directory("\"\""), "");
        assert_eq!(normalize_default_directory("   "), "");
    }

    #[test]
    fn default_directory_label_falls_back_when_empty() {
        assert_eq!(
            default_directory_label(""),
            "使用默认（用户主目录）"
        );
        assert_eq!(
            default_directory_label("\"  \""),
            "使用默认（用户主目录）"
        );
    }

    #[test]
    fn default_directory_label_shows_existing_folder() {
        let dir = std::env::temp_dir();
        let text = dir.display().to_string();
        assert_eq!(default_directory_label(&text), text);
        assert_eq!(default_directory_label(&format!("\"{text}\"")), text);
    }

    #[test]
    fn default_directory_label_notes_missing_folder() {
        let missing = "Z:\\fluxfile-b129-missing-folder";
        assert_eq!(
            default_directory_label(missing),
            format!("{missing}（目录不存在，启动时使用用户主目录）")
        );
    }

    #[test]
    fn resolve_directory_prefers_explicit_flag() {
        let explicit = std::env::temp_dir();
        let resolved = resolve_directory(
            explicit.to_str(),
            "Z:\\fluxfile-b129-missing-folder",
        );
        assert_eq!(resolved, explicit);
    }

    #[test]
    fn resolve_directory_uses_stored_default_when_it_exists() {
        let stored = std::env::temp_dir();
        let resolved = resolve_directory(None, stored.to_str().unwrap());
        assert_eq!(resolved, stored);
    }

    #[test]
    fn resolve_directory_skips_missing_stored_default() {
        let missing = PathBuf::from("Z:\\fluxfile-b129-missing-folder");
        let resolved = resolve_directory(None, missing.to_str().unwrap());
        assert_ne!(resolved, missing);
        assert!(resolved.is_dir());
    }

    #[test]
    fn settings_from_map_reads_native_default_directory() {
        let mut map = serde_json::Map::new();
        map.insert(
            KEY_DEFAULT_DIRECTORY.to_string(),
            serde_json::json!("  \"D:\\\\Flux Files\"  "),
        );
        let settings = settings_from_map(&map);
        assert_eq!(settings.default_directory, "D:\\\\Flux Files");
        assert_eq!(PersistedSettings::default().default_directory, "");
        assert!(NATIVE_SHELL_SETTING_KEYS.contains(&KEY_DEFAULT_DIRECTORY));
    }

    #[test]
    fn settings_from_map_reads_global_search_switches() {
        let mut map = serde_json::Map::new();
        map.insert(
            KEY_GLOBAL_SEARCH_PARALLEL_SCAN.to_string(),
            serde_json::json!(true),
        );
        map.insert(
            KEY_GLOBAL_SEARCH_AUTO_REINDEX.to_string(),
            serde_json::json!(false),
        );
        let settings = settings_from_map(&map);
        assert!(settings.parallel_scan);
        assert!(!settings.auto_reindex_when_idle);
        assert!(NATIVE_SHELL_SETTING_KEYS.contains(&KEY_GLOBAL_SEARCH_PARALLEL_SCAN));
        assert!(NATIVE_SHELL_SETTING_KEYS.contains(&KEY_GLOBAL_SEARCH_AUTO_REINDEX));
    }

    #[test]
    fn global_search_switches_keep_vue_defaults() {
        let settings = settings_from_map(&serde_json::Map::new());
        assert!(!settings.parallel_scan);
        assert!(settings.auto_reindex_when_idle);
    }

    #[test]
    fn settings_from_map_reads_and_clamps_global_search_numbers() {
        let mut map = serde_json::Map::new();
        map.insert(
            KEY_GLOBAL_SEARCH_SCAN_DEPTH.to_string(),
            serde_json::json!(12),
        );
        map.insert(
            KEY_GLOBAL_SEARCH_RESULT_LIMIT.to_string(),
            serde_json::json!(120),
        );
        map.insert(
            KEY_GLOBAL_SEARCH_AUTO_SCAN_PERIOD.to_string(),
            serde_json::json!(2880),
        );
        let settings = settings_from_map(&map);
        assert_eq!(settings.scan_depth, 12);
        assert_eq!(settings.result_limit, 120);
        assert_eq!(settings.auto_scan_period_minutes, 2880);
        assert!(NATIVE_SHELL_SETTING_KEYS.contains(&KEY_GLOBAL_SEARCH_SCAN_DEPTH));
        assert!(NATIVE_SHELL_SETTING_KEYS.contains(&KEY_GLOBAL_SEARCH_RESULT_LIMIT));
        assert!(NATIVE_SHELL_SETTING_KEYS.contains(&KEY_GLOBAL_SEARCH_AUTO_SCAN_PERIOD));

        map.insert(
            KEY_GLOBAL_SEARCH_SCAN_DEPTH.to_string(),
            serde_json::json!(0),
        );
        map.insert(
            KEY_GLOBAL_SEARCH_RESULT_LIMIT.to_string(),
            serde_json::json!(9999),
        );
        map.insert(
            KEY_GLOBAL_SEARCH_AUTO_SCAN_PERIOD.to_string(),
            serde_json::json!(0),
        );
        let settings = settings_from_map(&map);
        assert_eq!(settings.scan_depth, MIN_SCAN_DEPTH);
        assert_eq!(settings.result_limit, MAX_RESULT_LIMIT);
        assert_eq!(settings.auto_scan_period_minutes, MIN_AUTO_SCAN_PERIOD_MINUTES);

        map.insert(
            KEY_GLOBAL_SEARCH_SCAN_DEPTH.to_string(),
            serde_json::json!(10000),
        );
        map.insert(
            KEY_GLOBAL_SEARCH_RESULT_LIMIT.to_string(),
            serde_json::json!(1),
        );
        map.insert(
            KEY_GLOBAL_SEARCH_AUTO_SCAN_PERIOD.to_string(),
            serde_json::json!(999999),
        );
        let settings = settings_from_map(&map);
        assert_eq!(settings.scan_depth, MAX_SCAN_DEPTH);
        assert_eq!(settings.result_limit, MIN_RESULT_LIMIT);
        assert_eq!(settings.auto_scan_period_minutes, MAX_AUTO_SCAN_PERIOD_MINUTES);
    }

    #[test]
    fn global_search_numbers_keep_vue_defaults() {
        let settings = settings_from_map(&serde_json::Map::new());
        assert_eq!(settings.scan_depth, 9);
        assert_eq!(settings.result_limit, 50);
        assert_eq!(settings.auto_scan_period_minutes, 1440);
    }

    // Batch 152: the drive hover panel builds its rows from the drive list of
    // the Rust side. These tests lock the label rules of the Vue build
    // (src/utils/drive-short-label.ts) and the icon selection down.

    #[test]
    fn drive_short_label_mirrors_the_vue_rules() {
        assert_eq!(drive_short_label(""), "");
        assert_eq!(drive_short_label("C:\\"), "C");
        assert_eq!(drive_short_label("d:"), "D");
        assert_eq!(drive_short_label("\\\\server\\share"), "share");
        assert_eq!(drive_short_label("\\\\server\\share\\"), "share");
        assert_eq!(drive_short_label("/"), "/");
        assert_eq!(drive_short_label("/mnt/data/"), "data");
    }

    #[test]
    fn drive_short_label_cuts_long_labels_with_an_ellipsis() {
        assert_eq!(drive_short_label("\\\\server\\12345678"), "12345678");
        assert_eq!(drive_short_label("\\\\server\\123456789"), "1234567…");
    }

    #[test]
    fn drive_display_name_strips_the_letter_suffix_and_falls_back() {
        assert_eq!(drive_display_name("Windows (C:)", "C:\\"), "Windows");
        assert_eq!(drive_display_name("  Local Disk (D:)  ", "D:\\"), "Local Disk");
        assert_eq!(drive_display_name("(C:)", "C:\\"), "(C:)");
        assert_eq!(drive_display_name("", "C:\\"), "C:\\");
        assert_eq!(drive_display_name("   ", "C:\\"), "C:\\");
        assert_eq!(drive_display_name("Win (C:) (D:)", "D:\\"), "Win (C:)");
    }

    #[test]
    fn drive_icon_kind_prefers_wsl_then_network_then_removable() {
        assert_eq!(drive_icon_kind("WSL", true), "wsl");
        assert_eq!(drive_icon_kind("Network", true), "network");
        assert_eq!(drive_icon_kind("SSD", true), "removable");
        assert_eq!(drive_icon_kind("SSD", false), "disk");
    }

    // Batch 153: the personal hover panel builds its rows from the built-in
    // personal directories plus the customizations of `user-settings.json`.
    // These tests lock the rules of the Vue build
    // (src/modules/home/composables/use-user-directories.ts) down.

    fn builtin_dir(id: &str, title: &str, path: &str, icon_kind: &str) -> PersonalDir {
        PersonalDir {
            id: id.to_string(),
            title: title.to_string(),
            path: path.to_string(),
            icon_kind: icon_kind.to_string(),
        }
    }

    #[test]
    fn personal_entries_apply_the_customizations_of_the_settings() {
        let builtins = vec![
            builtin_dir("home", "首页", "C:/Users/tester", "home"),
            builtin_dir("pictures", "图片", "C:/Users/tester/Pictures", "picture"),
        ];
        let mut customizations = serde_json::Map::new();
        customizations.insert(
            "pictures".to_string(),
            serde_json::json!({ "title": "照片", "path": "G:/photos", "deleted": false }),
        );
        customizations.insert(
            "custom:abc".to_string(),
            serde_json::json!({ "title": "项目", "path": "D:/work", "icon": "FolderIcon" }),
        );
        customizations.insert(
            "custom:gone".to_string(),
            serde_json::json!({ "title": "旧的", "path": "D:/old", "deleted": true }),
        );
        customizations.insert(
            "custom:nopath".to_string(),
            serde_json::json!({ "title": "空的" }),
        );

        let entries = build_personal_entries(&builtins, &customizations, &[]);
        let ids: Vec<&str> = entries.iter().map(|entry| entry.id.as_str()).collect();
        assert_eq!(ids, vec!["home", "pictures", "custom:abc"]);

        let pictures = &entries[1];
        assert_eq!(pictures.title, "照片");
        assert_eq!(pictures.path, "G:/photos");
        assert_eq!(pictures.icon_kind, "picture");

        // A custom entry without a path is skipped, one with a path but no
        // title falls back to its id.
        let custom = &entries[2];
        assert_eq!(custom.title, "项目");
        assert_eq!(custom.icon_kind, "folder");
    }

    #[test]
    fn personal_entries_skip_the_deleted_built_in_directories() {
        let builtins = vec![
            builtin_dir("home", "首页", "C:/Users/tester", "home"),
            builtin_dir("music", "音乐", "C:/Users/tester/Music", "music"),
        ];
        let mut customizations = serde_json::Map::new();
        customizations.insert(
            "music".to_string(),
            serde_json::json!({ "deleted": true }),
        );

        let entries = build_personal_entries(&builtins, &customizations, &[]);
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].id, "home");
    }

    #[test]
    fn personal_entries_follow_the_dragged_order() {
        let builtins = vec![
            builtin_dir("home", "首页", "C:/Users/tester", "home"),
            builtin_dir("pictures", "图片", "C:/Users/tester/Pictures", "picture"),
            builtin_dir("music", "音乐", "C:/Users/tester/Music", "music"),
        ];
        let mut customizations = serde_json::Map::new();
        customizations.insert(
            "custom:abc".to_string(),
            serde_json::json!({ "title": "项目", "path": "D:/work" }),
        );
        // The named rows come first in that order, the rows that are not named
        // keep their relative order and follow, unknown ids are ignored.
        let order = vec![
            "music".to_string(),
            "custom:abc".to_string(),
            "missing".to_string(),
        ];

        let entries = build_personal_entries(&builtins, &customizations, &order);
        let ids: Vec<&str> = entries.iter().map(|entry| entry.id.as_str()).collect();
        assert_eq!(ids, vec!["music", "custom:abc", "home", "pictures"]);
    }

    #[test]
    fn personal_icon_kind_maps_the_vue_icon_names() {
        assert_eq!(personal_icon_kind("HomeIcon"), "home");
        assert_eq!(personal_icon_kind("MonitorIcon"), "desktop");
        assert_eq!(personal_icon_kind("DownloadIcon"), "download");
        assert_eq!(personal_icon_kind("FileTextIcon"), "document");
        assert_eq!(personal_icon_kind("ImageIcon"), "picture");
        assert_eq!(personal_icon_kind("VideoIcon"), "video");
        assert_eq!(personal_icon_kind("MusicIcon"), "music");
        assert_eq!(personal_icon_kind("FolderIcon"), "folder");
        assert_eq!(personal_icon_kind("WhateverIcon"), "folder");
    }

    #[test]
    fn personal_built_in_paths_are_absolute_when_the_system_knows_them() {
        // A built-in row shows the path the system reports, so the path has to
        // be an absolute one (the Vue build gets the same from Tauri).
        for id in [
            "home",
            "desktop",
            "downloads",
            "documents",
            "pictures",
            "videos",
            "music",
        ] {
            if let Some(path) = default_personal_path(id) {
                assert!(path.is_absolute(), "{id} -> {} is not absolute", path.display());
            }
        }
    }


    // Batch 155: the connection table of the native shell. The tests use a
    // temporary directory as the user data directory, so they never touch the
    // connections of the machine they run on.

    fn b155_form(name: &str, password: &str) -> RemoteFormInput {
        RemoteFormInput {
            edit_id: String::new(),
            name: name.to_string(),
            protocol: "sftp".to_string(),
            host: "example.invalid".to_string(),
            port: "22".to_string(),
            username: "guest".to_string(),
            password: password.to_string(),
            initial_path: String::new(),
            local_path: String::new(),
            clear_password: false,
        }
    }

    /// Two sibling directories: `user-data` holds the connection table, the
    /// root holds the DPAPI vault — the real layout of the app.
    fn b166_dirs() -> (tempfile::TempDir, std::path::PathBuf, std::path::PathBuf) {
        let root = tempfile::tempdir().unwrap();
        let user_data = root.path().join("user-data");
        std::fs::create_dir_all(&user_data).unwrap();
        let app_data = root.path().to_path_buf();
        (root, user_data, app_data)
    }

    #[test]
    fn a_new_connection_lands_in_the_table_and_in_the_cipher() {
        let (_root, user_data, app_data) = b166_dirs();
        let id = write_remote_connection(&user_data, &app_data, &b155_form("盒子", "secret"))
            .expect("保存连接");

        let connections = crate::remote::load_connections(&user_data).expect("读连接表");
        assert_eq!(connections.len(), 1);
        assert_eq!(connections[0].id, id);
        assert_eq!(connections[0].name, "盒子");
        assert_eq!(connections[0].port, 22);
        assert_eq!(connections[0].initial_path, "/");

        // Batch 166: the cipher lives in the app data directory, which is
        // where every reader resolves it from.
        let cipher = crate::remote::load_credential(&app_data, &id).expect("读密文");
        assert_eq!(cipher.as_deref(), Some("secret"));
        assert!(!user_data.join("remote-credentials.json").exists());

        // The kernel resolves the connection from the very same pair of
        // directories, so the password typed in the native form is usable.
        let resolved = crate::remote::resolve_connection(&user_data, &app_data, &id)
            .expect("解析连接");
        assert_eq!(resolved.password.as_deref(), Some("secret"));
    }

    #[test]
    fn an_empty_password_keeps_the_stored_one() {
        let (_root, user_data, app_data) = b166_dirs();
        let id = write_remote_connection(&user_data, &app_data, &b155_form("盒子", "secret"))
            .expect("保存连接");

        let mut form = b155_form("盒子改名", "");
        form.edit_id = id.clone();
        write_remote_connection(&user_data, &app_data, &form).expect("改名");

        let cipher = crate::remote::load_credential(&app_data, &id).expect("读密文");
        assert_eq!(cipher.as_deref(), Some("secret"));
        let connections = crate::remote::load_connections(&user_data).expect("读连接表");
        assert_eq!(connections.len(), 1);
        assert_eq!(connections[0].name, "盒子改名");
    }

    #[test]
    fn an_empty_name_is_refused_and_nothing_is_written() {
        let (_root, user_data, app_data) = b166_dirs();
        let error = write_remote_connection(&user_data, &app_data, &b155_form("  ", "secret"))
            .expect_err("空名称必须被拒");
        assert!(error.contains("名称"));
        assert!(!crate::remote::connections_path_in(&user_data).exists());
        assert!(!app_data.join("remote-credentials.json").exists());
    }

    #[test]
    fn the_unknown_top_level_keys_of_the_table_survive_a_write() {
        let (_root, user_data, app_data) = b166_dirs();
        let path = crate::remote::connections_path_in(&user_data);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, r#"{"connections":[],"schemaVersion":3}"#).unwrap();

        write_remote_connection(&user_data, &app_data, &b155_form("盒子", "")).expect("保存连接");

        let raw = std::fs::read_to_string(&path).unwrap();
        let document: serde_json::Value = serde_json::from_str(&raw).unwrap();
        assert_eq!(document.get("schemaVersion").and_then(|value| value.as_i64()), Some(3));
        assert_eq!(
            document
                .get("connections")
                .and_then(|value| value.as_array())
                .map(|entries| entries.len()),
            Some(1)
        );
    }

    #[test]
    fn deleting_a_connection_clears_the_table_and_the_cipher() {
        let (_root, user_data, app_data) = b166_dirs();
        let id = write_remote_connection(&user_data, &app_data, &b155_form("盒子", "secret"))
            .expect("保存连接");

        remove_remote_connection(&user_data, &app_data, &id).expect("删除连接");

        let connections = crate::remote::load_connections(&user_data).expect("读连接表");
        assert!(connections.is_empty());
        let cipher = crate::remote::load_credential(&app_data, &id).expect("读密文");
        assert_eq!(cipher, None);
    }

    #[test]
    fn clearing_the_password_drops_the_key_and_the_cipher_even_with_a_typed_password() {
        let (_root, user_data, app_data) = b166_dirs();
        let id = write_remote_connection(&user_data, &app_data, &b155_form("盒子", "secret"))
            .expect("保存连接");
        // A leftover from the older build that wrote ciphers into user-data.
        crate::remote::save_credential(&user_data, &id, "legacy").expect("写遗留密文");

        let mut form = b155_form("盒子", "typed-but-ignored");
        form.edit_id = id.clone();
        form.clear_password = true;
        write_remote_connection(&user_data, &app_data, &form).expect("清空密码");

        let connections = crate::remote::load_connections(&user_data).expect("读连接表");
        assert_eq!(connections.len(), 1);
        assert_eq!(connections[0].credential_key, None);
        assert_eq!(crate::remote::load_credential(&app_data, &id).expect("读密文"), None);
        assert_eq!(crate::remote::load_credential(&user_data, &id).expect("读遗留密文"), None);
    }

    #[test]
    fn saving_a_new_password_removes_the_legacy_copy_from_the_user_data_directory() {
        let (_root, user_data, app_data) = b166_dirs();
        let id = write_remote_connection(&user_data, &app_data, &b155_form("盒子", "secret"))
            .expect("保存连接");
        crate::remote::save_credential(&user_data, &id, "legacy").expect("写遗留密文");

        let mut form = b155_form("盒子", "new-secret");
        form.edit_id = id.clone();
        write_remote_connection(&user_data, &app_data, &form).expect("改密码");

        assert_eq!(
            crate::remote::load_credential(&app_data, &id).expect("读密文").as_deref(),
            Some("new-secret")
        );
        assert_eq!(crate::remote::load_credential(&user_data, &id).expect("读遗留密文"), None);
    }

    #[test]
    fn the_error_of_a_missing_cipher_points_at_the_remote_page() {
        let message = rewrite_remote_error_message(
            "这条连接标记了已保存密码，但本机找不到对应的加密记录。请到设置页重新保存一次密码。（连接：abc）",
        );
        assert!(message.contains("「远程位置」页"));
        assert!(!message.contains("设置页"));
    }

    #[test]
    fn remote_netdisk_protocols_are_separated_from_the_servers() {
        assert!(remote_is_netdisk(crate::remote::RemoteProtocol::BaiduPan));
        assert!(remote_is_netdisk(crate::remote::RemoteProtocol::QuarkPan));
        assert!(remote_is_netdisk(crate::remote::RemoteProtocol::AliyunPan));
        assert!(remote_is_netdisk(crate::remote::RemoteProtocol::OnedrivePan));
        assert!(!remote_is_netdisk(crate::remote::RemoteProtocol::Ftp));
        assert!(!remote_is_netdisk(crate::remote::RemoteProtocol::FtpsExplicit));
        assert!(!remote_is_netdisk(crate::remote::RemoteProtocol::FtpsImplicit));
        assert!(!remote_is_netdisk(crate::remote::RemoteProtocol::Sftp));
    }

    #[test]
    fn remote_detail_shows_the_host_and_the_port_of_a_server() {
        assert_eq!(remote_detail_text("192.168.1.9", 22, false), "192.168.1.9:22");
        assert_eq!(remote_detail_text("pan.baidu.com", 443, true), "pan.baidu.com");
    }

    #[test]
    fn remote_split_badge_needs_a_local_directory() {
        assert_eq!(remote_split_label(Some("E:/website_sbt")), "双屏");
        assert_eq!(remote_split_label(Some("   ")), "");
        assert_eq!(remote_split_label(None), "");
    }

    #[test]
    fn remote_rows_put_the_folders_first() {
        let entries = vec![
            crate::remote::RemoteEntry {
                name: "b.txt".into(),
                path: "sftp://id/b.txt".into(),
                is_dir: false,
                size: 12,
                modified_time: 0,
                is_hidden: false,
                is_symlink: false,
                entry_id: None,
                thumbnail_url: None,
            },
            crate::remote::RemoteEntry {
                name: "docs".into(),
                path: "sftp://id/docs".into(),
                is_dir: true,
                size: 0,
                modified_time: 0,
                is_hidden: false,
                is_symlink: false,
                entry_id: None,
                thumbnail_url: None,
            },
            crate::remote::RemoteEntry {
                name: "a.txt".into(),
                path: "sftp://id/a.txt".into(),
                is_dir: false,
                size: 3,
                modified_time: 0,
                is_hidden: false,
                is_symlink: false,
                entry_id: None,
                thumbnail_url: None,
            },
        ];
        let rows = remote_file_entries(entries);
        let names: Vec<&str> = rows.iter().map(|row| row.name.as_str()).collect();
        assert_eq!(names, vec!["docs", "a.txt", "b.txt"]);
    }

    #[test]
    fn remote_url_is_split_into_the_connection_and_the_path() {
        let (id, path) = split_remote_url("sftp://abc123/docs/sub").expect("split");
        assert_eq!(id, "abc123");
        assert_eq!(path, "/docs/sub");
        let (id, path) = split_remote_url("sftp://abc123").expect("split");
        assert_eq!(id, "abc123");
        assert_eq!(path, "/");
        assert!(split_remote_url("not-a-remote-path").is_none());
    }

    #[test]
    fn a_remote_write_action_names_its_own_outcome() {
        let make = RemoteWriteAction::MakeDir {
            remote_path: "/pub/new".into(),
        };
        assert_eq!(make.title(), "新建目录");
        assert_eq!(make.success_message(), "目录已创建。");

        let rename = RemoteWriteAction::Rename {
            from_path: "/pub/old".into(),
            new_name: "new".into(),
        };
        assert_eq!(rename.title(), "重命名");
        assert_eq!(rename.success_message(), "已重命名为「new」。");

        let remove = RemoteWriteAction::Remove {
            remote_path: "/pub/old".into(),
            is_dir: true,
        };
        assert_eq!(remove.title(), "删除");
        assert_eq!(remove.success_message(), "条目已删除。");
    }

    #[test]
    fn a_directory_removal_reports_both_what_went_and_what_stayed() {
        let mut report = crate::remote::RemoteRemoveReport::default();
        report.removed = 4;
        assert!(report.is_complete());
        assert_eq!(removal_success_message(&report), "已删除 4 项。");

        report
            .failures
            .push(crate::remote::RemoteRemoveFailure {
                path: "/pub/sub/deep.txt".into(),
                message: "服务器拒绝删除 /pub/sub/deep.txt".into(),
            });
        assert!(!report.is_complete());
        let text = removal_partial_message(&report);
        assert!(text.contains("已删除 4 项"), "{text}");
        assert!(text.contains("1 项没删掉"), "{text}");
        assert!(text.contains("/pub/sub/deep.txt"), "{text}");
        assert!(text.contains("服务器拒绝删除"), "{text}");
    }

    #[test]
    fn a_partial_removal_lists_every_failure_for_the_ui() {
        // Batch 170: the dialog must show every entry that stayed behind, in
        // the order the removal met them, with the path and the reason
        // passed through verbatim.
        let report = crate::remote::RemoteRemoveReport {
            removed: 4,
            failures: vec![
                crate::remote::RemoteRemoveFailure {
                    path: "/pub/sub/deep.txt".into(),
                    message: "服务器拒绝删除 /pub/sub/deep.txt".into(),
                },
                crate::remote::RemoteRemoveFailure {
                    path: "/pub/sub".into(),
                    message: "目录里还有未删除的条目。".into(),
                },
                crate::remote::RemoteRemoveFailure {
                    path: "/pub".into(),
                    message: "远端拒绝了访问：Permission denied".into(),
                },
            ],
        };
        assert!(!report.is_complete());
        let rows = removal_failure_rows(&report);
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0].path.as_str(), "/pub/sub/deep.txt");
        assert_eq!(rows[0].message.as_str(), "服务器拒绝删除 /pub/sub/deep.txt");
        assert_eq!(rows[1].path.as_str(), "/pub/sub");
        assert_eq!(rows[1].message.as_str(), "目录里还有未删除的条目。");
        assert_eq!(rows[2].path.as_str(), "/pub");
        assert_eq!(rows[2].message.as_str(), "远端拒绝了访问：Permission denied");
        assert_eq!(report.removed, 4);
    }

    #[test]
    fn a_second_removal_appends_to_the_open_failure_dialog() {
        // Batch 176: two overlapping deletions both report; the second report
        // must add to the open dialog instead of replacing its rows.
        let first = crate::remote::RemoteRemoveReport {
            removed: 2,
            failures: vec![crate::remote::RemoteRemoveFailure {
                path: "/one/a.txt".into(),
                message: "??????? /one/a.txt".into(),
            }],
        };
        let second = crate::remote::RemoteRemoveReport {
            removed: 3,
            failures: vec![
                crate::remote::RemoteRemoveFailure {
                    path: "/two/b.txt".into(),
                    message: "??????? /two/b.txt".into(),
                },
                crate::remote::RemoteRemoveFailure {
                    path: "/two/c.txt".into(),
                    message: "??????? /two/c.txt".into(),
                },
            ],
        };
        // Dialog closed: the report replaces whatever was there.
        let (rows, removed) = merge_removal_failures(false, vec![], 0, &first);
        assert_eq!(rows.len(), 1);
        assert_eq!(removed, 2);
        // Dialog already open: the new failures are appended, counters add up.
        let (rows, removed) = merge_removal_failures(true, rows, removed, &second);
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0].0, "/one/a.txt");
        assert_eq!(rows[1].0, "/two/b.txt");
        assert_eq!(rows[2].0, "/two/c.txt");
        assert_eq!(removed, 5);
        // A fresh dialog starts empty after the user dismissed the old one.
        let (rows, removed) = merge_removal_failures(false, vec![], 0, &second);
        assert_eq!(rows.len(), 2);
        assert_eq!(removed, 3);
    }

    #[test]
    fn an_illegal_remote_name_is_refused_before_the_network() {
        // The name of a new directory and the new name of a renamed entry are
        // checked locally: an illegal name must never cost a second on the
        // network and must never reach the server.
        assert!(crate::remote::validate_remote_entry_name("b156-new").is_ok());
        assert!(crate::remote::validate_remote_entry_name("").is_err());
        assert!(crate::remote::validate_remote_entry_name(".").is_err());
        assert!(crate::remote::validate_remote_entry_name("..").is_err());
        assert!(crate::remote::validate_remote_entry_name("a/b").is_err());
        assert!(crate::remote::validate_remote_entry_name("a\\b").is_err());
        assert!(crate::remote::validate_remote_entry_name("a\u{1}b").is_err());
    }

    #[test]
    fn the_progress_line_names_the_direction_the_files_and_the_bytes() {
        // The line of the header of the listing is the only place where the
        // user sees a transfer running: it must say which way the transfer
        // goes, how many files are done and how many bytes are done.
        let progress = crate::remote::TransferProgress {
            files_done: 2,
            files_total: 5,
            bytes_done: 1024,
            bytes_total: 4096,
            current_path: "/pub/a.txt".into(),
        };
        let text = format_transfer_progress(RemoteTransferDirection::Upload, &progress);
        assert!(text.contains("上传"));
        assert!(text.contains("2/5 个文件"));
        assert!(text.contains("/pub/a.txt"));

        let download = crate::remote::TransferProgress {
            files_done: 1,
            files_total: 1,
            bytes_done: 10,
            bytes_total: 10,
            current_path: String::new(),
        };
        let text = format_transfer_progress(RemoteTransferDirection::Download, &download);
        assert!(text.contains("下载"));
        assert!(text.contains("1/1 个文件"));
    }

    #[test]
    fn the_report_counts_the_files_the_directories_and_the_skipped_entries() {
        // A skipped entry is NOT a failure: the remote already has a file
        // with that name. The toast has to say so instead of hiding it.
        let mut report = crate::remote::RemoteTransferReport::default();
        report.transferred_files = 3;
        report.transferred_dirs = 1;
        report.total_bytes = 2048;
        report.skipped.push(crate::remote::RemoteTransferSkip::new(
            "/pub/a.txt",
            crate::remote::RemoteTransferSkipReason::AlreadyExists,
        ));
        let (title, message) = format_transfer_report(RemoteTransferDirection::Upload, &report);
        assert_eq!(title, "上传完成");
        assert!(message.contains("3 个文件"));
        assert!(message.contains("1 个目录"));
        assert!(message.contains("跳过 1 项"));
    }

    #[test]
    fn the_report_of_a_failed_transfer_names_the_first_failure() {
        let mut report = crate::remote::RemoteTransferReport::default();
        report.failures.push(crate::remote::RemoteTransferFailure::new(
            "/pub/b.txt",
            "写入被拒绝",
        ));
        let (title, message) = format_transfer_report(RemoteTransferDirection::Download, &report);
        assert_eq!(title, "下载完成");
        assert!(message.contains("失败 1 项"));
        assert!(message.contains("/pub/b.txt"));
        assert!(message.contains("写入被拒绝"));
    }

    #[test]
    fn the_report_of_a_cancelled_transfer_says_so_and_keeps_the_counters() {
        // A cancelled transfer is neither a success nor a failure: the
        // toast says "已取消" and still reports what made it through.
        let mut report = crate::remote::RemoteTransferReport::default();
        report.transferred_files = 1;
        report.total_bytes = 10;
        report.cancelled = true;
        let (title, message) = format_transfer_report(RemoteTransferDirection::Upload, &report);
        assert_eq!(title, "已取消上传");
        assert!(message.contains("已传输 1 个文件"));
        assert!(message.contains("已取消"));
    }

    #[test]
    fn a_user_skipped_entry_is_reported_as_skipped_by_choice() {
        let mut report = crate::remote::RemoteTransferReport::default();
        report.skipped.push(crate::remote::RemoteTransferSkip::new(
            "/pub/a.txt",
            crate::remote::RemoteTransferSkipReason::UserSkipped,
        ));
        let (_title, message) = format_transfer_report(RemoteTransferDirection::Download, &report);
        assert!(message.contains("跳过 1 项"));
        assert!(message.contains("你选择了跳过"));
    }

    #[test]
    fn a_scanned_share_row_reads_as_a_unc_path_and_a_host_only_row_asks_for_the_share() {
        // Batch 165: the result list of the mount dialog shows the UNC path
        // as the title and the computer name / remark as the detail; a host
        // that lists no share keeps the share empty and asks the user to type
        // it, so picking the row never fills a made-up share name.
        let share = network_share_row(crate::dir_reader::NetworkShareEntry {
            host: "192.168.1.20".into(),
            share: Some("public".into()),
            remark: Some("公共文件".into()),
            host_name: Some("NAS".into()),
        });
        assert_eq!(share.title, "\\\\192.168.1.20\\public");
        assert_eq!(share.host, "192.168.1.20");
        assert_eq!(share.share, "public");
        assert!(share.detail.contains("计算机名 NAS"));
        assert!(share.detail.contains("公共文件"));

        let host_only = network_share_row(crate::dir_reader::NetworkShareEntry {
            host: "192.168.1.21".into(),
            share: None,
            remark: None,
            host_name: None,
        });
        assert_eq!(host_only.title, "\\\\192.168.1.21");
        assert_eq!(host_only.share, "");
        assert!(host_only.detail.contains("手动填写共享名"));
    }

    // Batch 188: the "拓展功能" card lists the installed extensions of the
    // registry (`installedExtensions`), falling back to the id when the
    // manifest has no name, and keeps the enabled flag of each entry.

    #[test]
    fn extension_rows_follow_the_installed_registry() {
        let text = r#"{
            "installedExtensions": {
                "z.ext": { "enabled": true, "manifest": { "name": "Zeta", "version": "1.2.3", "description": "zeta desc" } },
                "a.ext": { "enabled": false, "manifest": { "version": "0.1.0" }, "localSourcePath": "C:\\ext\\a" }
            }
        }"#;
        let rows = extension_rows_from_registry(text);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].id.as_str(), "a.ext");
        assert_eq!(rows[0].name.as_str(), "a.ext");
        assert_eq!(rows[0].version.as_str(), "0.1.0");
        assert_eq!(rows[0].detail.as_str(), "C:\\ext\\a");
        assert!(!rows[0].enabled);
        assert_eq!(rows[1].id.as_str(), "z.ext");
        assert_eq!(rows[1].name.as_str(), "Zeta");
        assert_eq!(rows[1].version.as_str(), "1.2.3");
        assert_eq!(rows[1].detail.as_str(), "zeta desc");
        assert!(rows[1].enabled);
    }

    #[test]
    fn extension_rows_tolerate_an_empty_or_broken_registry() {
        assert!(extension_rows_from_registry("{}").is_empty());
        assert!(extension_rows_from_registry("not json").is_empty());
    }

    // Batch 192: the extension detail page reads one installed extension and
    // formats its manifest metadata, with defaults for missing fields.

    #[test]
    fn extension_detail_formats_the_manifest_metadata() {
        let text = r#"{
            "installedExtensions": {
                "demo.ext": {
                    "enabled": true,
                    "installedAt": 1793201129329,
                    "autoUpdate": true,
                    "localSourcePath": "C:\\ext\\demo",
                    "manifest": {
                        "name": "Demo Extension",
                        "version": "2.0.0",
                        "description": "demo desc",
                        "publisher": { "name": "Kizemo" },
                        "license": "MIT",
                        "categories": ["Productivity", "Navigation"],
                        "permissions": ["fs.read"],
                        "activationEvents": ["onStartup"],
                        "repository": { "url": "https://example.com/demo" },
                        "contributes": { "commands": [
                            { "id": "demo.run", "title": "Run Demo" },
                            { "id": "demo.stop", "title": "Stop Demo" }
                        ] }
                    }
                }
            }
        }"#;
        let detail = extension_detail_from_registry(text, "demo.ext").expect("detail");
        assert_eq!(detail.id, "demo.ext");
        assert_eq!(detail.name, "Demo Extension");
        assert_eq!(detail.version, "2.0.0");
        assert!(detail.enabled);
        assert!(detail.body.contains("demo desc"));
        assert!(detail.body.contains("Kizemo"));
        assert!(detail.body.contains("MIT"));
        assert!(detail.body.contains("Productivity、Navigation"));
        assert!(detail.body.contains("fs.read"));
        assert!(detail.body.contains("onStartup"));
        assert!(detail.body.contains("共 2 条 — Run Demo、Stop Demo"));
        assert!(detail.body.contains("https://example.com/demo"));
        assert!(detail.body.contains("C:\\ext\\demo"));
        assert!(detail.body.contains("自动更新\n开启"));
    }

    #[test]
    fn extension_detail_tolerates_missing_fields_and_unknown_ids() {
        let text = r#"{
            "installedExtensions": {
                "bare.ext": { "manifest": { "version": "0.1.0" } }
            }
        }"#;
        let detail = extension_detail_from_registry(text, "bare.ext").expect("detail");
        assert_eq!(detail.name, "bare.ext");
        assert!(!detail.enabled);
        assert!(detail.body.contains("未提供描述"));
        assert!(detail.body.contains("未声明"));
        assert!(detail.body.contains("无（非本地安装）"));
        assert!(detail.body.contains("自动更新\n关闭"));
        assert!(extension_detail_from_registry(text, "missing.ext").is_none());
        assert!(extension_detail_from_registry("{}", "bare.ext").is_none());
        assert!(extension_detail_from_registry("not json", "bare.ext").is_none());
    }

    // Batch 189: the tab strip takes the last path segment as the chip title,
    // falling back to the whole path for a drive or filesystem root.

    #[test]
    fn tab_title_uses_the_last_segment_and_falls_back_to_the_root_path() {
        assert_eq!(tab_title(Path::new(r"C:\Users\demo\Documents")), "Documents");
        assert_eq!(tab_title(Path::new(r"C:\")), r"C:\");
        assert_eq!(tab_title(Path::new("/")), "/");
    }

    fn tab_snapshot(id: i32, directory: &Path) -> TabSnapshot {
        TabSnapshot {
            id,
            directory: directory.to_path_buf(),
            back: Vec::new(),
            forward: Vec::new(),
        }
    }

    #[test]
    fn tab_rows_mark_only_the_active_tab() {
        let rows = tab_rows(
            &[
                tab_snapshot(0, Path::new(r"C:\work")),
                tab_snapshot(7, Path::new(r"D:\media")),
            ],
            1,
        );
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].id, 0);
        assert_eq!(rows[0].title.as_str(), "work");
        assert!(!rows[0].active);
        assert_eq!(rows[1].id, 7);
        assert_eq!(rows[1].title.as_str(), "media");
        assert!(rows[1].active);
    }

    #[test]
    fn tab_after_close_keeps_the_last_tab_and_picks_a_neighbour() {
        assert_eq!(tab_after_close(1, 0, 0), None);
        assert_eq!(tab_after_close(3, 1, 2), Some((1, false)));
        assert_eq!(tab_after_close(3, 1, 0), Some((0, false)));
        assert_eq!(tab_after_close(3, 2, 2), Some((1, true)));
        assert_eq!(tab_after_close(3, 0, 1), Some((0, false)));
    }

    // Batch 190: the changelog parser turns the bundled markdown into one
    // entry per version heading and removes the markdown decoration.

    #[test]
    fn parse_changelog_splits_versions_and_cleans_the_body() {
        let text = "# 更新日志\n\n## [1.2.0] - 2026 年 12 月\n\n**摘要：** 新版本\n\n### 改了什么\n\n**新增** **标签栏** —— 多标签\n";
        let entries = parse_changelog(text);
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].title.as_str(), "1.2.0 · 2026 年 12 月");
        let body = entries[0].body.as_str();
        assert!(body.contains("摘要： 新版本"));
        assert!(body.contains("新增 · 标签栏 —— 多标签"));
        assert!(!body.contains('*'));
        assert!(!body.contains("改了什么"));
    }

    #[test]
    fn bundled_changelog_has_many_versions() {
        let entries = parse_changelog(BUNDLED_CHANGELOG);
        assert!(entries.len() > 10, "expected many versions, got {}", entries.len());
        assert!(entries[0].title.as_str().contains('·'));
    }

    // Batch 191: the archive browser only accepts the archive suffixes and
    // shows folder item counts and file sizes.

    #[test]
    fn browsable_archive_suffixes_are_recognised() {
        assert!(is_browsable_archive(Path::new(r"C:\demo.zip")));
        assert!(is_browsable_archive(Path::new(r"C:\demo.ZIP")));
        assert!(is_browsable_archive(Path::new(r"C:\demo.tar.gz")));
        assert!(!is_browsable_archive(Path::new(r"C:\demo.txt")));
        assert!(!is_browsable_archive(Path::new(r"C:\.zip")));
    }

    #[test]
    fn archive_rows_show_item_counts_and_file_sizes() {
        let dir = crate::dir_reader::types::DirEntry {
            name: "docs".to_string(),
            ext: None,
            path: "docs".to_string(),
            size: 0,
            item_count: Some(3),
            modified_time: 0,
            accessed_time: 0,
            created_time: 0,
            mime: None,
            is_file: false,
            is_dir: true,
            is_symlink: false,
            is_hidden: false,
            link_type: None,
            link_target: None,
            link_status: None,
            hard_link_count: None,
            entry_id: None,
            thumbnail_url: None,
        };
        let file = crate::dir_reader::types::DirEntry {
            name: "readme.txt".to_string(),
            ext: Some("txt".to_string()),
            path: "readme.txt".to_string(),
            size: 2048,
            item_count: None,
            modified_time: 0,
            accessed_time: 0,
            created_time: 0,
            mime: None,
            is_file: true,
            is_dir: false,
            is_symlink: false,
            is_hidden: false,
            link_type: None,
            link_target: None,
            link_status: None,
            hard_link_count: None,
            entry_id: None,
            thumbnail_url: None,
        };
        let rows = archive_rows(&[dir, file]);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].name.as_str(), "docs");
        assert_eq!(rows[0].detail.as_str(), "3 项");
        assert!(rows[0].is_dir);
        assert_eq!(rows[1].name.as_str(), "readme.txt");
        assert_eq!(rows[1].detail.as_str(), "2.0 KB");
        assert!(!rows[1].is_dir);
    }

    // Batch 193: the online update section of the about card.

    #[test]
    fn external_links_are_limited_to_the_project_own_sites() {
        assert!(is_allowed_external_url("https://github.com/kizemo/FluxFile"));
        assert!(is_allowed_external_url("https://github.com/kizemo/FluxFile/issues/"));
        assert!(is_allowed_external_url(
            "https://github.com/kizemo/FluxFile/releases/tag/v5.2.0"
        ));
        assert!(is_allowed_external_url("https://www.aiec.fun"));
        // The release page of the version manifest carries a path.
        assert!(is_allowed_external_url("https://www.aiec.fun/fluxfile/"));
        assert!(!is_allowed_external_url("https://www.aiec.fun.evil.example/"));
        assert!(!is_allowed_external_url("https://github.com/kizemo/FluxFileEvil"));
        assert!(!is_allowed_external_url("http://github.com/kizemo/FluxFile"));
        assert!(!is_allowed_external_url("https://example.com/"));
    }

    #[test]
    fn update_status_text_reports_both_outcomes() {
        let up_to_date = crate::app_updater::UpdateCheckResult {
            update_available: false,
            latest_version: "5.1.4".into(),
            release_url: String::new(),
            installer_download_url: None,
            installer_file_name: None,
            notes: None,
            pub_date: None,
            sha256: None,
            source: "aiec.fun".into(),
        };
        assert_eq!(update_status_text(&up_to_date, "5.1.4"), "已是最新版本（5.1.4）");

        let newer = crate::app_updater::UpdateCheckResult {
            update_available: true,
            latest_version: "5.2.0".into(),
            release_url: "https://www.aiec.fun/fluxfile/".into(),
            installer_download_url: Some("https://www.aiec.fun/fluxfile/FluxFile_5.2.0_x64-setup.exe".into()),
            installer_file_name: Some("FluxFile_5.2.0_x64-setup.exe".into()),
            notes: Some("**Summary:** something new".into()),
            pub_date: Some("2026-12-28T00:00:00Z".into()),
            sha256: Some("abc".into()),
            source: "GitHub".into(),
        };
        assert_eq!(update_status_text(&newer, "5.1.4"), "发现新版本 5.2.0（来源 GitHub）");
    }

    #[test]
    fn update_notes_preview_is_short_and_never_splits_a_character() {
        assert_eq!(update_notes_preview(None), "");
        assert_eq!(update_notes_preview(Some("   ")), "");
        assert_eq!(update_notes_preview(Some("短说明")), "短说明");
        let long = "字".repeat(UPDATE_NOTES_PREVIEW_CHARS + 50);
        let preview = update_notes_preview(Some(long.as_str()));
        assert_eq!(preview.chars().count(), UPDATE_NOTES_PREVIEW_CHARS + 1);
        assert!(preview.ends_with('…'));
    }

    // Batch 201: the password dialog classifies the password failures of the
    // archive backend and shows a Chinese sentence for the wrong password.

    #[test]
    fn archive_password_errors_are_classified_and_speak_chinese() {
        assert_eq!(
            archive_password_error_kind("__ARCHIVE_PASSWORD_REQUIRED__"),
            Some(PasswordErrorKind::Required)
        );
        assert_eq!(
            archive_password_error_kind("__ARCHIVE_WRONG_PASSWORD__"),
            Some(PasswordErrorKind::Wrong)
        );
        assert_eq!(
            archive_password_error_kind("Failed to read entry: provided password is incorrect"),
            Some(PasswordErrorKind::Wrong)
        );
        assert_eq!(
            archive_password_error_kind("maybe incorrect password"),
            Some(PasswordErrorKind::Wrong)
        );
        assert_eq!(
            archive_password_error_kind(
                "Failed to read entry: unsupported Zip archive: Password required to decrypt file"
            ),
            Some(PasswordErrorKind::Required)
        );
        assert_eq!(
            archive_password_error_kind("Failed to write 'x': denied"),
            None
        );

        let wrong = "密码不正确，请重新输入。";
        assert!(!wrong.chars().any(|letter| letter.is_ascii_alphabetic()));
        assert_eq!(archive_password_error_kind(wrong), None);
    }

    // Batch 212: the quick access page reads the favorites of the Vue build
    // out of `user-stats.json`. These tests lock the parsing down: the
    // categories keep the order of the file, the "全部" row comes first and
    // the rows of the right column follow the selected category.

    const FAVORITES_JSON: &str = r#"{
        "favoriteCategories": [
            { "createdAt": 1792066121800, "id": "cat-b", "name": "办公" },
            { "createdAt": 1792058292552, "id": "cat-a", "name": "数据" }
        ],
        "favorites": [
            { "addedAt": 1, "categoryId": "cat-a", "isFile": false, "path": "E:/data/one" },
            { "addedAt": 2, "categoryId": "cat-b", "isFile": false, "path": "E:/work/two" },
            { "addedAt": 3, "categoryId": "cat-a", "isFile": false, "path": "E:/data/three" }
        ]
    }"#;

    #[test]
    fn favorites_are_parsed_in_the_order_of_the_file() {
        let (categories, favorites) = parse_favorites(FAVORITES_JSON);
        assert_eq!(categories.len(), 2);
        assert_eq!(categories[0].id, "cat-b");
        assert_eq!(categories[0].name, "办公");
        assert_eq!(categories[1].id, "cat-a");
        assert_eq!(favorites.len(), 3);
        assert_eq!(favorites[0].path, "E:/data/one");
        assert_eq!(favorites[2].path, "E:/data/three");
    }

    #[test]
    fn the_all_row_comes_first_and_carries_the_total_count() {
        let (categories, favorites) = parse_favorites(FAVORITES_JSON);
        let rows = favorite_category_rows(&categories, &favorites, "");
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0].name, "全部");
        assert_eq!(rows[0].id, "");
        assert_eq!(rows[0].count, 3);
        assert!(rows[0].selected);
        assert_eq!(rows[1].count, 1);
        assert_eq!(rows[2].count, 2);
    }

    #[test]
    fn selecting_a_category_filters_the_rows_and_marks_the_row() {
        let (categories, favorites) = parse_favorites(FAVORITES_JSON);
        let rows = favorite_category_rows(&categories, &favorites, "cat-a");
        assert!(!rows[0].selected);
        assert!(rows[2].selected);

        let visible = favorite_rows(&favorites, "cat-a");
        assert_eq!(visible.len(), 2);
        assert_eq!(visible[0].path, "E:/data/one");
        assert_eq!(visible[1].path, "E:/data/three");

        let all = favorite_rows(&favorites, "");
        assert_eq!(all.len(), 3);
    }

    #[test]
    fn an_empty_alias_falls_back_to_the_file_name() {
        let (categories, favorites) = parse_favorites(
            r#"{
                "favoriteCategories": [],
                "favorites": [
                    { "addedAt": 1, "alias": "", "isFile": false, "path": "E:/data/named" },
                    { "addedAt": 2, "alias": "   ", "isFile": false, "path": "E:/data/blank" },
                    { "addedAt": 3, "alias": "我的别名", "isFile": false, "path": "E:/data/aliased" }
                ]
            }"#,
        );
        assert!(categories.is_empty());
        assert_eq!(favorites.len(), 3);
        assert_eq!(favorites[0].name, "named");
        assert_eq!(favorites[1].name, "blank");
        assert_eq!(favorites[2].name, "我的别名");
    }

    #[test]
    fn favorites_without_a_category_get_their_own_row() {
        let (categories, favorites) = parse_favorites(
            r#"{
                "favoriteCategories": [
                    { "createdAt": 1, "id": "cat-a", "name": "数据" }
                ],
                "favorites": [
                    { "addedAt": 1, "categoryId": "cat-a", "isFile": false, "path": "E:/data/one" },
                    { "addedAt": 2, "isFile": false, "path": "E:/data/loose" },
                    { "addedAt": 3, "categoryId": null, "isFile": false, "path": "E:/data/nullcat" }
                ]
            }"#,
        );
        let rows = favorite_category_rows(&categories, &favorites, "");
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0].name, "全部");
        assert_eq!(rows[0].count, 3);
        assert_eq!(rows[1].id, "cat-a");
        assert_eq!(rows[1].count, 1);
        assert_eq!(rows[2].name, "未分类");
        assert_eq!(rows[2].id, UNCATEGORIZED_CATEGORY_ID);
        assert_eq!(rows[2].count, 2);

        let visible = favorite_rows(&favorites, UNCATEGORIZED_CATEGORY_ID);
        assert_eq!(visible.len(), 2);
        assert_eq!(visible[0].path, "E:/data/loose");
        assert_eq!(visible[1].path, "E:/data/nullcat");

        let scoped = favorite_rows(&favorites, "cat-a");
        assert_eq!(scoped.len(), 1);
        assert_eq!(scoped[0].path, "E:/data/one");
    }

    #[test]
    fn a_malformed_favorites_file_yields_no_rows_instead_of_panicking() {
        let (categories, favorites) = parse_favorites("{ not json");
        assert!(categories.is_empty());
        assert!(favorites.is_empty());
    }

}
