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
//   --native-ui-active=<page>       navigator | dashboard | personal | remote | settings
//                                 (batch 152: "drives" is a hover panel of the rail,
//                                 not a page, so it is not a valid start page)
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
    import { FileEntry, TreeNode, ToastItem, MenuItem, PopupItem, DriveEntry } from "../ui/models.slint";
    export { AppShell, Theme, FileEntry, TreeNode, ToastItem, MenuItem, PopupItem, DriveEntry }
}

use std::sync::{Arc, Mutex};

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
    "personal",
    "remote",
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
            label: "复制路径".into(),
            action: "copy-path".into(),
            enabled: true,
        },
        MenuItem {
            id: 2,
            label: "打开路径…".into(),
            action: "open-path".into(),
            enabled: true,
        },
        MenuItem {
            id: 3,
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

    let mut guard = state.lock().unwrap();
    guard.selected_index = -1;
    guard.selected_count = 0;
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

    // The drive hover panel (batch 152) shows the drives of the machine. The
    // list is read once at start-up and stays as is while the window lives.
    let drives = drive_entries();
    ui.set_drive_count(drives.len() as i32);
    ui.set_drive_entries(slint::ModelRc::new(slint::VecModel::<DriveEntry>::from(drives)));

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
            let allowed = url.starts_with("https://github.com/kizemo/FluxFile")
                || url == "https://www.aiec.fun";
            if !allowed {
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
            app.set_dialog_visible(false);
            let purpose = { state.lock().unwrap().dialog_purpose };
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;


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
}
