// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! FORK-MODIFICATION 2026-12-19（批次 90）：「归档作为可浏览文件夹」后端实现。
//!
//! FORK-MODIFICATION 2026-12-22（批次 110）：路径协议从自定义地址名
//! `<archive-local-path>/<inner-path>` 换成**与 Windows 一致的普通路径**：
//!
//! ```text
//! <归档包本机路径>/<包内路径>
//! ```
//!
//! 例：`C:/Users/demo/a.zip/docs/readme`；归档根是 `C:/Users/demo/a.zip/`
//! （**保留尾斜杠**）。UNC 同样成立：`//server/share/a.zip/docs/readme`。
//!
//! 为什么要换：`sfm:` 是应用私有的地址名，Windows 与外部工具都不认识；
//! 归档路径本来就是一个真实存在的本机文件加一段包内相对路径，
//! 用普通路径写法反而更贴近用户看到的东西。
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
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use zip::ZipArchive;

use super::encoding::{decode_zip_entry_path_str, detect_zip_entry_encoding};
use super::formats::ArchiveFormat;
use crate::dir_reader::read::get_mime_type;
use crate::dir_reader::types::{DirContents, DirEntry, OpenedDirectoryTimes};
use crate::utils::{metadata_times_unix_ms, normalize_path, path_extension_lowercase};

/// 可作为「文件夹浏览」的归档后缀。
///
/// 单一来源在 `archive::formats`（与前端 `BROWSABLE_ARCHIVE_SUFFIXES` 对齐），
/// 这里再导出一次，方便调用方只 import 归档浏览层。
pub use super::formats::BROWSABLE_ARCHIVE_SUFFIXES;

const ARCHIVE_ERROR_BROWSE_UNSUPPORTED: &str =
    "__ARCHIVE_BROWSE_UNSUPPORTED__";

/// Batch 201: marker the shell matches to know that the archive needs a
/// password (the encrypted header of 7z / rar, or an encrypted entry of a
/// zip). The English backend wording never reaches the screen.
pub const ARCHIVE_ERROR_PASSWORD_REQUIRED: &str = "__ARCHIVE_PASSWORD_REQUIRED__";

use super::jobs::ARCHIVE_ERROR_WRONG_PASSWORD;

/// 解析后的归档路径。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchivePath {
    /// 归档文件的本机绝对路径（正斜杠、无尾斜杠）。
    pub archive_path: String,
    /// 归档内相对路径（正斜杠、无首尾斜杠；根为空串）。
    pub inner_path: String,
}

/// 归档本机路径归一：trim、反斜杠转正斜杠、去掉尾斜杠。
fn normalize_archive_file_path(path: &str) -> String {
    normalize_path(path.trim()).trim_end_matches('/').to_string()
}

/// 把一条路径**猜**成「归档路径」。
///
/// 规则：按 `/` 切段，从前往后找**第一个**「段名长度大于后缀长度、且小写后以某个
/// 可浏览后缀结尾」的段；命中段之前（含该段）拼成归档本机路径，其后各段拼成
/// 包内路径（没有则空串）。
///
/// 例：
/// - `C:/Users/demo/a.zip/docs/readme` → 归档 `C:/Users/demo/a.zip`、包内 `docs/readme`
/// - `//server/share/a.zip/docs` → 归档 `//server/share/a.zip`、包内 `docs`
/// - `C:/Users/demo/a.zip` → 归档 `C:/Users/demo/a.zip`、包内 ``
///
/// 明确排除：空串、带 `://` 的（远程 URL）、`shell:` / `::{` 开头的（shell 命名空间）。
pub fn split_archive_candidate(path: &str) -> Option<(String, String)> {
    let trimmed = path.trim();

    if trimmed.is_empty() {
        return None;
    }

    let normalized = normalize_path(trimmed);

    if normalized.contains("://") {
        return None;
    }

    let lower = normalized.to_ascii_lowercase();

    if lower.starts_with("shell:") || lower.starts_with("::{") {
        return None;
    }

    let segments: Vec<&str> = normalized.split('/').collect();
    let mut archive_segment_index = None;

    for (index, segment) in segments.iter().enumerate() {
        let lower_segment = segment.to_ascii_lowercase();
        let matched = BROWSABLE_ARCHIVE_SUFFIXES
            .iter()
            .any(|suffix| lower_segment.len() > suffix.len() && lower_segment.ends_with(suffix));

        if matched {
            archive_segment_index = Some(index);
            break;
        }
    }

    let archive_segment_index = archive_segment_index?;

    let archive_path = segments[..=archive_segment_index].join("/");
    let inner_path = segments[archive_segment_index + 1..]
        .iter()
        .filter(|segment| !segment.is_empty())
        .cloned()
        .collect::<Vec<_>>()
        .join("/");

    Some((archive_path, inner_path))
}

/// 这条路径是不是归档协议路径（宽松判据：能不能拆出一个归档候选）。
///
/// 判据与前端 `isArchivePath` 一致。
pub fn is_archive_path(path: &str) -> bool {
    split_archive_candidate(path).is_some()
}

/// 这条路径是不是**已经位于归档内部**（严格判据）。
///
/// 与 [`is_archive_path`] 的区别：`C:/Data/a.zip` 这条**本机文件**路径同样能拆出候选，
/// 但它不是「归档内部的位置」—— 归档内部的根一定带尾斜杠（`C:/Data/a.zip/`），
/// 包内路径一定有非空 `inner_path`。
///
/// 这个区分是必须的：把本机的 `.zip` 文件误判成「已经在归档里」，
/// 会让双击压缩包退化成「用默认程序打开」，也会让右键菜单误禁改名 / 删除。
///
/// 与前端 `isArchiveLocationPath` 逐字对齐。
pub fn is_archive_location_path(path: &str) -> bool {
    let trimmed = path.trim();

    if trimmed.is_empty() {
        return false;
    }

    let Some((_archive_path, inner_path)) = split_archive_candidate(trimmed) else {
        return false;
    };

    if !inner_path.is_empty() {
        return true;
    }

    normalize_path(trimmed).ends_with('/')
}

/// 把内部路径归一并切成安全段；遇到 `.` / `..` / 非法段返回 `None`。
/// Batch 204: 归档写操作（`archive::write`）复用同一套段规则。
pub(crate) fn split_inner_segments(inner_path: &str) -> Option<Vec<String>> {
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
///
/// 包内路径为空时产出**归档根**（保留尾斜杠）：`C:/Users/demo/a.zip/`。
pub fn build_archive_path(archive_path: &str, inner_path: &str) -> String {
    let archive = normalize_archive_file_path(archive_path);
    let inner = split_inner_segments(inner_path)
        .map(|segments| segments.join("/"))
        .unwrap_or_default();

    if inner.is_empty() {
        return format!("{archive}/");
    }

    format!("{archive}/{inner}")
}

/// 解析归档协议路径；不是归档路径或格式非法时返回 `None`。
/// 解析「读归档」入口用的目标；词法拆不出候选时，**尾斜杠形态**视为归档根。
///
/// 归档文件本身可能没有可浏览后缀（`renamed.bin` 实际是 zip），后端靠
/// magic bytes 识别格式 —— 这时不能靠后缀猜「归档文件在哪一段」。
/// 尾斜杠正是前端 `buildArchivePath(archive, '')` 产出的归档根形态，
/// 所以在这个入口可以安全地把它当成归档根。
///
/// 注意：这层兜底**只加在读取入口**，不污染 `parse_archive_path` /
/// `is_archive_path` / `is_archive_location_path` —— 站点判定仍走严格词法判据，
/// 否则普通目录（`C:/Users/demo/`）会被误判成「已经在归档里」。
fn parse_archive_read_target(path: &str) -> Option<ArchivePath> {
    if let Some(parsed) = parse_archive_path(path) {
        return Some(parsed);
    }

    let normalized = path.trim().replace('\\', "/");
    if !normalized.ends_with('/') {
        return None;
    }

    let archive_path = normalized.trim_end_matches('/');
    if archive_path.is_empty() {
        return None;
    }

    Some(ArchivePath {
        archive_path: archive_path.to_string(),
        inner_path: String::new(),
    })
}

pub fn parse_archive_path(path: &str) -> Option<ArchivePath> {
    let (archive_raw, inner_raw) = split_archive_candidate(path)?;

    let archive_path = normalize_archive_file_path(&archive_raw);
    if archive_path.is_empty() {
        return None;
    }

    let segments = split_inner_segments(&inner_raw)?;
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

/// Batch 204: 归档写操作（`archive::write`）复用同一套文件名解码。
pub(crate) fn decode_entry_name(raw: &[u8], detected_encoding: Option<&str>) -> Option<String> {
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
        // Batch 201: the listing reads only the metadata of the central
        // directory. `by_index` refuses an encrypted entry with
        // PASSWORD_REQUIRED, while the names of a zip are never encrypted,
        // so `by_index_raw` keeps an AES zip browsable without a password.
        let entry = match archive.by_index_raw(index) {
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

/// Batch 201: 把 7z 的密码相关错误变成可识别的标记（其余原样返回）。
fn sevenz_password_marker(
    error: &sevenz_rust2::Error,
    has_password: bool,
) -> Option<&'static str> {
    use sevenz_rust2::Error;
    match error {
        Error::PasswordRequired => Some(ARCHIVE_ERROR_PASSWORD_REQUIRED),
        Error::MaybeBadPassword(_) => Some(ARCHIVE_ERROR_WRONG_PASSWORD),
        other => {
            let text = other.to_string().to_ascii_lowercase();
            if text.contains("password") {
                if has_password {
                    Some(ARCHIVE_ERROR_WRONG_PASSWORD)
                } else {
                    Some(ARCHIVE_ERROR_PASSWORD_REQUIRED)
                }
            } else if has_password
                && (text.contains("failed to skip 7z entry")
                    || text.contains("failed to read archive entry"))
            {
                // Batch 202: a 7z archive whose header is plaintext and whose
                // data is encrypted only checks the password while the entry
                // stream is decoded. A wrong key turns the compressed bytes
                // into garbage and the decoder fails with an IO error instead
                // of MaybeBadPassword, so the caller sees it as a wrong key.
                Some(ARCHIVE_ERROR_WRONG_PASSWORD)
            } else {
                None
            }
        }
    }
}

/// Batch 201: 把 rar 的密码相关错误变成可识别的标记。
fn rar_password_marker(error: &unrar_rs::RarError, has_password: bool) -> Option<&'static str> {
    use unrar_rs::RarError;
    match error {
        RarError::InvalidPassword | RarError::WrongPassword { .. } => {
            Some(ARCHIVE_ERROR_WRONG_PASSWORD)
        }
        RarError::EncryptedArchive | RarError::EncryptedMember { .. } => {
            if has_password {
                Some(ARCHIVE_ERROR_WRONG_PASSWORD)
            } else {
                Some(ARCHIVE_ERROR_PASSWORD_REQUIRED)
            }
        }
        _ => None,
    }
}

/// Batch 201: 把 zip 的密码相关错误变成可识别的标记。
fn zip_password_marker(error: &zip::result::ZipError) -> Option<&'static str> {
    use zip::result::ZipError;
    match error {
        ZipError::UnsupportedArchive(message) if message.contains("Password required") => {
            Some(ARCHIVE_ERROR_PASSWORD_REQUIRED)
        }
        ZipError::InvalidPassword => Some(ARCHIVE_ERROR_WRONG_PASSWORD),
        _ => None,
    }
}

/// 7z 只读元数据：`ArchiveReader::open` 解析头信息，`archive().files` 直接给出条目表，
/// 不解压数据流。加密头（无密码无法读取文件表）会在这里报错。
fn collect_sevenz_entries(
    archive_path: &Path,
    password: Option<&str>,
) -> Result<Vec<ListedEntry>, String> {
    use sevenz_rust2::{ArchiveReader, Password};

    let reader_password = match password {
        Some(text) => Password::from(text),
        None => Password::empty(),
    };
    let reader = ArchiveReader::open(archive_path, reader_password).map_err(|error| {
        if let Some(marker) = sevenz_password_marker(&error, password.is_some()) {
            marker.to_string()
        } else {
            format!("Failed to open 7z archive: {}", error)
        }
    })?;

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
fn collect_rar_entries(
    archive_path: &Path,
    password: Option<&str>,
) -> Result<Vec<ListedEntry>, String> {
    use unrar_rs::RarArchive;

    let file = open_archive_file(archive_path)?;
    let archive = match password {
        Some(text) => RarArchive::open_with_password(file, text),
        None => RarArchive::open(file),
    }
    .map_err(|error| {
        if let Some(marker) = rar_password_marker(&error, password.is_some()) {
            marker.to_string()
        } else {
            format!("Failed to open rar archive: {}", error)
        }
    })?;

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

fn is_browsable_format(format: Option<&ArchiveFormat>) -> bool {
    format.is_some_and(|format| format.is_browsable())
}

fn archive_browse_unsupported_error(archive_path: &Path) -> String {
    format!(
        "{}Only zip, tar, 7z and rar archives can be browsed as folders: {}",
        ARCHIVE_ERROR_BROWSE_UNSUPPORTED,
        archive_path.display()
    )
}

fn build_archive_tree(
    archive_path: &Path,
    password: Option<&str>,
) -> Result<(TreeDir, fs::Metadata), String> {
    let format = ArchiveFormat::detect_from_path(archive_path);
    if !is_browsable_format(format.as_ref()) {
        return Err(archive_browse_unsupported_error(archive_path));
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
        Some(ArchiveFormat::SevenZ) => collect_sevenz_entries(archive_path, password)?,
        Some(ArchiveFormat::Rar) => collect_rar_entries(archive_path, password)?,
        _ => unreachable!("non-browsable formats are rejected above"),
    };

    let mut root = new_dir(0);
    insert_listed_entries(&mut root, entries);

    Ok((root, metadata))
}

/// 单个归档条目的内容读取结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchiveEntryBytes {
    pub bytes: Vec<u8>,
    pub truncated: bool,
}

/// 条目名归一后是否等于目标内部路径（与建树时同一套段规则）。
fn matches_inner_path(name: &str, inner_path: &str) -> bool {
    match split_inner_segments(name) {
        Some(segments) => segments.join("/") == inner_path,
        None => false,
    }
}

/// 从已定位条目的 `Read` 流里读内容；`max_bytes = Some(n)` 时最多读 n 字节，
/// 并探测是否还有剩余数据（`truncated`）。语义对齐 `read_text_preview`：
/// `n == 0` 时返回空字节且 `truncated = false`。
fn read_limited_bytes<R: Read + ?Sized>(
    reader: &mut R,
    max_bytes: Option<usize>,
) -> Result<ArchiveEntryBytes, String> {
    let mut bytes = Vec::new();
    match max_bytes {
        Some(0) => Ok(ArchiveEntryBytes {
            bytes,
            truncated: false,
        }),
        Some(limit) => {
            let mut chunk = [0u8; 16 * 1024];
            while bytes.len() < limit {
                let want = (limit - bytes.len()).min(chunk.len());
                let read_amount = reader
                    .read(&mut chunk[..want])
                    .map_err(|error| format!("Failed to read archive entry: {}", error))?;
                if read_amount == 0 {
                    return Ok(ArchiveEntryBytes {
                        bytes,
                        truncated: false,
                    });
                }
                bytes.extend_from_slice(&chunk[..read_amount]);
            }
            let mut probe = [0u8; 1];
            let extra = reader
                .read(&mut probe)
                .map_err(|error| format!("Failed to read archive entry: {}", error))?;
            Ok(ArchiveEntryBytes {
                bytes,
                truncated: extra > 0,
            })
        }
        None => {
            reader
                .read_to_end(&mut bytes)
                .map_err(|error| format!("Failed to read archive entry: {}", error))?;
            Ok(ArchiveEntryBytes {
                bytes,
                truncated: false,
            })
        }
    }
}

fn read_zip_entry(
    archive_path: &Path,
    inner_path: &str,
    max_bytes: Option<usize>,
    password: Option<&str>,
) -> Result<ArchiveEntryBytes, String> {
    let file = fs::File::open(archive_path)
        .map_err(|error| format!("Failed to open archive: {}", error))?;
    let mut archive =
        ZipArchive::new(file).map_err(|error| format!("Failed to read archive: {}", error))?;

    let mut raw_entries: Vec<(usize, Vec<u8>, bool)> = Vec::with_capacity(archive.len());
    let mut non_utf8_samples: Vec<Vec<u8>> = Vec::new();

    for index in 0..archive.len() {
        // Batch 201: the entry table needs only the central directory
        // metadata; `by_index` would refuse an encrypted entry before the
        // password is known.
        let entry = archive
            .by_index_raw(index)
            .map_err(|error| format!("Failed to read entry: {}", error))?;
        let raw_name = entry.name_raw().to_vec();
        if std::str::from_utf8(&raw_name).is_err() {
            non_utf8_samples.push(raw_name.clone());
        }
        raw_entries.push((index, raw_name, entry.is_dir()));
    }

    let detected_encoding = if non_utf8_samples.is_empty() {
        None
    } else {
        detect_zip_entry_encoding(&non_utf8_samples)
    };

    let mut target_index = None;
    for (index, raw_name, is_dir) in raw_entries {
        if is_dir {
            continue;
        }
        let Some(decoded) = decode_entry_name(&raw_name, detected_encoding.as_deref()) else {
            continue;
        };
        if matches_inner_path(&decoded, inner_path) {
            target_index = Some(index);
            break;
        }
    }

    let Some(index) = target_index else {
        return Err(format!(
            "Path does not exist in archive: {}",
            build_archive_path(&archive_path.to_string_lossy(), inner_path)
        ));
    };

    // Batch 201: an encrypted entry is opened with the password the shell
    // collected; without one the zip layer reports PASSWORD_REQUIRED.
    let mut entry = match password {
        Some(password) => archive.by_index_decrypt(index, password.as_bytes()),
        None => archive.by_index(index),
    }
    .map_err(|error| {
        if let Some(marker) = zip_password_marker(&error) {
            marker.to_string()
        } else {
            format!("Failed to read entry: {}", error)
        }
    })?;
    read_limited_bytes(&mut entry, max_bytes).map_err(|message| {
        // The AES password check happens when the reader is built; the
        // ZipCrypto check can surface later as a read failure.
        let lower = message.to_ascii_lowercase();
        if lower.contains("password is incorrect") || lower.contains("invalid checksum") {
            ARCHIVE_ERROR_WRONG_PASSWORD.to_string()
        } else {
            message
        }
    })
}

fn read_tar_entry<R: Read>(
    reader: R,
    archive_display_path: &str,
    inner_path: &str,
    max_bytes: Option<usize>,
) -> Result<ArchiveEntryBytes, String> {
    let mut archive = tar::Archive::new(reader);
    let entries = archive
        .entries()
        .map_err(|error| format!("Failed to read tar archive: {}", error))?;

    for entry in entries {
        let mut entry = entry.map_err(|error| format!("Failed to read tar entry: {}", error))?;
        let name = String::from_utf8_lossy(&entry.path_bytes()).to_string();
        let is_dir = entry.header().entry_type().is_dir() || name.ends_with('/');
        if is_dir {
            continue;
        }
        if matches_inner_path(&name, inner_path) {
            return read_limited_bytes(&mut entry, max_bytes);
        }
    }

    Err(format!("Path does not exist in archive: {}", archive_display_path))
}

fn read_sevenz_entry(
    archive_path: &Path,
    inner_path: &str,
    max_bytes: Option<usize>,
    password: Option<&str>,
) -> Result<ArchiveEntryBytes, String> {
    use sevenz_rust2::{ArchiveReader, Password};

    let reader_password = match password {
        Some(text) => Password::from(text),
        None => Password::empty(),
    };
    let mut reader = ArchiveReader::open(archive_path, reader_password).map_err(|error| {
        if let Some(marker) = sevenz_password_marker(&error, password.is_some()) {
            marker.to_string()
        } else {
            format!("Failed to open 7z archive: {}", error)
        }
    })?;

    let mut found: Option<ArchiveEntryBytes> = None;

    reader
        .for_each_entries(|entry, entry_reader| {
            if entry.is_directory || !matches_inner_path(&entry.name, inner_path) {
                // FORK-MODIFICATION 2026-12-20（批次 98）：Solid 7z 中同块条目共享一条
                // 压缩流，跳过非目标条目时必须把它的有界读取器读到尾；直接返回会让下
                // 一个条目从错误偏移解码（读到上一个条目的字节，CRC 校验随之失败）。
                std::io::copy(entry_reader, &mut std::io::sink()).map_err(|error| {
                    sevenz_rust2::Error::Other(std::borrow::Cow::Owned(format!(
                        "Failed to skip 7z entry: {}",
                        error
                    )))
                })?;
                return Ok(true);
            }
            let bytes = read_limited_bytes(entry_reader, max_bytes).map_err(|message| {
                sevenz_rust2::Error::Other(std::borrow::Cow::Owned(message))
            })?;
            found = Some(bytes);
            Ok(false)
        })
        .map_err(|error| {
            if let Some(marker) = sevenz_password_marker(&error, password.is_some()) {
                marker.to_string()
            } else {
                format!("Failed to read 7z archive: {}", error)
            }
        })?;

    found.ok_or_else(|| {
        format!(
            "Path does not exist in archive: {}",
            build_archive_path(&archive_path.to_string_lossy(), inner_path)
        )
    })
}

fn read_rar_entry(
    archive_path: &Path,
    inner_path: &str,
    max_bytes: Option<usize>,
    password: Option<&str>,
) -> Result<ArchiveEntryBytes, String> {
    use unrar_rs::{ExtractOptions, RarArchive};

    let file = open_archive_file(archive_path)?;
    let mut archive = match password {
        Some(text) => RarArchive::open_with_password(file, text),
        None => RarArchive::open(file),
    }
    .map_err(|error| {
        if let Some(marker) = rar_password_marker(&error, password.is_some()) {
            marker.to_string()
        } else {
            format!("Failed to open rar archive: {}", error)
        }
    })?;

    let mut target_index = None;
    let member_count = archive.member_names().len();
    for index in 0..member_count {
        if let Some(info) = archive.member_info(index) {
            if info.is_directory {
                continue;
            }
            if matches_inner_path(&info.name, inner_path) {
                target_index = Some(index);
                break;
            }
        }
    }

    let Some(index) = target_index else {
        return Err(format!(
            "Path does not exist in archive: {}",
            build_archive_path(&archive_path.to_string_lossy(), inner_path)
        ));
    };

    let mut options = ExtractOptions::default();
    options.password = password.map(|text| text.to_string());
    let member = archive
        .extract_member(index, &options, None)
        .map_err(|error| {
            if let Some(marker) = rar_password_marker(&error, password.is_some()) {
                marker.to_string()
            } else {
                format!("Failed to read rar archive: {}", error)
            }
        })?;
    let mut bytes = member
        .into_bytes()
        .map_err(|error| format!("Failed to read rar entry: {}", error))?;

    let truncated = match max_bytes {
        Some(limit) => {
            if limit == 0 {
                bytes.clear();
                false
            } else if bytes.len() > limit {
                bytes.truncate(limit);
                true
            } else {
                false
            }
        }
        None => false,
    };

    Ok(ArchiveEntryBytes { bytes, truncated })
}

/// 读取归档内单个文件条目的内容（只读、不落盘、不做临时解压）。
///
/// - `path`：归档协议路径（`<archive-local-path>/<inner-path>`），必须指向文件条目。
/// - `max_bytes = Some(n)`：最多返回 n 字节，并报告是否截断；`None`：读完整内容。
pub fn read_archive_entry_bytes(
    path: &str,
    max_bytes: Option<usize>,
) -> Result<ArchiveEntryBytes, String> {
    read_archive_entry_bytes_with_password(path, max_bytes, None)
}

/// Batch 201: `read_archive_entry_bytes` with the password of an encrypted
/// zip / 7z / rar archive. `password = None` keeps the old behaviour.
pub fn read_archive_entry_bytes_with_password(
    path: &str,
    max_bytes: Option<usize>,
    password: Option<&str>,
) -> Result<ArchiveEntryBytes, String> {
    let parsed = parse_archive_read_target(path)
        .ok_or_else(|| format!("Invalid archive path: {}", path))?;

    let archive_path = Path::new(&parsed.archive_path);
    let format = ArchiveFormat::detect_from_path(archive_path);
    if !is_browsable_format(format.as_ref()) {
        return Err(archive_browse_unsupported_error(archive_path));
    }

    if parsed.inner_path.is_empty() {
        return Err(format!("Path is not a file in archive: {}", path));
    }

    let inner_path = parsed.inner_path.as_str();
    let not_found = || format!("Path does not exist in archive: {}", path);

    match format {
        Some(ArchiveFormat::Zip) => read_zip_entry(archive_path, inner_path, max_bytes, password),
        Some(ArchiveFormat::Tar) => {
            let file = open_archive_file(archive_path)?;
            read_tar_entry(file, path, inner_path, max_bytes)
        }
        Some(ArchiveFormat::TarGz) => {
            let decoder = flate2::read::GzDecoder::new(open_archive_file(archive_path)?);
            read_tar_entry(decoder, path, inner_path, max_bytes)
        }
        Some(ArchiveFormat::TarBz2) => {
            let decoder = bzip2::read::BzDecoder::new(open_archive_file(archive_path)?);
            read_tar_entry(decoder, path, inner_path, max_bytes)
        }
        Some(ArchiveFormat::TarXz) => {
            let decoder = xz2::read::XzDecoder::new(open_archive_file(archive_path)?);
            read_tar_entry(decoder, path, inner_path, max_bytes)
        }
        Some(ArchiveFormat::SevenZ) => {
            read_sevenz_entry(archive_path, inner_path, max_bytes, password)
        }
        Some(ArchiveFormat::Rar) => read_rar_entry(archive_path, inner_path, max_bytes, password),
        _ => Err(not_found()),
    }
}

/// FORK-MODIFICATION 2026-12-19（批次 93）：归档内条目用系统默认程序打开。
///
/// 系统默认程序只认本机文件，因此打开前把条目内容落到应用缓存目录：
/// `<cache_root>/<32 位十六进制 key>/<净化后的条目文件名>`。
/// key 由「归档路径 + 条目所在的最内层内部目录 + 归档大小 + 归档修改时间」派生，
/// 归档内容变化会换 key，旧目录由 `cleanup_archive_open_cache` 过期清理。
/// 只落单文件到缓存，不改归档、不写回源归档所在目录。

/// 单条条目可落盘打开的大小上限（512 MiB）。
pub const ARCHIVE_OPEN_MAX_ENTRY_BYTES: usize = 512 * 1024 * 1024;
/// 打开缓存条目的保留时长（7 天）。
const ARCHIVE_OPEN_CACHE_MAX_AGE_SECS: u64 = 7 * 24 * 60 * 60;
const ARCHIVE_OPEN_FILE_NAME_MAX_CHARS: usize = 120;

/// 归档路径 + 内部父目录 + 归档大小 / 修改时间 → 缓存目录名（取 sha256 前 16 字节）。
///
/// FORK-MODIFICATION 2026-12-20（批次 101）：key 只含条目所在的最内层目录
/// （`docs/readme.txt` 取 `docs`，归档根取空串），不再含完整内部路径。
/// 同一归档同一目录下的兄弟条目落到同一缓存目录、父目录相同，多选一起弹系统
/// 「属性」时「必须位于同一文件夹」的校验才能通过；跨内部目录仍各自隔离。
fn archive_open_cache_key(parsed: &ArchivePath, metadata: &fs::Metadata) -> String {
    let inner_parent = parsed
        .inner_path
        .rsplit_once('/')
        .map(|(parent, _)| parent)
        .unwrap_or("");
    let mut hasher = Sha256::new();
    hasher.update(parsed.archive_path.as_bytes());
    hasher.update(b"\0");
    hasher.update(inner_parent.as_bytes());
    hasher.update(b"\0");
    hasher.update(metadata.len().to_le_bytes());
    if let Ok(modified) = metadata.modified() {
        if let Ok(duration) = modified.duration_since(std::time::UNIX_EPOCH) {
            hasher.update(duration.as_millis().to_le_bytes());
        }
    }
    let digest = hasher.finalize();
    digest
        .iter()
        .take(16)
        .map(|byte| format!("{:02x}", byte))
        .collect()
}

fn is_windows_reserved_file_stem(stem: &str) -> bool {
    let upper = stem.to_ascii_uppercase();
    if matches!(upper.as_str(), "CON" | "PRN" | "AUX" | "NUL") {
        return true;
    }
    let bytes = upper.as_bytes();
    bytes.len() == 4
        && (upper.starts_with("COM") || upper.starts_with("LPT"))
        && bytes[3].is_ascii_digit()
}

/// 把归档内条目的末段名净化为 Windows / 各平台都可用的单段文件名，
/// 保留扩展名（系统默认程序按扩展名选择程序）。
fn sanitize_archive_open_file_name(inner_path: &str) -> String {
    let leaf = inner_path.rsplit('/').next().unwrap_or("").trim();
    let mut cleaned: String = leaf
        .chars()
        .map(|ch| match ch {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '_',
            ch if ch.is_control() => '_',
            other => other,
        })
        .collect();
    cleaned = cleaned
        .trim_end_matches(|ch| ch == ' ' || ch == '.')
        .to_string();
    if cleaned.is_empty() || cleaned == "." || cleaned == ".." {
        return "entry.bin".to_string();
    }

    let stem = cleaned.split('.').next().unwrap_or("");
    if is_windows_reserved_file_stem(stem) {
        cleaned = format!("_{}", cleaned);
    }

    if cleaned.chars().count() > ARCHIVE_OPEN_FILE_NAME_MAX_CHARS {
        let suffix_start = cleaned.rfind('.').map(|index| {
            cleaned[index..].chars().count()
        });
        let keep_extension = suffix_start.filter(|count| *count <= 16).unwrap_or(0);
        let keep_stem = ARCHIVE_OPEN_FILE_NAME_MAX_CHARS.saturating_sub(keep_extension);
        let stem_part: String = cleaned.chars().take(keep_stem).collect();
        cleaned = if keep_extension > 0 {
            let dot_index = cleaned.rfind('.').unwrap_or(cleaned.len());
            format!("{}{}", stem_part, &cleaned[dot_index..])
        } else {
            stem_part
        };
    }

    cleaned
}

/// 清理缓存根目录下超过保留期的条目目录；`keep_key` 对应的目录不删。
fn cleanup_archive_open_cache(
    cache_root: &Path,
    keep_key: Option<&str>,
    now: SystemTime,
    max_age: Duration,
) {
    let Ok(read_dir) = fs::read_dir(cache_root) else {
        return;
    };
    for entry in read_dir.flatten() {
        let name = entry.file_name();
        if keep_key.is_some_and(|key| name == key) {
            continue;
        }
        let Ok(metadata) = entry.metadata() else {
            continue;
        };
        if !metadata.is_dir() {
            continue;
        }
        let Ok(modified) = metadata.modified() else {
            continue;
        };
        let is_stale = now
            .duration_since(modified)
            .map(|age| age > max_age)
            .unwrap_or(false);
        if is_stale {
            let _ = fs::remove_dir_all(entry.path());
        }
    }
}

fn extract_archive_entry_for_open_with_limit(
    path: &str,
    cache_root: &Path,
    max_bytes: usize,
) -> Result<PathBuf, String> {
    let parsed = parse_archive_read_target(path)
        .ok_or_else(|| format!("Invalid archive path: {}", path))?;
    let archive_path = Path::new(&parsed.archive_path);
    let format = ArchiveFormat::detect_from_path(archive_path);
    if !is_browsable_format(format.as_ref()) {
        return Err(archive_browse_unsupported_error(archive_path));
    }
    if parsed.inner_path.is_empty() {
        return Err(format!("Path is not a file in archive: {}", path));
    }

    let metadata = fs::metadata(archive_path)
        .map_err(|error| format!("Failed to read archive metadata: {}", error))?;
    if !metadata.is_file() {
        return Err(format!("Archive is not a file: {}", path));
    }

    let cache_key = archive_open_cache_key(&parsed, &metadata);
    let entry_dir = cache_root.join(&cache_key);
    let file_name = sanitize_archive_open_file_name(&parsed.inner_path);
    let target = entry_dir.join(&file_name);

    let probe_limit = max_bytes.saturating_add(1);
    let entry = read_archive_entry_bytes(path, Some(probe_limit))?;
    if entry.truncated || entry.bytes.len() > max_bytes {
        return Err(format!(
            "Archive entry is too large to open (limit {} MB): {}",
            max_bytes / (1024 * 1024),
            path
        ));
    }

    let expected_len = entry.bytes.len() as u64;
    fs::create_dir_all(&entry_dir)
        .map_err(|error| format!("Failed to create archive open cache directory: {}", error))?;

    let already_current = fs::metadata(&target)
        .map(|existing| existing.is_file() && existing.len() == expected_len)
        .unwrap_or(false);
    if !already_current {
        let temp_path = entry_dir.join(format!(
            ".{}.{}.tmp",
            file_name,
            std::process::id()
        ));
        fs::write(&temp_path, &entry.bytes)
            .map_err(|error| format!("Failed to write archive entry to cache: {}", error))?;
        if let Err(error) = fs::rename(&temp_path, &target) {
            let _ = fs::remove_file(&temp_path);
            let target_matches = fs::metadata(&target)
                .map(|existing| existing.is_file() && existing.len() == expected_len)
                .unwrap_or(false);
            if !target_matches {
                return Err(format!(
                    "Failed to write archive entry to cache: {}",
                    error
                ));
            }
        }
    }

    cleanup_archive_open_cache(
        cache_root,
        Some(&cache_key),
        SystemTime::now(),
        Duration::from_secs(ARCHIVE_OPEN_CACHE_MAX_AGE_SECS),
    );

    Ok(target)
}

/// 把归档内单个文件条目落到 `cache_root` 下供系统默认程序打开，返回本机文件路径。
/// 大小超过 `ARCHIVE_OPEN_MAX_ENTRY_BYTES` 时报错，不落盘。
pub fn extract_archive_entry_for_open(path: &str, cache_root: &Path) -> Result<PathBuf, String> {
    extract_archive_entry_for_open_with_limit(path, cache_root, ARCHIVE_OPEN_MAX_ENTRY_BYTES)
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
    read_archive_dir_with_password(path, include_hidden, include_item_counts, None)
}

/// Batch 201: `read_archive_dir` with the password of an encrypted header
/// archive (7z / rar).
pub fn read_archive_dir_with_password(
    path: &str,
    include_hidden: bool,
    include_item_counts: bool,
    password: Option<&str>,
) -> Result<DirContents, String> {
    let parsed = parse_archive_read_target(path)
        .ok_or_else(|| format!("Invalid archive path: {}", path))?;
    let archive_path = Path::new(&parsed.archive_path);
    let (root, metadata) = build_archive_tree(archive_path, password)?;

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

/// 归档内递归检索 / 统计命中的条目（`path` 已是完整的归档协议路径）。
#[derive(Debug, Clone)]
pub struct ArchiveSearchHit {
    pub name: String,
    pub path: String,
    pub ext: Option<String>,
    pub size: u64,
    pub item_count: Option<u32>,
    pub modified_time: u64,
    pub is_file: bool,
    pub is_dir: bool,
    pub is_hidden: bool,
}

fn collect_archive_descendants_recursive(
    archive_path: &str,
    base_inner: &str,
    dir: &TreeDir,
    depth: usize,
    max_depth: usize,
    fallback_modified: u64,
    cap: usize,
    out: &mut Vec<ArchiveSearchHit>,
) {
    if depth > max_depth || out.len() >= cap {
        return;
    }

    for (name, node) in &dir.children {
        if out.len() >= cap {
            break;
        }

        let child_inner = if base_inner.is_empty() {
            name.clone()
        } else {
            format!("{}/{}", base_inner, name)
        };

        match node {
            TreeNode::Dir(child) => {
                let modified_time = if child.modified_ms > 0 {
                    child.modified_ms
                } else {
                    fallback_modified
                };
                out.push(ArchiveSearchHit {
                    name: name.clone(),
                    path: build_archive_path(archive_path, &child_inner),
                    ext: None,
                    size: 0,
                    item_count: Some(child.children.len() as u32),
                    modified_time,
                    is_file: false,
                    is_dir: true,
                    is_hidden: name.starts_with('.'),
                });
                collect_archive_descendants_recursive(
                    archive_path,
                    &child_inner,
                    child,
                    depth + 1,
                    max_depth,
                    fallback_modified,
                    cap,
                    out,
                );
            }
            TreeNode::File { size, modified_ms } => {
                out.push(ArchiveSearchHit {
                    name: name.clone(),
                    path: build_archive_path(archive_path, &child_inner),
                    ext: path_extension_lowercase(Path::new(name)),
                    size: *size,
                    item_count: None,
                    modified_time: *modified_ms,
                    is_file: true,
                    is_dir: false,
                    is_hidden: name.starts_with('.'),
                });
            }
        }
    }
}

/// 递归收集归档内某目录的后代条目（不含目录自身），最多 `max_depth` 层，最多 `cap` 条。
pub fn collect_archive_descendants(
    path: &str,
    max_depth: u32,
    cap: usize,
) -> Result<Vec<ArchiveSearchHit>, String> {
    collect_archive_descendants_with_password(path, max_depth, cap, None)
}

/// Batch 201: `collect_archive_descendants` with the password of an
/// encrypted header archive (7z / rar).
pub fn collect_archive_descendants_with_password(
    path: &str,
    max_depth: u32,
    cap: usize,
    password: Option<&str>,
) -> Result<Vec<ArchiveSearchHit>, String> {
    let parsed = parse_archive_read_target(path)
        .ok_or_else(|| format!("Invalid archive path: {}", path))?;
    let (root, metadata) = build_archive_tree(Path::new(&parsed.archive_path), password)?;
    let segments = split_inner_segments(&parsed.inner_path)
        .ok_or_else(|| format!("Invalid archive path: {}", path))?;
    let directory = find_dir(&root, &segments)
        .ok_or_else(|| format!("Path does not exist in archive: {}", path))?;

    let (fallback_modified, _, _) = metadata_times_unix_ms(&metadata);
    let base_inner = segments.join("/");
    let depth_limit = max_depth.max(1) as usize;
    let mut out = Vec::new();
    collect_archive_descendants_recursive(
        &parsed.archive_path,
        &base_inner,
        directory,
        1,
        depth_limit,
        fallback_modified,
        cap.max(1),
        &mut out,
    );
    Ok(out)
}

fn accumulate_archive_dir_size(dir: &TreeDir, size: &mut u64, file_count: &mut u64, dir_count: &mut u64) {
    for node in dir.children.values() {
        match node {
            TreeNode::Dir(child) => {
                *dir_count += 1;
                accumulate_archive_dir_size(child, size, file_count, dir_count);
            }
            TreeNode::File { size: file_size, .. } => {
                *size = size.saturating_add(*file_size);
                *file_count += 1;
            }
        }
    }
}

/// 计算归档内某目录的递归大小与条目数，返回 `(总字节数, 文件数, 子目录数)`。
pub fn calculate_archive_dir_size(path: &str) -> Result<(u64, u64, u64), String> {
    let parsed = parse_archive_read_target(path)
        .ok_or_else(|| format!("Invalid archive path: {}", path))?;
    let (root, _metadata) = build_archive_tree(Path::new(&parsed.archive_path), None)?;
    let segments = split_inner_segments(&parsed.inner_path)
        .ok_or_else(|| format!("Invalid archive path: {}", path))?;
    let directory = find_dir(&root, &segments)
        .ok_or_else(|| format!("Path does not exist in archive: {}", path))?;

    let mut size = 0u64;
    let mut file_count = 0u64;
    let mut dir_count = 0u64;
    accumulate_archive_dir_size(directory, &mut size, &mut file_count, &mut dir_count);
    Ok((size, file_count, dir_count))
}

/// 取归档路径对应条目的 `DirEntry`（根是归档文件本身的目录视图）。
pub fn stat_archive_entry(path: &str) -> Result<DirEntry, String> {
    stat_archive_entry_with_password(path, None)
}

/// Batch 201: `stat_archive_entry` with the password of an encrypted header
/// archive (7z / rar).
pub fn stat_archive_entry_with_password(
    path: &str,
    password: Option<&str>,
) -> Result<DirEntry, String> {
    let parsed = parse_archive_read_target(path)
        .ok_or_else(|| format!("Invalid archive path: {}", path))?;
    let archive_path = Path::new(&parsed.archive_path);
    let (root, metadata) = build_archive_tree(archive_path, password)?;

    if parsed.inner_path.is_empty() {
        return Ok(archive_entry_from_metadata(&parsed.archive_path, &metadata));
    }

    let segments = split_inner_segments(&parsed.inner_path)
        .ok_or_else(|| format!("Invalid archive path: {}", path))?;
    let Some((node_name, _)) = segments.split_last() else {
        return Ok(archive_entry_from_metadata(&parsed.archive_path, &metadata));
    };
    let Some(node) = find_node(&root, &segments) else {
        return Err(format!("Path does not exist in archive: {}", path));
    };

    Ok(node_to_entry(
        &parsed.archive_path,
        node_name,
        &segments.join("/"),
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
        assert_eq!(built, "C:/Users/demo/a.zip/docs/readme");
        let parsed = parse_archive_path(&built).unwrap();
        assert_eq!(parsed.archive_path, "C:/Users/demo/a.zip");
        assert_eq!(parsed.inner_path, "docs/readme");

        let root = build_archive_path("C:/Users/demo/a.zip", "");
        assert_eq!(root, "C:/Users/demo/a.zip/");
        assert_eq!(parse_archive_path(&root).unwrap().inner_path, "");

        let unc = build_archive_path("//server/share/a.zip", "");
        assert_eq!(unc, "//server/share/a.zip/");
    }

    #[test]
    fn rejects_unsafe_inner_segments() {
        assert!(parse_archive_path("C:/a.zip/../x").is_none());
        assert!(parse_archive_path("C:/a.zip/docs/../../../x").is_none());
        assert!(parse_archive_path("C:/a.zip/a:b").is_none());
        assert!(!is_archive_path("ftp://conn-a/pub"));
        assert!(!is_archive_path("C:/Users/demo/notes.txt"));
    }

    #[test]
    fn collects_descendants_with_depth_limit_and_full_archive_paths() {
        let temp = tempfile::tempdir().unwrap();
        let zip_path = build_zip(&temp, "sample.zip");
        let root = build_archive_path(&zip_path, "");

        let all = collect_archive_descendants(&root, 10, 1000).unwrap();
        let names: Vec<&str> = all.iter().map(|hit| hit.name.as_str()).collect();
        assert!(names.contains(&"docs"));
        assert!(names.contains(&"readme.txt"));
        assert!(names.contains(&"nested"));
        assert!(names.contains(&"deep"));
        assert!(names.contains(&"data.json"));
        assert!(names.contains(&"中文名.txt"));

        let readme = all.iter().find(|hit| hit.name == "readme.txt").unwrap();
        assert_eq!(readme.path, build_archive_path(&zip_path, "docs/readme.txt"));
        assert_eq!(readme.size, 11);
        assert_eq!(readme.ext.as_deref(), Some("txt"));
        assert!(readme.is_file && !readme.is_dir);

        let shallow = collect_archive_descendants(&root, 1, 1000).unwrap();
        let shallow_names: Vec<&str> = shallow.iter().map(|hit| hit.name.as_str()).collect();
        assert!(shallow_names.contains(&"docs"));
        assert!(shallow_names.contains(&"中文名.txt"));
        assert!(!shallow_names.contains(&"readme.txt"));
    }

    #[test]
    fn sums_nested_archive_directory_size() {
        let temp = tempfile::tempdir().unwrap();
        let zip_path = build_zip(&temp, "sample.zip");
        let root = build_archive_path(&zip_path, "");

        let (size, file_count, dir_count) = calculate_archive_dir_size(&root).unwrap();
        assert_eq!(size, 15);
        assert_eq!(file_count, 3);
        assert_eq!(dir_count, 3);

        let docs_path = build_archive_path(&zip_path, "docs");
        let (docs_size, docs_files, docs_dirs) = calculate_archive_dir_size(&docs_path).unwrap();
        assert_eq!(docs_size, 11);
        assert_eq!(docs_files, 1);
        assert_eq!(docs_dirs, 0);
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
        assert_eq!(child_entry.path, child);

        let docs = build_archive_path(&zip_path, "docs");
        let docs_entry = stat_archive_entry(&docs).unwrap();
        assert!(docs_entry.is_dir);
        assert_eq!(docs_entry.name, "docs");
        assert_eq!(docs_entry.path, docs);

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

    /// FORK-MODIFICATION 2026-12-20（批次 98）：7z CLI 默认生成的 solid 多条目归档，
    /// 同块条目共享一条压缩流。读取非首个条目（`root.txt` 在 `docs/readme.txt` 之后）
    /// 时 `for_each_entries` 必须把前一条目的读取器排空，否则解码偏移错位、CRC 失败。
    /// 夹具为 `C:\Users\Duanyi\b97-fixture\sample.7z`（273 B，sha256
    /// E39522BE8DBEE49723EABB99C003D57FE2E83D4030B8EA999F80D92712580419）的 base64。
    #[test]
    fn reads_non_first_entry_from_solid_sevenz_archive() {
        use base64::Engine;
        const SOLID_7Z_BASE64: &str = "N3q8ryccAAQDdkek0AAAAAAAAAAhAAAAAAAAAGUgVVjgAFwAV10AIxsKp7Y73W1Kuyq2JSN1ncWFl1cWIwAN/tbYnVPRoy0l0JXhshRLTZcI5GNE1HgTcT55mi40b8pk+dvQzdq2pVlVtua7Xcrgcz/7nOZW18t/sNB2NlXAAAAAgTMHrg/Tgvy9QMCQ0v99aU2I135pfR5pU+wCYs26pVDtpWrD3AXpDEh8Jov1wxycn2TPKcpXHBue4iZvMg5MwYa+aReaNymprIcNpBqa1uOyddoMTehaCtonWDH2QYSPKWcDjcYvpVTF2cqkuqzUFwZfAQlxAAcLAQABIwMBAQVdABAAAAyAmgoBR93ioQAA";
        let temp = tempfile::tempdir().unwrap();
        let archive_path = temp.path().join("sample.7z");
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(SOLID_7Z_BASE64)
            .unwrap();
        fs::write(&archive_path, bytes).unwrap();
        let normalized = archive_path.to_string_lossy().replace('\\', "/");

        let readme = build_archive_path(&normalized, "docs/readme.txt");
        let readme_bytes = read_archive_entry_bytes(&readme, None).unwrap();
        assert_eq!(
            readme_bytes.bytes,
            b"FluxFile B97 fixture readme.\nOpen-from-archive-entry acceptance fixture.\n"
        );
        assert!(!readme_bytes.truncated);

        let root = build_archive_path(&normalized, "root.txt");
        let root_bytes = read_archive_entry_bytes(&root, None).unwrap();
        assert_eq!(root_bytes.bytes, b"root marker for b97\n");
        assert!(!root_bytes.truncated);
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

        let error = read_archive_entry_bytes(&root, None).unwrap_err();
        assert!(error.contains(ARCHIVE_ERROR_BROWSE_UNSUPPORTED));
    }

    #[test]
    fn sniffs_archive_format_from_magic_bytes() {
        let temp = tempfile::tempdir().unwrap();
        let tar_bytes = build_tar_bytes();

        // zip 改成任意扩展名仍能按文件头识别并浏览。
        for file_name in ["renamed.bin", "misleading.rar", "noext"] {
            let zip_path = build_zip(&temp, file_name);
            let root = build_archive_path(&zip_path, "");
            let contents = read_archive_dir(&root, true, false).unwrap();
            let names: Vec<&str> = contents.entries.iter().map(|entry| entry.name.as_str()).collect();
            assert!(names.contains(&"docs"), "{file_name} should be browsed as zip");
        }

        // gzip 包裹的 tar 即使只以 .tar 命名，也能按内容识别为 tar.gz 并浏览。
        let disguised = temp.path().join("disguised.tar");
        fs::write(&disguised, compress_gz(&tar_bytes)).unwrap();
        let disguised_normalized = disguised.to_string_lossy().replace('\\', "/");
        let root = build_archive_path(&disguised_normalized, "");
        let entries = read_archive_dir(&root, true, true).unwrap();
        let names: Vec<&str> = entries.entries.iter().map(|entry| entry.name.as_str()).collect();
        assert!(names.contains(&"docs"), "gzip-wrapped tar named .tar should browse");
        let readme = read_archive_entry_bytes(
            &build_archive_path(&disguised_normalized, "docs/readme.txt"),
            None,
        )
        .unwrap();
        assert_eq!(readme.bytes, b"hello world");

        // bzip2 包裹的 tar 同样按内容识别（扩展名是 .bin）。
        let disguised_bz2 = temp.path().join("disguised.bin");
        fs::write(&disguised_bz2, compress_bz2(&tar_bytes)).unwrap();
        let disguised_bz2_normalized = disguised_bz2.to_string_lossy().replace('\\', "/");
        let entries =
            read_archive_dir(&build_archive_path(&disguised_bz2_normalized, ""), true, false)
                .unwrap();
        let names: Vec<&str> = entries.entries.iter().map(|entry| entry.name.as_str()).collect();
        assert!(names.contains(&"docs"), "bzip2-wrapped tar named .bin should browse");

        // 7z 改名为 .dat 仍可浏览。
        let seven_path = temp.path().join("bundle.dat");
        crate::archive::formats::tests::build_7z_fixture(
            &seven_path,
            &[("hello.txt", &b"sevenz payload"[..])],
        );
        let seven_normalized = seven_path.to_string_lossy().replace('\\', "/");
        let entries =
            read_archive_dir(&build_archive_path(&seven_normalized, ""), true, false).unwrap();
        let names: Vec<&str> = entries.entries.iter().map(|entry| entry.name.as_str()).collect();
        assert!(names.contains(&"hello.txt"), "7z named .dat should browse");

        // 真正的单文件 gzip 不能被误判成 tar.gz。
        let gz_path = temp.path().join("plain.txt.gz");
        let mut encoder =
            flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        encoder
            .write_all(b"just a single compressed file, not a tar archive")
            .unwrap();
        fs::write(&gz_path, encoder.finish().unwrap()).unwrap();
        let gz_root = build_archive_path(&gz_path.to_string_lossy().replace('\\', "/"), "");
        let error = read_archive_dir(&gz_root, true, true).unwrap_err();
        assert!(error.contains(ARCHIVE_ERROR_BROWSE_UNSUPPORTED));

        // 普通文本回退扩展名判定，仍是不支持。
        let txt_path = temp.path().join("notes.txt");
        fs::write(&txt_path, b"plain text").unwrap();
        let txt_root = build_archive_path(&txt_path.to_string_lossy().replace('\\', "/"), "");
        let error = read_archive_dir(&txt_root, true, true).unwrap_err();
        assert!(error.contains(ARCHIVE_ERROR_BROWSE_UNSUPPORTED));
    }

    #[test]
    fn reads_zip_entry_bytes_with_limit() {
        let temp = tempfile::tempdir().unwrap();
        let zip_path = build_zip(&temp, "sample.zip");
        let readme = build_archive_path(&zip_path, "docs/readme.txt");

        let full = read_archive_entry_bytes(&readme, None).unwrap();
        assert_eq!(full.bytes, b"hello world");
        assert!(!full.truncated);

        let exact = read_archive_entry_bytes(&readme, Some(11)).unwrap();
        assert_eq!(exact.bytes, b"hello world");
        assert!(!exact.truncated);

        let limited = read_archive_entry_bytes(&readme, Some(5)).unwrap();
        assert_eq!(limited.bytes, b"hello");
        assert!(limited.truncated);

        let zero = read_archive_entry_bytes(&readme, Some(0)).unwrap();
        assert!(zero.bytes.is_empty());
        assert!(!zero.truncated);

        let cn = build_archive_path(&zip_path, "中文名.txt");
        assert_eq!(read_archive_entry_bytes(&cn, None).unwrap().bytes, b"cn");

        let dir = build_archive_path(&zip_path, "docs");
        assert!(read_archive_entry_bytes(&dir, None).is_err());
        let root = build_archive_path(&zip_path, "");
        assert!(read_archive_entry_bytes(&root, None).is_err());
        let missing = build_archive_path(&zip_path, "docs/missing.txt");
        assert!(read_archive_entry_bytes(&missing, None).is_err());
    }

    #[test]
    fn reads_entry_bytes_across_formats() {
        let temp = tempfile::tempdir().unwrap();
        let tar_bytes = build_tar_bytes();
        let tar_cases: Vec<(&str, Vec<u8>)> = vec![
            ("sample.tar", tar_bytes.clone()),
            ("sample.tar.gz", compress_gz(&tar_bytes)),
            ("sample.tar.bz2", compress_bz2(&tar_bytes)),
            ("sample.tar.xz", compress_xz(&tar_bytes)),
        ];

        for (file_name, bytes) in tar_cases {
            let archive_path = temp.path().join(file_name);
            fs::write(&archive_path, &bytes).unwrap();
            let normalized = archive_path.to_string_lossy().replace('\\', "/");
            let readme = build_archive_path(&normalized, "docs/readme.txt");

            let full = read_archive_entry_bytes(&readme, None).unwrap();
            assert_eq!(full.bytes, b"hello world", "{} content", file_name);
            assert!(!full.truncated, "{} full not truncated", file_name);

            let limited = read_archive_entry_bytes(&readme, Some(4)).unwrap();
            assert_eq!(limited.bytes, b"hell", "{} limited", file_name);
            assert!(limited.truncated, "{} truncated", file_name);

            let missing = build_archive_path(&normalized, "docs/missing.txt");
            assert!(
                read_archive_entry_bytes(&missing, None).is_err(),
                "{} missing",
                file_name
            );
        }

        let seven_path = temp.path().join("bundle.7z");
        crate::archive::formats::tests::build_7z_fixture(
            &seven_path,
            &[("hello.txt", &b"sevenz payload"[..])],
        );
        let seven_normalized = seven_path.to_string_lossy().replace('\\', "/");
        let seven_entry = read_archive_entry_bytes(
            &build_archive_path(&seven_normalized, "hello.txt"),
            None,
        )
        .unwrap();
        assert_eq!(seven_entry.bytes, b"sevenz payload");
        let seven_limited = read_archive_entry_bytes(
            &build_archive_path(&seven_normalized, "hello.txt"),
            Some(6),
        )
        .unwrap();
        assert_eq!(seven_limited.bytes, b"sevenz");
        assert!(seven_limited.truncated);

        let rar_path = temp.path().join("bundle.rar");
        let rar_bytes = crate::archive::formats::tests::build_rar5_fixture(&[
            ("docs/readme.txt", &b"hello world"[..]),
            ("root.txt", &b"root"[..]),
        ]);
        fs::write(&rar_path, rar_bytes).unwrap();
        let rar_normalized = rar_path.to_string_lossy().replace('\\', "/");
        let rar_entry = read_archive_entry_bytes(
            &build_archive_path(&rar_normalized, "docs/readme.txt"),
            None,
        )
        .unwrap();
        assert_eq!(rar_entry.bytes, b"hello world");
        let rar_limited = read_archive_entry_bytes(
            &build_archive_path(&rar_normalized, "root.txt"),
            Some(2),
        )
        .unwrap();
        assert_eq!(rar_limited.bytes, b"ro");
        assert!(rar_limited.truncated);
    }

    #[test]
    fn extracts_zip_entry_for_open_into_cache_and_reuses_it() {
        let temp = tempfile::tempdir().unwrap();
        let zip_path = build_zip(&temp, "sample.zip");
        let cache_root = temp.path().join("archive-open");
        let readme = build_archive_path(&zip_path, "docs/readme.txt");

        let target = extract_archive_entry_for_open(&readme, &cache_root).unwrap();
        assert!(target.starts_with(&cache_root));
        assert_eq!(target.file_name().unwrap().to_string_lossy(), "readme.txt");
        assert_eq!(fs::read(&target).unwrap(), b"hello world");

        let again = extract_archive_entry_for_open(&readme, &cache_root).unwrap();
        assert_eq!(again, target);
        assert_eq!(fs::read(&again).unwrap(), b"hello world");

        let chinese = build_archive_path(&zip_path, "中文名.txt");
        let chinese_target = extract_archive_entry_for_open(&chinese, &cache_root).unwrap();
        assert_eq!(
            chinese_target.file_name().unwrap().to_string_lossy(),
            "中文名.txt"
        );
        assert_eq!(fs::read(&chinese_target).unwrap(), b"cn");
        assert_ne!(chinese_target.parent(), target.parent());
    }

    #[test]
    fn sibling_archive_entries_in_same_directory_share_cache_parent() {
        let temp = tempfile::tempdir().unwrap();
        let zip_path = temp.path().join("siblings.zip");
        let mut writer = ZipWriter::new(fs::File::create(&zip_path).unwrap());
        let options = SimpleFileOptions::default();
        writer.add_directory("docs/", options).unwrap();
        for (name, body) in [
            ("docs/readme.txt", &b"readme"[..]),
            ("docs/guide.txt", &b"guide"[..]),
            ("docs/sub/other.txt", &b"other"[..]),
            ("root.txt", &b"root"[..]),
        ] {
            writer.start_file(name, options).unwrap();
            writer.write_all(body).unwrap();
        }
        writer.finish().unwrap();
        let zip_path = zip_path.to_string_lossy().replace('\\', "/");
        let cache_root = temp.path().join("archive-open");

        let readme = build_archive_path(&zip_path, "docs/readme.txt");
        let guide = build_archive_path(&zip_path, "docs/guide.txt");
        let other = build_archive_path(&zip_path, "docs/sub/other.txt");
        let root = build_archive_path(&zip_path, "root.txt");

        let readme_target = extract_archive_entry_for_open(&readme, &cache_root).unwrap();
        let guide_target = extract_archive_entry_for_open(&guide, &cache_root).unwrap();
        let other_target = extract_archive_entry_for_open(&other, &cache_root).unwrap();
        let root_target = extract_archive_entry_for_open(&root, &cache_root).unwrap();

        assert_eq!(fs::read(&readme_target).unwrap(), b"readme");
        assert_eq!(fs::read(&guide_target).unwrap(), b"guide");
        // 同目录兄弟条目父目录相同（多选属性「同文件夹」校验通过）。
        assert_eq!(readme_target.parent(), guide_target.parent());
        // 跨内部目录 / 归档根与子目录仍相互隔离。
        assert_ne!(readme_target.parent(), other_target.parent());
        assert_ne!(readme_target.parent(), root_target.parent());
    }

    #[test]
    fn rejects_too_large_and_missing_entries_for_open() {
        let temp = tempfile::tempdir().unwrap();
        let zip_path = build_zip(&temp, "sample.zip");
        let cache_root = temp.path().join("archive-open");
        let readme = build_archive_path(&zip_path, "docs/readme.txt");

        let too_large = extract_archive_entry_for_open_with_limit(&readme, &cache_root, 5)
            .unwrap_err();
        assert!(too_large.contains("too large"), "unexpected error: {too_large}");
        let wrote_anything = fs::read_dir(&cache_root)
            .map(|mut entries| entries.next().is_some())
            .unwrap_or(false);
        assert!(!wrote_anything, "oversized entry must not be written to cache");

        let missing = build_archive_path(&zip_path, "docs/missing.txt");
        assert!(extract_archive_entry_for_open(&missing, &cache_root).is_err());

        let root = build_archive_path(&zip_path, "");
        assert!(extract_archive_entry_for_open(&root, &cache_root).is_err());

        assert!(extract_archive_entry_for_open("C:/plain/file.txt", &cache_root).is_err());
    }

    #[test]
    fn sanitizes_archive_open_file_names() {
        assert_eq!(sanitize_archive_open_file_name("docs/readme.txt"), "readme.txt");
        assert_eq!(sanitize_archive_open_file_name("docs/a:b?.txt"), "a_b_.txt");
        assert_eq!(sanitize_archive_open_file_name("CON"), "_CON");
        assert_eq!(sanitize_archive_open_file_name("nested/con.txt"), "_con.txt");
        assert_eq!(sanitize_archive_open_file_name("docs/trailing. "), "trailing");
        assert_eq!(sanitize_archive_open_file_name("docs/. "), "entry.bin");

        let long_name = format!("{}.txt", "a".repeat(300));
        let sanitized = sanitize_archive_open_file_name(&long_name);
        assert_eq!(sanitized.chars().count(), ARCHIVE_OPEN_FILE_NAME_MAX_CHARS);
        assert!(sanitized.ends_with(".txt"));
    }

    #[test]
    fn cleanup_archive_open_cache_only_removes_stale_entries() {
        let temp = tempfile::tempdir().unwrap();
        let cache_root = temp.path().join("archive-open");
        let fresh = cache_root.join("fresh-key");
        let stale = cache_root.join("stale-key");
        let kept = cache_root.join("kept-key");
        for dir in [&fresh, &stale, &kept] {
            fs::create_dir_all(dir).unwrap();
            fs::write(dir.join("entry.txt"), b"x").unwrap();
        }
        let loose_file = cache_root.join("loose.txt");
        fs::write(&loose_file, b"x").unwrap();

        let max_age = Duration::from_secs(ARCHIVE_OPEN_CACHE_MAX_AGE_SECS);
        cleanup_archive_open_cache(&cache_root, Some("kept-key"), SystemTime::now(), max_age);
        assert!(fresh.exists());
        assert!(stale.exists());
        assert!(kept.exists());

        let future = SystemTime::now() + Duration::from_secs(8 * 24 * 60 * 60);
        cleanup_archive_open_cache(&cache_root, Some("kept-key"), future, max_age);
        assert!(!fresh.exists());
        assert!(!stale.exists());
        assert!(kept.exists());
        assert!(loose_file.exists());
    }

    // Batch 201: an AES zip is listed without a password, asks for one when
    // an entry is read, rejects a wrong one and opens with the right one.

    #[test]
    fn encrypted_zip_lists_without_password_and_reads_with_the_right_one() {
        let temp = tempfile::tempdir().unwrap();
        let zip_path = temp.path().join("locked.zip");
        let mut writer = ZipWriter::new(fs::File::create(&zip_path).unwrap());
        let options = SimpleFileOptions::default()
            .with_aes_encryption(zip::AesMode::Aes256, "secret-201");
        writer.start_file("secret.txt", options).unwrap();
        writer.write_all(b"top secret").unwrap();
        writer.finish().unwrap();

        let normalized = zip_path.to_string_lossy().replace('\\', "/");
        let root = build_archive_path(&normalized, "");
        let contents = read_archive_dir(&root, true, true).unwrap();
        let names: Vec<&str> = contents.entries.iter().map(|entry| entry.name.as_str()).collect();
        assert!(names.contains(&"secret.txt"), "listing: {names:?}");

        let entry = build_archive_path(&normalized, "secret.txt");
        assert_eq!(
            read_archive_entry_bytes(&entry, None).unwrap_err(),
            ARCHIVE_ERROR_PASSWORD_REQUIRED
        );
        assert_eq!(
            read_archive_entry_bytes_with_password(&entry, None, Some("wrong")).unwrap_err(),
            ARCHIVE_ERROR_WRONG_PASSWORD
        );
        let bytes = read_archive_entry_bytes_with_password(&entry, None, Some("secret-201")).unwrap();
        assert_eq!(bytes.bytes, b"top secret");
    }

    // Batch 201: writes the AES-256 zip fixture of the acceptance rounds when
    // SFM_AES_ZIP_FIXTURE_OUT names the output file. Without the variable the
    // test is a no-op, so the normal run stays untouched.
    #[test]
    fn emit_aes_zip_fixture_when_env_is_set() {
        let Some(out) = std::env::var_os("SFM_AES_ZIP_FIXTURE_OUT") else {
            return;
        };
        let out_path = PathBuf::from(out);
        let password =
            std::env::var("SFM_AES_ZIP_FIXTURE_PASSWORD").unwrap_or_else(|_| "fluxfile201".to_string());
        let mut writer = ZipWriter::new(fs::File::create(&out_path).unwrap());
        let make_options =
            || SimpleFileOptions::default().with_aes_encryption(zip::AesMode::Aes256, password.as_str());
        writer.add_directory("docs/", make_options()).unwrap();
        writer.start_file("docs/readme.txt", make_options()).unwrap();
        writer.write_all(b"encrypted readme 201\n").unwrap();
        writer.start_file("top.txt", make_options()).unwrap();
        writer.write_all(b"top secret 201\n").unwrap();
        writer.finish().unwrap();
        assert!(out_path.exists());
    }

    // Batch 202: legacy ZipCrypto zip — listing needs no password, reading
    // asks for one, rejects a wrong one and opens with the right one.

    #[test]
    fn zipcrypto_zip_lists_without_password_and_reads_with_the_right_one() {
        let temp = tempfile::tempdir().unwrap();
        let zip_path = temp.path().join("zipcrypto.zip");
        crate::archive::formats::tests::build_zipcrypto_zip_fixture(
            &zip_path,
            &[
                ("docs/readme.txt", b"zipcrypto readme 202\n"),
                ("top.txt", b"zipcrypto top 202\n"),
            ],
            "fluxfile202",
        );

        let normalized = zip_path.to_string_lossy().replace('\\', "/");
        let root = build_archive_path(&normalized, "");
        let contents = read_archive_dir(&root, true, true).unwrap();
        let names: Vec<&str> = contents.entries.iter().map(|entry| entry.name.as_str()).collect();
        assert!(names.contains(&"docs"), "listing: {names:?}");
        assert!(names.contains(&"top.txt"), "listing: {names:?}");

        let entry = build_archive_path(&normalized, "top.txt");
        assert_eq!(
            read_archive_entry_bytes(&entry, None).unwrap_err(),
            ARCHIVE_ERROR_PASSWORD_REQUIRED
        );
        assert_eq!(
            read_archive_entry_bytes_with_password(&entry, None, Some("wrong")).unwrap_err(),
            ARCHIVE_ERROR_WRONG_PASSWORD
        );
        let bytes =
            read_archive_entry_bytes_with_password(&entry, None, Some("fluxfile202")).unwrap();
        assert_eq!(bytes.bytes, b"zipcrypto top 202\n");
    }

    // Batch 202: 7z with an encrypted header — even the listing asks for a
    // password, rejects a wrong one and lists/reads with the right one.

    #[test]
    fn encrypted_header_sevenz_requires_password_to_list_and_reads_with_the_right_one() {
        let temp = tempfile::tempdir().unwrap();
        let archive_path = temp.path().join("header-locked.7z");
        crate::archive::formats::tests::build_7z_encrypted_fixture(
            &archive_path,
            &[
                ("docs/readme.txt", b"sevenz header readme 202\n"),
                ("top.txt", b"sevenz header top 202\n"),
            ],
            "fluxfile202",
            true,
        );

        let normalized = archive_path.to_string_lossy().replace('\\', "/");
        let root = build_archive_path(&normalized, "");
        assert_eq!(
            read_archive_dir(&root, true, true).unwrap_err(),
            ARCHIVE_ERROR_PASSWORD_REQUIRED
        );
        assert_eq!(
            read_archive_dir_with_password(&root, true, true, Some("wrong")).unwrap_err(),
            ARCHIVE_ERROR_WRONG_PASSWORD
        );

        let contents =
            read_archive_dir_with_password(&root, true, true, Some("fluxfile202")).unwrap();
        let names: Vec<&str> = contents.entries.iter().map(|entry| entry.name.as_str()).collect();
        assert!(names.contains(&"docs"), "listing: {names:?}");
        assert!(names.contains(&"top.txt"), "listing: {names:?}");

        let entry = build_archive_path(&normalized, "top.txt");
        let bytes =
            read_archive_entry_bytes_with_password(&entry, None, Some("fluxfile202")).unwrap();
        assert_eq!(bytes.bytes, b"sevenz header top 202\n");
    }

    // Batch 202: 7z with plaintext header and encrypted data — listing works
    // without a password, reading asks for one and checks it.

    #[test]
    fn encrypted_data_sevenz_lists_without_password_and_reads_with_the_right_one() {
        let temp = tempfile::tempdir().unwrap();
        let archive_path = temp.path().join("data-locked.7z");
        crate::archive::formats::tests::build_7z_encrypted_fixture(
            &archive_path,
            &[
                ("docs/readme.txt", b"sevenz data readme 202\n"),
                ("top.txt", b"sevenz data top 202\n"),
            ],
            "fluxfile202",
            false,
        );

        let normalized = archive_path.to_string_lossy().replace('\\', "/");
        let root = build_archive_path(&normalized, "");
        let contents = read_archive_dir(&root, true, true).unwrap();
        let names: Vec<&str> = contents.entries.iter().map(|entry| entry.name.as_str()).collect();
        assert!(names.contains(&"docs"), "listing: {names:?}");
        assert!(names.contains(&"top.txt"), "listing: {names:?}");

        let entry = build_archive_path(&normalized, "top.txt");
        assert_eq!(
            read_archive_entry_bytes(&entry, None).unwrap_err(),
            ARCHIVE_ERROR_PASSWORD_REQUIRED
        );
        assert_eq!(
            read_archive_entry_bytes_with_password(&entry, None, Some("wrong")).unwrap_err(),
            ARCHIVE_ERROR_WRONG_PASSWORD
        );
        let bytes =
            read_archive_entry_bytes_with_password(&entry, None, Some("fluxfile202")).unwrap();
        assert_eq!(bytes.bytes, b"sevenz data top 202\n");
    }

    // Batch 202: RAR5 with member-level encryption — listing works without a
    // password, reading asks for one, rejects a wrong one and opens the right one.

    #[test]
    fn encrypted_member_rar_lists_without_password_and_reads_with_the_right_one() {
        let temp = tempfile::tempdir().unwrap();
        let archive_path = temp.path().join("member-locked.rar");
        let bytes = crate::archive::formats::tests::build_rar5_encrypted_fixture(
            &[
                ("docs/readme.txt", b"rar5 encrypted readme 202 lines\n"),
                ("top.txt", b"rar5 top 202 ok\n"),
            ],
            "fluxfile202",
        );
        fs::write(&archive_path, bytes).unwrap();

        let normalized = archive_path.to_string_lossy().replace('\\', "/");
        let root = build_archive_path(&normalized, "");
        let contents = read_archive_dir(&root, true, true).unwrap();
        let names: Vec<&str> = contents.entries.iter().map(|entry| entry.name.as_str()).collect();
        assert!(names.contains(&"docs"), "listing: {names:?}");
        assert!(names.contains(&"top.txt"), "listing: {names:?}");

        let entry = build_archive_path(&normalized, "top.txt");
        assert_eq!(
            read_archive_entry_bytes(&entry, None).unwrap_err(),
            ARCHIVE_ERROR_PASSWORD_REQUIRED
        );
        assert_eq!(
            read_archive_entry_bytes_with_password(&entry, None, Some("wrong")).unwrap_err(),
            ARCHIVE_ERROR_WRONG_PASSWORD
        );
        let bytes =
            read_archive_entry_bytes_with_password(&entry, None, Some("fluxfile202")).unwrap();
        assert_eq!(bytes.bytes, b"rar5 top 202 ok\n");
    }
}
