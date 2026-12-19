// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! FORK-MODIFICATION 2026-12-19（批次 90）：「归档作为可浏览文件夹」后端实现。
//!
//! 路径协议：
//! `sfm://archive/<归档本机绝对路径（正斜杠）>::<归档内相对路径（正斜杠，无首尾斜杠，根为空）>`
//!
//! - 批次 90 首期只支持 **zip**；FORK-MODIFICATION 2026-12-19（批次 91）按
//!   `ArchiveFormat` 枚举分派，扩展到 **tar / tar.gz / tar.bz2 / tar.xz / 7z / rar**。
//!   单文件压缩（gz / bz2 / xz）与认不出的扩展名仍返回带
//!   `__ARCHIVE_BROWSE_UNSUPPORTED__` 标记的不支持错误。
//! - 只读：不写任务文件系统，不创建临时解压目录。
//! - 条目名解码沿用 `archive::encoding` 的探测结果（与解压链路一致）；
//!   目录树在内存里一次构建，隐式父目录自动补齐。
//! - 加密归档（7z 加密头 / rar 加密头）无法只凭元数据列出条目，打开时报错。

use std::collections::BTreeMap;
use std::fs;
use std::io::Read;
use std::path::Path;

use serde::{Deserialize, Serialize};
use zip::ZipArchive;

use super::encoding::{decode_zip_entry_path_str, detect_zip_entry_encoding};
use super::formats::ArchiveFormat;
use crate::dir_reader::read::get_mime_type;
use crate::dir_reader::types::{DirContents, DirEntry, OpenedDirectoryTimes};
use crate::utils::{metadata_times_unix_ms, normalize_path, path_extension_lowercase};

/// 归档路径 scheme（不含尾斜杠）。
pub const ARCHIVE_SCHEME: &str = "sfm://archive";
const ARCHIVE_PREFIX: &str = "sfm://archive/";
const INNER_SEPARATOR: &str = "::";

const ARCHIVE_ERROR_BROWSE_UNSUPPORTED: &str =
    "__ARCHIVE_BROWSE_UNSUPPORTED__";

/// 解析后的归档路径。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchivePath {
    /// 归档文件的本机绝对路径（正斜杠、无尾斜杠）。
    pub archive_path: String,
    /// 归档内相对路径（正斜杠、无首尾斜杠；根为空串）。
    pub inner_path: String,
}

/// 一条路径是不是归档协议路径（整段等于 scheme，或 scheme 后紧跟 `/`）。
pub fn is_archive_path(path: &str) -> bool {
    let trimmed = path.trim();
    trimmed == ARCHIVE_SCHEME
        || trimmed
            .strip_prefix(ARCHIVE_SCHEME)
            .is_some_and(|rest| rest.starts_with('/'))
}

/// 把内部路径归一并切成安全段；遇到 `.` / `..` / 非法段返回 `None`。
fn split_inner_segments(inner_path: &str) -> Option<Vec<String>> {
    let normalized = inner_path.replace('\\', "/");
    let mut segments = Vec::new();

    for segment in normalized.split('/') {
        if segment.is_empty() || segment == "." {
            continue;
        }
        if segment == ".." || segment.contains(':') || segment.contains('\0') {
            return None;
        }
        segments.push(segment.to_string());
    }

    Some(segments)
}

/// 构造归档路径。`inner_path` 会被归一并去掉首尾斜杠。
pub fn build_archive_path(archive_path: &str, inner_path: &str) -> String {
    let archive = normalize_path(archive_path.trim())
        .trim_end_matches('/')
        .to_string();
    let inner = split_inner_segments(inner_path)
        .map(|segments| segments.join("/"))
        .unwrap_or_default();

    format!("{}{}{}{}", ARCHIVE_PREFIX, archive, INNER_SEPARATOR, inner)
}

/// 解析归档协议路径；不是归档路径或格式非法时返回 `None`。
pub fn parse_archive_path(path: &str) -> Option<ArchivePath> {
    let trimmed = path.trim();
    let rest = trimmed.strip_prefix(ARCHIVE_PREFIX)?;
    let (archive_raw, inner_raw) = match rest.split_once(INNER_SEPARATOR) {
        Some((archive, inner)) => (archive, inner),
        None => (rest, ""),
    };

    let archive_path = normalize_path(archive_raw.trim()).trim_end_matches('/').to_string();
    if archive_path.is_empty() {
        return None;
    }

    let segments = split_inner_segments(inner_raw)?;
    let inner_path = segments.join("/");

    Some(ArchivePath {
        archive_path,
        inner_path,
    })
}

struct TreeDir {
    children: BTreeMap<String, TreeNode>,
    modified_ms: u64,
}

enum TreeNode {
    Dir(TreeDir),
    File { size: u64, modified_ms: u64 },
}

impl TreeNode {
    fn as_dir(&self) -> Option<&TreeDir> {
        match self {
            TreeNode::Dir(dir) => Some(dir),
            TreeNode::File { .. } => None,
        }
    }
}

fn new_dir(modified_ms: u64) -> TreeDir {
    TreeDir {
        children: BTreeMap::new(),
        modified_ms,
    }
}

/// 把 zip 的 MS-DOS 时间转成 unix 毫秒（按 UTC 解释，仅用于展示排序/显示）。
fn zip_datetime_to_unix_ms(date_time: zip::DateTime) -> u64 {
    let year = date_time.year() as i64;
    let month = date_time.month() as i64;
    let day = date_time.day() as i64;
    let hour = date_time.hour() as i64;
    let minute = date_time.minute() as i64;
    let second = date_time.second() as i64;

    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return 0;
    }

    // Howard Hinnant 的 civil_from_days 逆算法：把公历日期转成 1970-01-01 起的天数。
    let y = if month <= 2 { year - 1 } else { year };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146097 + doe - 719468;

    if days < 0 {
        return 0;
    }

    let seconds = days * 86_400 + hour * 3_600 + minute * 60 + second;
    (seconds as u64) * 1000
}

struct DecodedZipEntry {
    name: String,
    size: u64,
    is_dir: bool,
    modified_ms: u64,
}

fn decode_entry_name(raw: &[u8], detected_encoding: Option<&str>) -> Option<String> {
    if let Ok(utf8) = std::str::from_utf8(raw) {
        return Some(utf8.to_string());
    }

    if let Some(encoding_label) = detected_encoding {
        if let Ok(decoded) = decode_zip_entry_path_str(raw, encoding_label) {
            return Some(decoded);
        }
    }

    let lossy = String::from_utf8_lossy(raw).to_string();
    if lossy.is_empty() { None } else { Some(lossy) }
}

fn insert_entry(root: &mut TreeDir, segments: &[String], is_dir: bool, size: u64, modified_ms: u64) {
    let Some((first, rest)) = segments.split_first() else {
        return;
    };

    if rest.is_empty() && !is_dir {
        root.children
            .entry(first.clone())
            .and_modify(|_| {})
            .or_insert(TreeNode::File { size, modified_ms });
        return;
    }

    let child = root
        .children
        .entry(first.clone())
        .or_insert_with(|| TreeNode::Dir(new_dir(modified_ms)));

    match child {
        TreeNode::Dir(dir) => {
            if modified_ms > dir.modified_ms {
                dir.modified_ms = modified_ms;
            }
            insert_entry(dir, rest, is_dir, size, modified_ms);
        }
        TreeNode::File { .. } => {
            // 同名既作文件又作目录：保持文件，忽略冲突目录条目。
        }
    }
}

/// 各格式统一成的一条已解码条目。
struct ListedEntry {
    name: String,
    size: u64,
    is_dir: bool,
    modified_ms: u64,
}

fn system_time_to_unix_ms(time: std::time::SystemTime) -> u64 {
    time.duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}

/// 所有可浏览格式共用的建树入口：跳过 `..` / 非法段（zip-slip 类路径）。
fn insert_listed_entries(root: &mut TreeDir, entries: Vec<ListedEntry>) {
    for entry in entries {
        let normalized = entry.name.replace('\\', "/");
        let Some(segments) = split_inner_segments(&normalized) else {
            continue;
        };
        if segments.is_empty() {
            continue;
        }
        let entry_is_dir =
            entry.is_dir || normalized.ends_with('/') || normalized.ends_with('\\');
        insert_entry(root, &segments, entry_is_dir, entry.size, entry.modified_ms);
    }
}

fn collect_zip_entries(archive_path: &Path) -> Result<Vec<ListedEntry>, String> {
    let file = fs::File::open(archive_path)
        .map_err(|error| format!("Failed to open archive: {}", error))?;
    let mut archive =
        ZipArchive::new(file).map_err(|error| format!("Failed to read archive: {}", error))?;

    let mut raw_entries: Vec<(Vec<u8>, u64, bool, u64)> = Vec::with_capacity(archive.len());
    let mut non_utf8_samples: Vec<Vec<u8>> = Vec::new();

    for index in 0..archive.len() {
        let entry = match archive.by_index(index) {
            Ok(entry) => entry,
            Err(error) => {
                return Err(format!("Failed to read entry: {}", error));
            }
        };
        let raw_name = entry.name_raw().to_vec();
        if std::str::from_utf8(&raw_name).is_err() {
            non_utf8_samples.push(raw_name.clone());
        }
        let modified_ms = entry.last_modified().map(zip_datetime_to_unix_ms).unwrap_or(0);
        raw_entries.push((raw_name, entry.size(), entry.is_dir(), modified_ms));
    }

    let detected_encoding = if non_utf8_samples.is_empty() {
        None
    } else {
        detect_zip_entry_encoding(&non_utf8_samples)
    };

    let mut listed = Vec::with_capacity(raw_entries.len());
    for (raw_name, size, is_dir, modified_ms) in raw_entries {
        let Some(decoded) = decode_entry_name(&raw_name, detected_encoding.as_deref()) else {
            continue;
        };
        listed.push(ListedEntry {
            name: decoded,
            size,
            is_dir,
            modified_ms,
        });
    }
    Ok(listed)
}

/// tar 流（未压缩或已套解码器）的条目元数据；只读包头，不解包数据。
fn collect_tar_entries<R: Read>(reader: R) -> Result<Vec<ListedEntry>, String> {
    let mut archive = tar::Archive::new(reader);
    let entries = archive
        .entries()
        .map_err(|error| format!("Failed to read tar archive: {}", error))?;
    let mut listed = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|error| format!("Failed to read tar entry: {}", error))?;
        let header = entry.header();
        let raw_name = entry.path_bytes();
        let name = String::from_utf8_lossy(&raw_name).to_string();
        let size = header.size().unwrap_or(0);
        let is_dir = header.entry_type().is_dir() || name.ends_with('/');
        let modified_ms = header.mtime().unwrap_or(0).saturating_mul(1000);
        listed.push(ListedEntry {
            name,
            size,
            is_dir,
            modified_ms,
        });
    }
    Ok(listed)
}

fn open_archive_file(archive_path: &Path) -> Result<fs::File, String> {
    fs::File::open(archive_path)
        .map_err(|error| format!("Failed to open archive: {}: {}", archive_path.display(), error))
}

/// 7z 只读元数据：`ArchiveReader::open` 解析头信息，`archive().files` 直接给出条目表，
/// 不解压数据流。加密头（无密码无法读取文件表）会在这里报错。
fn collect_sevenz_entries(archive_path: &Path) -> Result<Vec<ListedEntry>, String> {
    use sevenz_rust2::{ArchiveReader, Password};

    let reader = ArchiveReader::open(archive_path, Password::empty())
        .map_err(|error| format!("Failed to open 7z archive: {}", error))?;

    Ok(reader
        .archive()
        .files
        .iter()
        .map(|entry| ListedEntry {
            name: entry.name.clone(),
            size: entry.size,
            is_dir: entry.is_directory,
            modified_ms: if entry.has_last_modified_date {
                system_time_to_unix_ms(entry.last_modified_date.into())
            } else {
                0
            },
        })
        .collect())
}

/// rar 只读元数据：`RarArchive::open` 走 header-only 解析，`indexed_member_infos`
/// 给出文件名 / 原始大小 / 时间。加密头会在这里报错。
fn collect_rar_entries(archive_path: &Path) -> Result<Vec<ListedEntry>, String> {
    use unrar_rs::RarArchive;

    let file = open_archive_file(archive_path)?;
    let archive = RarArchive::open(file)
        .map_err(|error| format!("Failed to open rar archive: {}", error))?;

    Ok(archive
        .indexed_member_infos()
        .into_iter()
        .map(|member| ListedEntry {
            name: member.info.name,
            size: member.info.unpacked_size.unwrap_or(0),
            is_dir: member.info.is_directory,
            modified_ms: member.info.mtime.map(system_time_to_unix_ms).unwrap_or(0),
        })
        .collect())
}

fn build_archive_tree(archive_path: &Path) -> Result<(TreeDir, fs::Metadata), String> {
    let format = ArchiveFormat::from_path(archive_path);
    let browsable = matches!(
        format,
        Some(
            ArchiveFormat::Zip
                | ArchiveFormat::Tar
                | ArchiveFormat::TarGz
                | ArchiveFormat::TarBz2
                | ArchiveFormat::TarXz
                | ArchiveFormat::SevenZ
                | ArchiveFormat::Rar
        )
    );
    if !browsable {
        return Err(format!(
            "{}Only zip, tar, 7z and rar archives can be browsed as folders: {}",
            ARCHIVE_ERROR_BROWSE_UNSUPPORTED,
            archive_path.display()
        ));
    }

    let metadata = fs::metadata(archive_path).map_err(|error| {
        format!(
            "Failed to access archive: {}: {}",
            archive_path.display(),
            error
        )
    })?;

    let entries = match format {
        Some(ArchiveFormat::Zip) => collect_zip_entries(archive_path)?,
        Some(ArchiveFormat::Tar) => collect_tar_entries(open_archive_file(archive_path)?)?,
        Some(ArchiveFormat::TarGz) => {
            let decoder = flate2::read::GzDecoder::new(open_archive_file(archive_path)?);
            collect_tar_entries(decoder)?
        }
        Some(ArchiveFormat::TarBz2) => {
            let decoder = bzip2::read::BzDecoder::new(open_archive_file(archive_path)?);
            collect_tar_entries(decoder)?
        }
        Some(ArchiveFormat::TarXz) => {
            let decoder = xz2::read::XzDecoder::new(open_archive_file(archive_path)?);
            collect_tar_entries(decoder)?
        }
        Some(ArchiveFormat::SevenZ) => collect_sevenz_entries(archive_path)?,
        Some(ArchiveFormat::Rar) => collect_rar_entries(archive_path)?,
        _ => unreachable!("non-browsable formats are rejected above"),
    };

    let mut root = new_dir(0);
    insert_listed_entries(&mut root, entries);

    Ok((root, metadata))
}

fn find_dir<'a>(root: &'a TreeDir, segments: &[String]) -> Option<&'a TreeDir> {
    let mut current = root;
    for segment in segments {
        match current.children.get(segment) {
            Some(TreeNode::Dir(dir)) => current = dir,
            _ => return None,
        }
    }
    Some(current)
}

fn find_node<'a>(root: &'a TreeDir, segments: &[String]) -> Option<&'a TreeNode> {
    let Some((last, parents)) = segments.split_last() else {
        return None;
    };
    let parent = find_dir(root, parents)?;
    parent.children.get(last)
}

fn archive_entry_from_metadata(archive_path: &str, metadata: &fs::Metadata) -> DirEntry {
    let normalized_archive = normalize_path(archive_path);
    let name = Path::new(&normalized_archive)
        .file_name()
        .map(|value| value.to_string_lossy().to_string())
        .unwrap_or_else(|| normalized_archive.clone());
    let ext = path_extension_lowercase(Path::new(&normalized_archive));
    let (modified_time, accessed_time, created_time) = metadata_times_unix_ms(metadata);

    DirEntry {
        name,
        ext,
        path: build_archive_path(&normalized_archive, ""),
        size: metadata.len(),
        item_count: None,
        modified_time,
        accessed_time,
        created_time,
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
    }
}

fn node_to_entry(
    archive_path: &str,
    node_name: &str,
    inner_path: &str,
    node: &TreeNode,
    metadata: &fs::Metadata,
    include_item_counts: bool,
) -> DirEntry {
    let full_path = build_archive_path(archive_path, inner_path);
    match node {
        TreeNode::Dir(dir) => {
            let (modified_time, accessed_time, created_time) = metadata_times_unix_ms(metadata);
            DirEntry {
                name: node_name.to_string(),
                ext: None,
                path: full_path,
                size: 0,
                item_count: if include_item_counts {
                    Some(dir.children.len() as u32)
                } else {
                    None
                },
                modified_time: if dir.modified_ms > 0 {
                    dir.modified_ms
                } else {
                    modified_time
                },
                accessed_time,
                created_time,
                mime: None,
                is_file: false,
                is_dir: true,
                is_symlink: false,
                is_hidden: node_name.starts_with('.'),
                link_type: None,
                link_target: None,
                link_status: None,
                hard_link_count: None,
                entry_id: None,
                thumbnail_url: None,
            }
        }
        TreeNode::File { size, modified_ms } => {
            let ext = path_extension_lowercase(Path::new(node_name));
            let mime = get_mime_type(&ext);
            DirEntry {
                name: node_name.to_string(),
                ext,
                path: full_path,
                size: *size,
                item_count: None,
                modified_time: *modified_ms,
                accessed_time: 0,
                created_time: 0,
                mime,
                is_file: true,
                is_dir: false,
                is_symlink: false,
                is_hidden: node_name.starts_with('.'),
                link_type: None,
                link_target: None,
                link_status: None,
                hard_link_count: None,
                entry_id: None,
                thumbnail_url: None,
            }
        }
    }
}

/// 列归档内某目录（`path` 是归档协议路径）。
pub fn read_archive_dir(
    path: &str,
    include_hidden: bool,
    include_item_counts: bool,
) -> Result<DirContents, String> {
    let parsed = parse_archive_path(path)
        .ok_or_else(|| format!("Invalid archive path: {}", path))?;
    let archive_path = Path::new(&parsed.archive_path);
    let (root, metadata) = build_archive_tree(archive_path)?;

    let segments = split_inner_segments(&parsed.inner_path)
        .ok_or_else(|| format!("Invalid archive path: {}", path))?;
    let directory = find_dir(&root, &segments)
        .ok_or_else(|| format!("Path does not exist in archive: {}", path))?;

    let mut entries: Vec<DirEntry> = Vec::new();
    for (name, node) in &directory.children {
        if !include_hidden && name.starts_with('.') {
            continue;
        }
        let child_inner = if segments.is_empty() {
            name.clone()
        } else {
            format!("{}/{}", segments.join("/"), name)
        };
        entries.push(node_to_entry(
            &parsed.archive_path,
            name,
            &child_inner,
            node,
            &metadata,
            include_item_counts,
        ));
    }

    entries.sort_by_cached_key(|entry| (!entry.is_dir, entry.name.to_lowercase()));
    let dir_count = entries.iter().filter(|entry| entry.is_dir).count();
    let file_count = entries.iter().filter(|entry| entry.is_file).count();
    let (modified_time, accessed_time, created_time) = metadata_times_unix_ms(&metadata);

    Ok(DirContents {
        path: build_archive_path(&parsed.archive_path, &parsed.inner_path),
        entries,
        total_count: dir_count + file_count,
        dir_count,
        file_count,
        opened_directory_times: OpenedDirectoryTimes {
            modified_time,
            accessed_time,
            created_time,
        },
    })
}

/// 取归档路径对应条目的 `DirEntry`（根是归档文件本身的目录视图）。
pub fn stat_archive_entry(path: &str) -> Result<DirEntry, String> {
    let parsed = parse_archive_path(path)
        .ok_or_else(|| format!("Invalid archive path: {}", path))?;
    let archive_path = Path::new(&parsed.archive_path);
    let (root, metadata) = build_archive_tree(archive_path)?;

    if parsed.inner_path.is_empty() {
        return Ok(archive_entry_from_metadata(&parsed.archive_path, &metadata));
    }

    let segments = split_inner_segments(&parsed.inner_path)
        .ok_or_else(|| format!("Invalid archive path: {}", path))?;
    let Some((node_name, parent_segments)) = segments.split_last() else {
        return Ok(archive_entry_from_metadata(&parsed.archive_path, &metadata));
    };
    let Some(node) = find_node(&root, &segments) else {
        return Err(format!("Path does not exist in archive: {}", path));
    };

    Ok(node_to_entry(
        &parsed.archive_path,
        node_name,
        &parent_segments.join("/"),
        node,
        &metadata,
        true,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use zip::write::SimpleFileOptions;
    use zip::ZipWriter;

    fn build_zip(dir: &tempfile::TempDir, relative: &str) -> String {
        let zip_path = dir.path().join(relative);
        let mut writer = ZipWriter::new(fs::File::create(&zip_path).unwrap());
        let options = SimpleFileOptions::default();
        writer.add_directory("docs/", options).unwrap();
        writer.start_file("docs/readme.txt", options).unwrap();
        writer.write_all(b"hello world").unwrap();
        writer.start_file("nested/deep/data.json", options).unwrap();
        writer.write_all(b"{}").unwrap();
        writer.start_file("中文名.txt", options).unwrap();
        writer.write_all(b"cn").unwrap();
        writer.start_file("../evil.txt", options).unwrap();
        writer.write_all(b"evil").unwrap();
        writer.finish().unwrap();
        zip_path.to_string_lossy().replace('\\', "/")
    }

    #[test]
    fn build_and_parse_round_trip() {
        let built = build_archive_path("C:\\Users\\demo\\a.zip", "docs/readme");
        assert_eq!(built, "sfm://archive/C:/Users/demo/a.zip::docs/readme");
        let parsed = parse_archive_path(&built).unwrap();
        assert_eq!(parsed.archive_path, "C:/Users/demo/a.zip");
        assert_eq!(parsed.inner_path, "docs/readme");

        let root = build_archive_path("C:/Users/demo/a.zip", "");
        assert_eq!(root, "sfm://archive/C:/Users/demo/a.zip::");
        assert_eq!(parse_archive_path(&root).unwrap().inner_path, "");

        let unc = build_archive_path("//server/share/a.zip", "");
        assert_eq!(unc, "sfm://archive///server/share/a.zip::");
    }

    #[test]
    fn rejects_unsafe_inner_segments() {
        assert!(parse_archive_path("sfm://archive/C:/a.zip::../x").is_none());
        assert!(parse_archive_path("sfm://archive/C:/a.zip::docs/../../../x").is_none());
        assert!(parse_archive_path("sfm://archive/C:/a.zip::a:b").is_none());
        assert!(!is_archive_path("sfm://archivex/C:/a.zip::"));
    }

    #[test]
    fn reads_root_and_nested_dirs_with_item_counts() {
        let temp = tempfile::tempdir().unwrap();
        let zip_path = build_zip(&temp, "sample.zip");
        let root = build_archive_path(&zip_path, "");

        let contents = read_archive_dir(&root, true, true).unwrap();
        let names: Vec<&str> = contents.entries.iter().map(|entry| entry.name.as_str()).collect();
        assert!(names.contains(&"docs"));
        assert!(names.contains(&"nested"));
        assert!(names.contains(&"中文名.txt"));
        assert!(!names.iter().any(|name| name.contains("evil")));

        let docs = contents.entries.iter().find(|entry| entry.name == "docs").unwrap();
        assert!(docs.is_dir);
        assert_eq!(docs.item_count, Some(1));

        let nested = contents.entries.iter().find(|entry| entry.name == "nested").unwrap();
        assert_eq!(nested.item_count, Some(1));

        let docs_contents = read_archive_dir(&docs.path, true, false).unwrap();
        assert_eq!(docs_contents.entries.len(), 1);
        assert_eq!(docs_contents.entries[0].name, "readme.txt");
        assert_eq!(docs_contents.entries[0].size, 11);
        assert!(docs_contents.entries[0].item_count.is_none());
        assert_eq!(
            docs_contents.entries[0].mime.as_deref(),
            Some("text/plain")
        );
    }

    #[test]
    fn stat_root_and_child_and_missing() {
        let temp = tempfile::tempdir().unwrap();
        let zip_path = build_zip(&temp, "sample.zip");
        let root = build_archive_path(&zip_path, "");

        let root_entry = stat_archive_entry(&root).unwrap();
        assert!(root_entry.is_dir);
        assert_eq!(root_entry.ext.as_deref(), Some("zip"));
        assert_eq!(root_entry.path, root);

        let child = build_archive_path(&zip_path, "docs/readme.txt");
        let child_entry = stat_archive_entry(&child).unwrap();
        assert!(child_entry.is_file);
        assert_eq!(child_entry.size, 11);
        assert_eq!(child_entry.ext.as_deref(), Some("txt"));

        assert!(stat_archive_entry(&build_archive_path(&zip_path, "missing.txt")).is_err());
        assert!(read_archive_dir(&child, true, true).is_err());
    }

    fn build_tar_bytes() -> Vec<u8> {
        let mut builder = tar::Builder::new(Vec::new());
        for (path, data) in [
            ("docs/readme.txt", &b"hello world"[..]),
            ("nested/deep/data.json", &b"{}"[..]),
            ("中文名.txt", &b"cn"[..]),
        ] {
            let mut header = tar::Header::new_gnu();
            header.set_size(data.len() as u64);
            header.set_mode(0o644);
            header.set_mtime(1_700_000_000);
            header.set_cksum();
            builder.append_data(&mut header, path, data).unwrap();
        }
        builder.into_inner().unwrap()
    }

    fn compress_gz(bytes: &[u8]) -> Vec<u8> {
        let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        encoder.write_all(bytes).unwrap();
        encoder.finish().unwrap()
    }

    fn compress_bz2(bytes: &[u8]) -> Vec<u8> {
        let mut encoder = bzip2::write::BzEncoder::new(Vec::new(), bzip2::Compression::default());
        encoder.write_all(bytes).unwrap();
        encoder.finish().unwrap()
    }

    fn compress_xz(bytes: &[u8]) -> Vec<u8> {
        let mut encoder = xz2::write::XzEncoder::new(Vec::new(), 6);
        encoder.write_all(bytes).unwrap();
        encoder.finish().unwrap()
    }

    #[test]
    fn browses_tar_and_compressed_tar_variants() {
        let temp = tempfile::tempdir().unwrap();
        let tar_bytes = build_tar_bytes();
        let cases: Vec<(&str, Vec<u8>)> = vec![
            ("sample.tar", tar_bytes.clone()),
            ("sample.tar.gz", compress_gz(&tar_bytes)),
            ("sample.tar.bz2", compress_bz2(&tar_bytes)),
            ("sample.tar.xz", compress_xz(&tar_bytes)),
        ];

        for (file_name, bytes) in cases {
            let archive_path = temp.path().join(file_name);
            fs::write(&archive_path, &bytes).unwrap();
            let normalized = archive_path.to_string_lossy().replace('\\', "/");
            let root = build_archive_path(&normalized, "");

            let contents = read_archive_dir(&root, true, true).unwrap();
            let names: Vec<&str> = contents.entries.iter().map(|entry| entry.name.as_str()).collect();
            assert!(names.contains(&"docs"), "{} missing docs", file_name);
            assert!(names.contains(&"nested"), "{} missing nested", file_name);
            assert!(names.contains(&"中文名.txt"), "{} missing 中文名.txt", file_name);

            let docs_contents = read_archive_dir(
                &build_archive_path(&normalized, "docs"),
                true,
                false,
            )
            .unwrap();
            assert_eq!(docs_contents.entries.len(), 1, "{} docs count", file_name);
            assert_eq!(docs_contents.entries[0].name, "readme.txt");
            assert_eq!(docs_contents.entries[0].size, 11);

            let root_entry = stat_archive_entry(&root).unwrap();
            assert!(root_entry.is_dir);
        }
    }

    #[test]
    fn browses_7z_archive_metadata() {
        let temp = tempfile::tempdir().unwrap();
        let archive_path = temp.path().join("bundle.7z");
        crate::archive::formats::tests::build_7z_fixture(
            &archive_path,
            &[
                ("hello.txt", &b"sevenz payload"[..]),
                ("nested/deep.txt", &b"deep payload"[..]),
            ],
        );
        let normalized = archive_path.to_string_lossy().replace('\\', "/");
        let contents = read_archive_dir(&build_archive_path(&normalized, ""), true, true).unwrap();

        let hello = contents.entries.iter().find(|entry| entry.name == "hello.txt").unwrap();
        assert!(hello.is_file);
        assert_eq!(hello.size, 14);

        let nested = contents.entries.iter().find(|entry| entry.name == "nested").unwrap();
        assert!(nested.is_dir);
        assert_eq!(nested.item_count, Some(1));

        let deep = stat_archive_entry(&build_archive_path(&normalized, "nested/deep.txt")).unwrap();
        assert!(deep.is_file);
        assert_eq!(deep.size, 12);
    }

    #[test]
    fn browses_rar_archive_metadata() {
        let temp = tempfile::tempdir().unwrap();
        let archive_path = temp.path().join("bundle.rar");
        let bytes = crate::archive::formats::tests::build_rar5_fixture(&[
            ("docs/readme.txt", &b"hello world"[..]),
            ("root.txt", &b"root"[..]),
        ]);
        fs::write(&archive_path, bytes).unwrap();
        let normalized = archive_path.to_string_lossy().replace('\\', "/");
        let root = build_archive_path(&normalized, "");
        let contents = read_archive_dir(&root, true, true).unwrap();

        let names: Vec<&str> = contents.entries.iter().map(|entry| entry.name.as_str()).collect();
        assert!(names.contains(&"docs"));
        assert!(names.contains(&"root.txt"));

        let docs = read_archive_dir(&build_archive_path(&normalized, "docs"), true, false).unwrap();
        assert_eq!(docs.entries.len(), 1);
        assert_eq!(docs.entries[0].name, "readme.txt");
        assert_eq!(docs.entries[0].size, 11);
    }

    #[test]
    fn single_file_compressed_archive_returns_unsupported_error() {
        let temp = tempfile::tempdir().unwrap();
        let gz_path = temp.path().join("sample.txt.gz");
        fs::write(&gz_path, b"not a real archive").unwrap();
        let root = build_archive_path(&gz_path.to_string_lossy().replace('\\', "/"), "");
        let error = read_archive_dir(&root, true, true).unwrap_err();
        assert!(error.contains(ARCHIVE_ERROR_BROWSE_UNSUPPORTED));
    }
}
