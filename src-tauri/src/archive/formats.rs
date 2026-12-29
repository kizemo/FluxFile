// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

// FORK-MODIFICATION 2026-11-30（缺陷三：rar 等非 zip 压缩文件缺少「解压到」右键子菜单）。
//
// **统一压缩格式入口**。原实现只有 `extract_zip_to_directory_with_sink` 一个出口，
// 前端也只对 `.zip` 显示「解压到」子菜单 —— 用户拿 `.rar` 右键时压根看不到入口。
//
// 这一层负责：认格式 → 选解码器 → 解到目标目录，并把进度/取消透传给作业层。
//
// 路径安全沿用既有规则：条目相对路径不得含 `..`、不得是绝对路径
// （`is_safe_archive_relative_path`），解出来的目标必须落在目标目录里。

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::utils::normalize_path;

use super::encoding::ArchiveCheckResult;
use super::extract::{
    copy_with_periodic_cancel, extract_zip_to_directory_with_sink, is_safe_archive_relative_path,
    shared_root_directory,
};
use super::jobs::{
    ProgressSink, ARCHIVE_ERROR_OUTPUT_ALREADY_EXISTS, ARCHIVE_ERROR_WRONG_PASSWORD,
};

/// 可作为「文件夹浏览」的归档后缀。
///
/// FORK-MODIFICATION 2026-12-22（批次 110）：与前端
/// `src/utils/archive-paths.ts` 的 `BROWSABLE_ARCHIVE_SUFFIXES` 逐字对齐，
/// 并作为**单一来源** —— 归档路径协议（`archive::browse`）判断「这条路径是不是
/// 归档内部」时用的就是这张表，不能另起一份，否则两边会漂。
///
/// 单文件压缩（`.gz` / `.bz2` / `.xz`）不在此列 —— 它们没有目录层级。
pub const BROWSABLE_ARCHIVE_SUFFIXES: [&str; 11] = [
    ".tar.gz",
    ".tgz",
    ".tar.bz2",
    ".tbz2",
    ".tbz",
    ".tar.xz",
    ".txz",
    ".tar",
    ".zip",
    ".7z",
    ".rar",
];

/// 支持解压的压缩格式。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArchiveFormat {
    Zip,
    Tar,
    TarGz,
    TarBz2,
    TarXz,
    Gz,
    Bz2,
    Xz,
    SevenZ,
    Rar,
}

/// 供前端「按内容嗅探归档」使用的轻量描述。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveFormatInfo {
    pub format: &'static str,
    pub browsable: bool,
    pub extractable: bool,
}

/// 嗅探一个本地文件是不是压缩包（先认文件头魔数，认不出再回退扩展名）。
///
/// 前端用它给改了名的压缩包兜底：双击打开（`browsable`）与右键「解压到」
/// （`extractable`）。目录或不存在的路径一律返回 `None`，避免扩展名兜底把
/// 名叫 `x.zip` 的目录误判成归档。
#[tauri::command]
pub fn detect_archive_format(path: String) -> Result<Option<ArchiveFormatInfo>, String> {
    let path = PathBuf::from(normalize_path(&path));

    if !path.is_file() {
        return Ok(None);
    }

    let Some(format) = ArchiveFormat::detect_from_path(&path) else {
        return Ok(None);
    };

    // FORK-MODIFICATION 2026-12-22（缺陷：双击 pptx/docx/xlsx 等被当成归档目录跳转）。
    // Office 文档、电子书、jar/apk 本身就是 ZIP 容器，只看文件头魔数会误判成压缩包，
    // 前端随即把「打开文件」当成「进入归档浏览」，双击应用文档就变成打不开的目录。
    if format == ArchiveFormat::Zip && zip_looks_like_document_container(&path) {
        return Ok(None);
    }

    Ok(Some(ArchiveFormatInfo {
        format: format.as_str(),
        browsable: format.is_browsable(),
        extractable: true,
    }))
}

/// 这个 ZIP 文件其实是办公文档 / 电子书 / 应用包（而不是给人解压的压缩包）吗？
///
/// 判据取自这些容器固定的内部结构，而不是扩展名（改名后的文档仍应正常打开）：
/// - OOXML（docx / xlsx / pptx / docm / xlsm …）：根目录有 `[Content_Types].xml`
/// - ODF（odt / ods / odp …）：根目录 `mimetype` 以 `application/vnd.oasis.opendocument` 开头
/// - EPUB：根目录 `mimetype` 是 `application/epub+zip`
/// - jar / apk：`META-INF/MANIFEST.MF` 或 `AndroidManifest.xml`
fn zip_looks_like_document_container(path: &Path) -> bool {
    let Ok(file) = fs::File::open(path) else {
        return false;
    };
    let Ok(mut archive) = zip::ZipArchive::new(file) else {
        return false;
    };

    if archive.by_name("[Content_Types].xml").is_ok() {
        return true;
    }
    if archive.by_name("AndroidManifest.xml").is_ok() {
        return true;
    }
    if archive.by_name("META-INF/MANIFEST.MF").is_ok() {
        return true;
    }

    if let Ok(entry) = archive.by_name("mimetype") {
        let mut content = String::new();
        if entry.take(128).read_to_string(&mut content).is_ok() {
            let lower = content.trim().to_ascii_lowercase();
            if lower.starts_with("application/vnd.oasis.opendocument")
                || lower.starts_with("application/epub+zip")
            {
                return true;
            }
        }
    }

    false
}

impl ArchiveFormat {
    /// 按文件名（扩展名链）认格式。认不出来返回 `None`。
    pub fn from_path(path: &Path) -> Option<Self> {
        let name = path.file_name()?.to_string_lossy().to_ascii_lowercase();

        // 先判长后缀，避免 `.tar.gz` 被当成普通 `.gz`。
        if name.ends_with(".tar.gz") || name.ends_with(".tgz") {
            return Some(Self::TarGz);
        }
        if name.ends_with(".tar.bz2") || name.ends_with(".tbz2") || name.ends_with(".tbz") {
            return Some(Self::TarBz2);
        }
        if name.ends_with(".tar.xz") || name.ends_with(".txz") {
            return Some(Self::TarXz);
        }
        if name.ends_with(".tar") {
            return Some(Self::Tar);
        }
        if name.ends_with(".zip") {
            return Some(Self::Zip);
        }
        if name.ends_with(".7z") {
            return Some(Self::SevenZ);
        }
        if name.ends_with(".rar") {
            return Some(Self::Rar);
        }
        if name.ends_with(".gz") {
            return Some(Self::Gz);
        }
        if name.ends_with(".bz2") {
            return Some(Self::Bz2);
        }
        if name.ends_with(".xz") {
            return Some(Self::Xz);
        }

        None
    }

    /// 格式的稳定短名（前端只需要知道「认出了什么」）。
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Zip => "zip",
            Self::Tar => "tar",
            Self::TarGz => "tar.gz",
            Self::TarBz2 => "tar.bz2",
            Self::TarXz => "tar.xz",
            Self::Gz => "gz",
            Self::Bz2 => "bz2",
            Self::Xz => "xz",
            Self::SevenZ => "7z",
            Self::Rar => "rar",
        }
    }

    /// 能不能作为文件夹浏览（与前端 `BROWSABLE_ARCHIVE_SUFFIXES` 对齐）。
    ///
    /// 这张表与 [`BROWSABLE_ARCHIVE_SUFFIXES`] 必须一致 —— 归档路径协议
    /// （`archive::browse`）用后者判断「这条路径是不是归档内部」，
    /// 用前者判断「这个格式能不能被浏览」，两者漂了就判错。
    pub fn is_browsable(self) -> bool {
        matches!(
            self,
            Self::Zip
                | Self::Tar
                | Self::TarGz
                | Self::TarBz2
                | Self::TarXz
                | Self::SevenZ
                | Self::Rar
        )
    }

    /// 按文件头（魔数）嗅探格式；文件头认不出来时回退到扩展名判定。
    ///
    /// 浏览归档树（`archive::browse`）统一走这里，因此把 `.zip` 改名成 `.bin`、
    /// 或把 `.tar.gz` 改名成 `.tar`，仍能按实际内容识别并打开。
    pub fn detect_from_path(path: &Path) -> Option<Self> {
        Self::sniff_magic(path).or_else(|| Self::from_path(path))
    }

    fn sniff_magic(path: &Path) -> Option<Self> {
        let mut file = fs::File::open(path).ok()?;
        let mut prefix = [0u8; 512];
        let mut filled = 0usize;
        while filled < prefix.len() {
            match file.read(&mut prefix[filled..]) {
                Ok(0) => break,
                Ok(n) => filled += n,
                Err(_) => break,
            }
        }
        Self::detect_from_magic(path, &prefix[..filled])
    }

    fn detect_from_magic(path: &Path, prefix: &[u8]) -> Option<Self> {
        if prefix.starts_with(b"PK\x03\x04")
            || prefix.starts_with(b"PK\x05\x06")
            || prefix.starts_with(b"PK\x07\x08")
        {
            return Some(Self::Zip);
        }
        if prefix.starts_with(&[0x37, 0x7A, 0xBC, 0xAF, 0x27, 0x1C]) {
            return Some(Self::SevenZ);
        }
        if prefix.starts_with(b"Rar!\x1A\x07") {
            return Some(Self::Rar);
        }
        if looks_like_tar_header(prefix) {
            return Some(Self::Tar);
        }
        if prefix.starts_with(&[0x1F, 0x8B]) {
            return Some(Self::compressed_stream_format(path, TarCodec::Gz));
        }
        if prefix.starts_with(b"BZh") {
            return Some(Self::compressed_stream_format(path, TarCodec::Bz2));
        }
        if prefix.starts_with(&[0xFD, 0x37, 0x7A, 0x58, 0x5A, 0x00]) {
            return Some(Self::compressed_stream_format(path, TarCodec::Xz));
        }
        None
    }

    /// gzip / bzip2 / xz 流：解出前 512 字节看看是不是 tar —— 是就是 tar 压缩包，否则是单文件压缩。
    fn compressed_stream_format(path: &Path, codec: TarCodec) -> Self {
        let Ok(file) = fs::File::open(path) else {
            return codec.single_file_format();
        };
        let decompressed = match codec {
            TarCodec::Gz => read_decompressed_prefix(flate2::read::GzDecoder::new(file)),
            TarCodec::Bz2 => read_decompressed_prefix(bzip2::read::BzDecoder::new(file)),
            TarCodec::Xz => read_decompressed_prefix(xz2::read::XzDecoder::new(file)),
        };
        if looks_like_tar_header(&decompressed) {
            codec.tar_format()
        } else {
            codec.single_file_format()
        }
    }

    /// 这个格式能不能带密码。
    pub fn supports_password(&self) -> bool {
        matches!(self, Self::Zip | Self::SevenZ | Self::Rar)
    }
}

#[cfg(test)]
mod browsable_suffix_tests {
    use super::*;

    #[test]
    fn browsable_suffixes_all_map_to_browsable_formats() {
        // 阳性对照：白名单里的每个后缀都要能被认出来，而且认出来的格式可浏览。
        for suffix in BROWSABLE_ARCHIVE_SUFFIXES {
            let file_name = format!("a{suffix}");
            let path = Path::new(&file_name);
            let format = ArchiveFormat::from_path(path)
                .unwrap_or_else(|| panic!("{suffix} 应当能认出归档格式"));

            assert!(
                format.is_browsable(),
                "{suffix} 认出的 {format:?} 应当可以浏览"
            );
        }
    }

    #[test]
    fn single_file_compressions_are_not_browsable() {
        // 阴性对照：单文件压缩没有目录层级，不在白名单里，也不可浏览。
        for suffix in [".gz", ".bz2", ".xz"] {
            let file_name = format!("a{suffix}");
            let path = Path::new(&file_name);
            let format = ArchiveFormat::from_path(path).expect("single file format");

            assert!(!format.is_browsable(), "{suffix} 不可以当文件夹浏览");
            assert!(
                !BROWSABLE_ARCHIVE_SUFFIXES.contains(&suffix),
                "{suffix} 不该出现在可浏览后缀表里"
            );
        }
    }

    #[test]
    fn browsable_formats_all_have_a_suffix_in_the_table() {
        let formats = [
            ArchiveFormat::Zip,
            ArchiveFormat::Tar,
            ArchiveFormat::TarGz,
            ArchiveFormat::TarBz2,
            ArchiveFormat::TarXz,
            ArchiveFormat::SevenZ,
            ArchiveFormat::Rar,
        ];

        for format in formats {
            assert!(format.is_browsable(), "{format:?} 应当可以浏览");
        }

        // 表里至少要覆盖到每种可浏览格式的一个代表后缀。
        for suffix in [".zip", ".tar", ".tar.gz", ".tar.bz2", ".tar.xz", ".7z", ".rar"] {
            assert!(
                BROWSABLE_ARCHIVE_SUFFIXES.contains(&suffix),
                "{suffix} 应当出现在可浏览后缀表里"
            );
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum TarCodec {
    Gz,
    Bz2,
    Xz,
}

impl TarCodec {
    fn tar_format(self) -> ArchiveFormat {
        match self {
            Self::Gz => ArchiveFormat::TarGz,
            Self::Bz2 => ArchiveFormat::TarBz2,
            Self::Xz => ArchiveFormat::TarXz,
        }
    }

    fn single_file_format(self) -> ArchiveFormat {
        match self {
            Self::Gz => ArchiveFormat::Gz,
            Self::Bz2 => ArchiveFormat::Bz2,
            Self::Xz => ArchiveFormat::Xz,
        }
    }
}

/// 解压流最多读 512 字节（一个 tar 头），用来判断里面是不是 tar。
fn read_decompressed_prefix<R: Read>(mut decoder: R) -> Vec<u8> {
    let mut out = vec![0u8; 512];
    let mut filled = 0usize;
    while filled < out.len() {
        match decoder.read(&mut out[filled..]) {
            Ok(0) => break,
            Ok(n) => filled += n,
            Err(_) => break,
        }
    }
    out.truncate(filled);
    out
}

/// 前 512 字节是否像一个 tar 头：优先看 offset 257 的 `ustar` 魔数，其次校验和字段与计算结果一致。
fn looks_like_tar_header(bytes: &[u8]) -> bool {
    if bytes.len() < 512 {
        return false;
    }
    let header = &bytes[..512];
    if header[..100].iter().all(|byte| *byte == 0) {
        return false;
    }
    if &header[257..262] == b"ustar" {
        return true;
    }
    let Some(stored) = parse_tar_octal(&header[148..156]) else {
        return false;
    };
    if stored == 0 {
        return false;
    }
    let mut sum: u32 = 0;
    for (index, byte) in header.iter().enumerate() {
        sum += if (148..156).contains(&index) {
            0x20
        } else {
            u32::from(*byte)
        };
    }
    stored == sum
}

fn parse_tar_octal(field: &[u8]) -> Option<u32> {
    let trimmed: Vec<u8> = field
        .iter()
        .copied()
        .skip_while(|byte| *byte == b' ' || *byte == 0)
        .take_while(|byte| *byte != b' ' && *byte != 0)
        .collect();
    if trimmed.is_empty() || trimmed.iter().any(|byte| !(b'0'..=b'7').contains(byte)) {
        return None;
    }
    let mut value: u32 = 0;
    for byte in trimmed {
        value = value.checked_mul(8)?.checked_add(u32::from(byte - b'0'))?;
    }
    Some(value)
}

/// 打开压缩包文件。
fn open_archive_file(path: &Path) -> Result<fs::File, String> {
    fs::File::open(path).map_err(|error| format!("Failed to open archive: {}", error))
}

/// 解压到目标目录（统一入口）。
///
/// `password` 只有 zip / 7z / rar 认；`encoding`（条目名编码）只有 zip 认。
pub fn extract_archive_to_directory_with_sink(
    archive_path: &Path,
    dest_dir: &Path,
    password: Option<&[u8]>,
    encoding: Option<&str>,
    sink: Option<&ProgressSink>,
) -> Result<(), String> {
    let format = ArchiveFormat::detect_from_path(archive_path)
        .ok_or_else(|| format!("Unsupported archive format: {}", archive_path.display()))?;

    fs::create_dir_all(dest_dir)
        .map_err(|error| format!("Failed to create destination: {}", error))?;

    match format {
        ArchiveFormat::Zip => {
            extract_zip_to_directory_with_sink(archive_path, dest_dir, password, encoding, sink)
        }
        ArchiveFormat::Tar => extract_plain_tar_to_directory_with_sink(archive_path, dest_dir, sink),
        ArchiveFormat::TarGz => {
            let decoder = flate2::read::GzDecoder::new(open_archive_file(archive_path)?);
            extract_tar_to_directory_with_sink(decoder, dest_dir, sink)
        }
        ArchiveFormat::TarBz2 => {
            let decoder = bzip2::read::BzDecoder::new(open_archive_file(archive_path)?);
            extract_tar_to_directory_with_sink(decoder, dest_dir, sink)
        }
        ArchiveFormat::TarXz => {
            let decoder = xz2::read::XzDecoder::new(open_archive_file(archive_path)?);
            extract_tar_to_directory_with_sink(decoder, dest_dir, sink)
        }
        ArchiveFormat::Gz => {
            let decoder = flate2::read::GzDecoder::new(open_archive_file(archive_path)?);
            extract_single_file_to_directory(archive_path, dest_dir, decoder, sink)
        }
        ArchiveFormat::Bz2 => {
            let decoder = bzip2::read::BzDecoder::new(open_archive_file(archive_path)?);
            extract_single_file_to_directory(archive_path, dest_dir, decoder, sink)
        }
        ArchiveFormat::Xz => {
            let decoder = xz2::read::XzDecoder::new(open_archive_file(archive_path)?);
            extract_single_file_to_directory(archive_path, dest_dir, decoder, sink)
        }
        ArchiveFormat::SevenZ => {
            extract_sevenz_to_directory_with_sink(archive_path, dest_dir, password, sink)
        }
        ArchiveFormat::Rar => extract_rar_to_directory_with_sink(archive_path, dest_dir, password, sink),
    }
}

/// 解开**未压缩**的 tar：文件可 seek，所以先数一遍条目总数，进度能给真百分比。
fn extract_plain_tar_to_directory_with_sink(
    archive_path: &Path,
    dest_dir: &Path,
    sink: Option<&ProgressSink>,
) -> Result<(), String> {
    let mut counting = tar::Archive::new(open_archive_file(archive_path)?);
    let total = counting
        .entries()
        .map_err(|error| format!("Failed to read tar archive: {}", error))?
        .count()
        .max(1) as u32;

    let archive = tar::Archive::new(open_archive_file(archive_path)?);
    extract_tar_entries_to_directory(archive, dest_dir, sink, Some(total))
}

/// 解开 tar（可能被 gzip / bzip2 / xz 包着）。
///
/// 压缩过的 tar 是流，解不开第二遍 ⇒ 不知道条目总数，进度按已处理条目数估算。
fn extract_tar_to_directory_with_sink<R: Read>(
    reader: R,
    dest_dir: &Path,
    sink: Option<&ProgressSink>,
) -> Result<(), String> {
    let archive = tar::Archive::new(reader);
    extract_tar_entries_to_directory(archive, dest_dir, sink, None)
}

/// tar 条目逐个落到目标目录。
fn extract_tar_entries_to_directory<R: Read>(
    mut archive: tar::Archive<R>,
    dest_dir: &Path,
    sink: Option<&ProgressSink>,
    total: Option<u32>,
) -> Result<(), String> {
    archive.set_preserve_permissions(true);
    archive.set_overwrite(true);

    let entries = archive
        .entries()
        .map_err(|error| format!("Failed to read tar archive: {}", error))?;

    let mut index: u32 = 0;

    for entry in entries {
        let mut entry = entry.map_err(|error| format!("Failed to read tar entry: {}", error))?;

        if let Some(progress_sink) = sink {
            progress_sink.check_cancelled()?;
        }

        let relative = entry
            .path()
            .map_err(|error| format!("Failed to read tar entry path: {}", error))?
            .into_owned();

        if !is_safe_archive_relative_path(&relative) {
            return Err("Archive contains unsafe path entry".to_string());
        }

        index += 1;

        let detail = relative.to_string_lossy().to_string();

        // 先把目标条目的父目录建出来。
        //
        // tar 档里不一定带「目录条目」：只有 `nested/hello.txt` 这一个文件条目时，
        // `tar` crate 的 unpack 会直接 `File::create(out/nested/hello.txt)`，
        // 而 `out/nested` 还不存在 ⇒ 失败。资源管理器 / 7-Zip 都是「按需建目录」。
        let destination = dest_dir.join(&relative);

        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent).map_err(|error| {
                format!(
                    "Failed to create directory for tar entry {}: {}",
                    detail, error
                )
            })?;
        }

        if let Some(progress_sink) = sink {
            let percent = match total {
                Some(total) => (index * 100 / total).min(100),
                // 不知道总数：按条目数给个保守的进度，别假装知道。
                None => ((index as u64 * 100) / 1000).min(99) as u32,
            };

            progress_sink.report(percent, detail.clone());
        }

        // FORK-MODIFICATION 2026-11-30：必须用 `unpack_in`（解到**根目录**），
        // 不能用 `unpack` —— 后者把参数当成**目标文件路径**，
        // 于是它去创建 `out` 这个目录本身当文件，直接失败：
        // "failed to unpack 'nested/hello.txt' into '...\\out'"。
        entry
            .unpack_in(dest_dir)
            .map_err(|error| format!("Failed to extract tar entry {}: {}", detail, error))?;
    }

    if let Some(progress_sink) = sink {
        progress_sink.report(100, String::new());
    }

    Ok(())
}

/// 解开**单文件**压缩（`.gz` / `.bz2` / `.xz`）：产物是「去掉压缩后缀的同名文件」。
fn extract_single_file_to_directory<R: Read>(
    archive_path: &Path,
    dest_dir: &Path,
    mut reader: R,
    sink: Option<&ProgressSink>,
) -> Result<(), String> {
    let stem = archive_path
        .file_stem()
        .ok_or_else(|| "Invalid archive name".to_string())?;
    let out_path = dest_dir.join(stem);

    if out_path.exists() {
        return Err(ARCHIVE_ERROR_OUTPUT_ALREADY_EXISTS.to_string());
    }

    let mut outfile = fs::File::create(&out_path)
        .map_err(|error| format!("Failed to create file: {}", error))?;

    match copy_with_periodic_cancel(&mut reader, &mut outfile, sink) {
        Ok(()) => Ok(()),
        Err(message) => {
            let _ = fs::remove_file(&out_path);

            if message == super::jobs::ARCHIVE_JOB_CANCELLED {
                return Err(message);
            }

            Err(message)
        }
    }
}

/// 7z 解压（`sevenz-rust2`）。
fn extract_sevenz_to_directory_with_sink(
    archive_path: &Path,
    dest_dir: &Path,
    password: Option<&[u8]>,
    sink: Option<&ProgressSink>,
) -> Result<(), String> {
    sevenz_extract::extract_to_directory(archive_path, dest_dir, password, sink)
}

/// rar 解压（`unrar-rs`）。
fn extract_rar_to_directory_with_sink(
    archive_path: &Path,
    dest_dir: &Path,
    password: Option<&[u8]>,
    sink: Option<&ProgressSink>,
) -> Result<(), String> {
    rar_extract::extract_to_directory(archive_path, dest_dir, password, sink)
}

/// 7z 的单独实现：crate API 与 zip 差别太大，单独一个文件更清楚。
///
/// 走 `ArchiveReader::for_each_entries` 而不是 `sevenz_rust2::decompress_file`：
/// 只有前者能逐条目上报进度、响应取消，以及按本项目 zip 的口径剥掉
/// 「所有条目共享的那一层顶层目录」。
pub mod sevenz_extract {
    use super::*;
    use std::borrow::Cow;
    use sevenz_rust2::{ArchiveReader, Password};

    pub fn extract_to_directory(
        archive_path: &Path,
        dest_dir: &Path,
        password: Option<&[u8]>,
        sink: Option<&ProgressSink>,
    ) -> Result<(), String> {
        let password = match password {
            Some(bytes) => Password::from(
                std::str::from_utf8(bytes)
                    .map_err(|_| "Archive password is not valid UTF-8".to_string())?,
            ),
            None => Password::empty(),
        };

        let mut reader = ArchiveReader::open(archive_path, password)
            .map_err(|error| format!("Failed to open 7z archive: {}", error))?;

        // 条目清单先取全：剥共享根目录要**看全部条目**才能决定，
        // 而 for_each_entries 是流式的、一遍只给一个条目。
        let entry_paths: Vec<(PathBuf, bool)> = reader
            .archive()
            .files
            .iter()
            .map(|entry| (PathBuf::from(&entry.name), entry.is_directory))
            .collect();

        for (path, _) in &entry_paths {
            if !is_safe_archive_relative_path(path) {
                return Err("7z archive contains unsafe path entry".to_string());
            }
        }

        let root_dir = shared_root_directory(entry_paths);
        let total_entries = reader.archive().files.len().max(1) as u32;

        let canonical_dest_dir = dest_dir
            .canonicalize()
            .map_err(|error| format!("Failed to resolve destination: {}", error))?;

        let mut processed: u32 = 0;

        reader
            .for_each_entries(|entry, entry_reader| {
                if let Some(progress_sink) = sink {
                    progress_sink
                        .check_cancelled()
                        .map_err(|message| sevenz_rust2::Error::Other(Cow::Owned(message)))?;
                }

                let entry_path = PathBuf::from(&entry.name);

                let relative_path = match &root_dir {
                    Some(root) => entry_path
                        .strip_prefix(root)
                        .unwrap_or(&entry_path)
                        .to_path_buf(),
                    None => entry_path.clone(),
                };

                if relative_path.as_os_str().is_empty() {
                    return Ok(true);
                }

                let out_path = dest_dir.join(&relative_path);

                if !out_path.starts_with(dest_dir) {
                    return Err(sevenz_rust2::Error::Other(Cow::Borrowed(
                        "7z extraction blocked due to unsafe output path",
                    )));
                }

                if entry.is_directory {
                    fs::create_dir_all(&out_path).map_err(|error| {
                        sevenz_rust2::Error::Other(Cow::Owned(format!(
                            "Failed to create directory: {}",
                            error
                        )))
                    })?;
                } else {
                    if let Some(parent) = out_path.parent() {
                        fs::create_dir_all(parent).map_err(|error| {
                            sevenz_rust2::Error::Other(Cow::Owned(format!(
                                "Failed to create parent directory: {}",
                                error
                            )))
                        })?;
                    }

                    let mut file = fs::File::create(&out_path).map_err(|error| {
                        sevenz_rust2::Error::Other(Cow::Owned(format!(
                            "Failed to create file: {}",
                            error
                        )))
                    })?;

                    std::io::copy(entry_reader, &mut file).map_err(|error| {
                        sevenz_rust2::Error::Other(Cow::Owned(format!(
                            "Failed to extract 7z entry {}: {}",
                            entry.name, error
                        )))
                    })?;
                }

                // 落地之后再确认一次父目录还在目标目录里 ——
                // `..` 之类的名字光靠 starts_with 拦不住。
                if let Some(parent) = out_path.parent() {
                    let resolved_parent = parent.canonicalize().map_err(|error| {
                        sevenz_rust2::Error::Other(Cow::Owned(format!(
                            "Failed to resolve output path: {}",
                            error
                        )))
                    })?;

                    if !resolved_parent.starts_with(&canonical_dest_dir) {
                        return Err(sevenz_rust2::Error::Other(Cow::Borrowed(
                            "7z extraction blocked due to unsafe output path",
                        )));
                    }
                }

                processed += 1;

                if let Some(progress_sink) = sink {
                    let percent = (processed * 100 / total_entries).min(100);
                    progress_sink.report(percent, entry.name.clone());
                }

                Ok(true)
            })
            .map_err(|error| format!("Failed to extract 7z archive: {}", error))?;

        if let Some(progress_sink) = sink {
            progress_sink.report(100, String::new());
        }

        Ok(())
    }
}

/// rar 的单独实现：`unrar-rs` 的条目 API 与 zip 差别太大，单独一个文件更清楚。
pub mod rar_extract {
    use super::*;
    use unrar_rs::{ExtractOptions, RarArchive};

    pub fn extract_to_directory(
        archive_path: &Path,
        dest_dir: &Path,
        password: Option<&[u8]>,
        sink: Option<&ProgressSink>,
    ) -> Result<(), String> {
        let password_text = match password {
            Some(bytes) => Some(
                std::str::from_utf8(bytes)
                    .map_err(|_| "Archive password is not valid UTF-8".to_string())?,
            ),
            None => None,
        };

        let file = fs::File::open(archive_path)
            .map_err(|error| format!("Failed to open rar archive: {}", error))?;

        let mut archive = match password_text {
            Some(text) => RarArchive::open_with_password(file, text),
            None => RarArchive::open(file),
        }
        .map_err(|error| map_rar_error(error))?;

        let mut options = ExtractOptions::default();
        options.verify = true;
        options.restore_owners = false;
        options.password = password_text.map(|text| text.to_string());

        // 条目清单先取全（借用 archive 的名字先复制成 owned，
        // 后面的解压要拿 &mut archive）。`member_info` 返回 None 的是
        // 服务记录之类的非文件条目 —— 直接跳过。
        let member_count = archive.member_names().len();
        let mut entries: Vec<(usize, String, bool)> = Vec::with_capacity(member_count);

        for index in 0..member_count {
            if let Some(info) = archive.member_info(index) {
                entries.push((index, info.name.clone(), info.is_directory));
            }
        }

        let entry_paths: Vec<(PathBuf, bool)> = entries
            .iter()
            .map(|(_, name, is_directory)| (PathBuf::from(name), *is_directory))
            .collect();

        for (path, _) in &entry_paths {
            if !is_safe_archive_relative_path(path) {
                return Err("rar archive contains unsafe path entry".to_string());
            }
        }

        let root_dir = shared_root_directory(entry_paths);
        let total_entries = entries.len().max(1) as u32;

        for (position, (archive_index, name, is_directory)) in entries.iter().enumerate() {
            if let Some(progress_sink) = sink {
                progress_sink.check_cancelled()?;
            }

            let entry_path = PathBuf::from(name);

            let relative_path = match &root_dir {
                Some(root) => entry_path
                    .strip_prefix(root)
                    .unwrap_or(&entry_path)
                    .to_path_buf(),
                None => entry_path.clone(),
            };

            if relative_path.as_os_str().is_empty() {
                continue;
            }

            let out_path = dest_dir.join(&relative_path);

            if !out_path.starts_with(dest_dir) {
                return Err("rar extraction blocked due to unsafe output path".to_string());
            }

            if *is_directory {
                if out_path.exists() {
                    let metadata = fs::symlink_metadata(&out_path)
                        .map_err(|error| format!("Failed to inspect output path: {}", error))?;

                    if !metadata.is_dir() {
                        return Err(ARCHIVE_ERROR_OUTPUT_ALREADY_EXISTS.to_string());
                    }
                } else {
                    fs::create_dir_all(&out_path)
                        .map_err(|error| format!("Failed to create directory: {}", error))?;
                }
            } else {
                if let Some(parent) = out_path.parent() {
                    if !parent.exists() {
                        fs::create_dir_all(parent)
                            .map_err(|error| format!("Failed to create parent directory: {}", error))?;
                    }
                }

                archive
                    .extract_member_to_file(*archive_index, &options, None, &out_path)
                    .map_err(|error| map_rar_error(error))?;
            }

            if let Some(progress_sink) = sink {
                let percent = ((position as u32 + 1) * 100 / total_entries).min(100);
                progress_sink.report(percent, name.clone());
            }
        }

        if let Some(progress_sink) = sink {
            progress_sink.report(100, String::new());
        }

        Ok(())
    }

    /// rar 的错误码映射：密码相关的要能触发前端的「密码错误，请重输」。
    fn map_rar_error(error: unrar_rs::RarError) -> String {
        use unrar_rs::RarError;

        match error {
            RarError::InvalidPassword
            | RarError::WrongPassword { .. }
            | RarError::EncryptedArchive
            | RarError::EncryptedMember { .. } => ARCHIVE_ERROR_WRONG_PASSWORD.to_string(),
            other => format!("Failed to extract rar archive: {}", other),
        }
    }
}

/// 检查压缩包：只认 zip 的那套「条目名编码 / 是否加密」在别的格式上没有意义。
///
/// 非 zip 格式这里返回「未加密、无编码问题」；真正要解的时候才会遇到密码。
pub fn check_non_zip_archive(_archive_path: &Path) -> Result<ArchiveCheckResult, String> {
    Ok(ArchiveCheckResult {
        encrypted: false,
        encoding_undetermined: false,
        detected_encoding: None,
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::fs;
    use std::io::Write;
    use std::path::PathBuf;

    fn temp_dir() -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "afm-formats-{}-{}",
            std::process::id(),
            archive_format_test_counter()
        ));

        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn archive_format_test_counter() -> u64 {
        use std::sync::atomic::{AtomicU64, Ordering};
        static COUNTER: AtomicU64 = AtomicU64::new(0);

        COUNTER.fetch_add(1, Ordering::Relaxed)
    }

    #[test]
    fn detects_archive_formats_by_extension() {
        let cases: Vec<(&str, ArchiveFormat)> = vec![
            ("a.zip", ArchiveFormat::Zip),
            ("a.tar", ArchiveFormat::Tar),
            ("a.tar.gz", ArchiveFormat::TarGz),
            ("a.tgz", ArchiveFormat::TarGz),
            ("a.tar.bz2", ArchiveFormat::TarBz2),
            ("a.tbz2", ArchiveFormat::TarBz2),
            ("a.tar.xz", ArchiveFormat::TarXz),
            ("a.txz", ArchiveFormat::TarXz),
            ("a.gz", ArchiveFormat::Gz),
            ("a.bz2", ArchiveFormat::Bz2),
            ("a.xz", ArchiveFormat::Xz),
            ("a.7z", ArchiveFormat::SevenZ),
            ("a.rar", ArchiveFormat::Rar),
            ("A.RAR", ArchiveFormat::Rar),
            ("a.7Z", ArchiveFormat::SevenZ),
        ];

        for (name, expected) in cases {
            let detected = ArchiveFormat::from_path(Path::new(name));

            assert_eq!(detected, Some(expected), "wrong format for {}", name);
        }

        assert_eq!(ArchiveFormat::from_path(Path::new("a.txt")), None);
    }

    #[test]
    fn extracts_plain_tar_into_destination() {
        let dir = temp_dir();
        let archive_path = dir.join("bundle.tar");

        {
            let file = fs::File::create(&archive_path).unwrap();
            let mut builder = tar::Builder::new(file);
            let payload = b"hello tar";

            let mut header = tar::Header::new_gnu();
            header.set_size(payload.len() as u64);
            header.set_mode(0o644);
            header.set_cksum();

            builder
                .append_data(&mut header, "nested/hello.txt", &payload[..])
                .unwrap();
            builder.finish().unwrap();
        }

        let dest = dir.join("out");
        extract_archive_to_directory_with_sink(&archive_path, &dest, None, None, None).unwrap();

        assert_eq!(
            fs::read(dest.join("nested").join("hello.txt")).unwrap(),
            b"hello tar"
        );

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn extracts_gzip_single_file_into_destination() {
        let dir = temp_dir();
        let archive_path = dir.join("note.txt.gz");

        {
            let file = fs::File::create(&archive_path).unwrap();
            let mut encoder = flate2::write::GzEncoder::new(file, flate2::Compression::default());
            encoder.write_all(b"plain text").unwrap();
            encoder.finish().unwrap();
        }

        let dest = dir.join("out");
        extract_archive_to_directory_with_sink(&archive_path, &dest, None, None, None).unwrap();

        assert_eq!(fs::read(dest.join("note.txt")).unwrap(), b"plain text");

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn extracts_tar_gz_into_destination() {
        let dir = temp_dir();
        let archive_path = dir.join("bundle.tar.gz");

        {
            let file = fs::File::create(&archive_path).unwrap();
            let encoder = flate2::write::GzEncoder::new(file, flate2::Compression::default());
            let mut builder = tar::Builder::new(encoder);
            let payload = b"compressed tar";

            let mut header = tar::Header::new_gnu();
            header.set_size(payload.len() as u64);
            header.set_mode(0o644);
            header.set_cksum();

            builder
                .append_data(&mut header, "deep/file.bin", &payload[..])
                .unwrap();
            builder.finish().unwrap();
        }

        let dest = dir.join("out");
        extract_archive_to_directory_with_sink(&archive_path, &dest, None, None, None).unwrap();

        assert_eq!(
            fs::read(dest.join("deep").join("file.bin")).unwrap(),
            b"compressed tar"
        );

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn rejects_archive_with_unsupported_extension() {
        let dir = temp_dir();
        let archive_path = dir.join("plain.txt");

        fs::write(&archive_path, b"not an archive").unwrap();

        let error = extract_archive_to_directory_with_sink(
            &archive_path,
            &dir.join("out"),
            None,
            None,
            None,
        )
        .unwrap_err();

        assert!(error.contains("Unsupported archive format"));

        let _ = fs::remove_dir_all(&dir);
    }

    // ---------------------------------------------------------------------
    // 7z / rar 的真档夹具
    //
    // 本机没有 rar 打包器（7-Zip 只能解不能建 rar），所以 rar 夹具是
    // **手工拼出来的 RAR5 二进制**：结构参照 unrar-rs 自己的测试构造器
    // （tests/integration.rs::build_stored_rar5_archive）。7z 夹具用
    // sevenz-rust2 自带的 writer 生成 —— 两条路都要是真档，不是假桩。
    // ---------------------------------------------------------------------

    /// 自造 7z 夹具（真 7z 文件）。
    pub(crate) fn build_7z_fixture(archive_path: &Path, entries: &[(&str, &[u8])]) {
        let mut writer = sevenz_rust2::ArchiveWriter::create(archive_path).unwrap();

        for (name, content) in entries {
            writer
                .push_archive_entry(sevenz_rust2::ArchiveEntry::new_file(name), Some(*content))
                .unwrap();
        }

        writer.finish().unwrap();
    }

    /// RAR5 的变长整数编码。
    fn encode_vint(mut value: u64) -> Vec<u8> {
        let mut result = Vec::new();

        loop {
            let mut byte = (value & 0x7F) as u8;
            value >>= 7;

            if value != 0 {
                byte |= 0x80;
            }

            result.push(byte);

            if value == 0 {
                break;
            }
        }

        result
    }

    /// CRC-32/ISO-HDLC（RAR 头与数据用的就是它）。
    fn crc32_ieee(bytes: &[u8]) -> u32 {
        let mut crc = 0xFFFF_FFFFu32;

        for &byte in bytes {
            crc ^= byte as u32;

            for _ in 0..8 {
                let mask = (crc & 1).wrapping_neg();
                crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
            }
        }

        !crc
    }

    /// RAR5 通用头：type + flags + type_body，外面套 CRC32 与头长度。
    fn build_rar5_header(header_type: u64, common_flags: u64, type_body: &[u8]) -> Vec<u8> {
        let mut body = Vec::new();
        body.extend_from_slice(&encode_vint(header_type));
        body.extend_from_slice(&encode_vint(common_flags));
        body.extend_from_slice(type_body);

        let header_size_bytes = encode_vint(body.len() as u64);

        let mut crc_input = Vec::with_capacity(header_size_bytes.len() + body.len());
        crc_input.extend_from_slice(&header_size_bytes);
        crc_input.extend_from_slice(&body);

        let mut result = Vec::new();
        result.extend_from_slice(&crc32_ieee(&crc_input).to_le_bytes());
        result.extend_from_slice(&header_size_bytes);
        result.extend_from_slice(&body);
        result
    }

    /// RAR5 文件头（type 2）：store 方法、不压缩、带 CRC32 校验。
    fn build_rar5_file_header(name: &str, content: &[u8]) -> Vec<u8> {
        let mut type_body = Vec::new();
        type_body.extend_from_slice(&encode_vint(0x0004)); // file_flags: CRC32_PRESENT
        type_body.extend_from_slice(&encode_vint(content.len() as u64)); // unpacked_size
        type_body.extend_from_slice(&encode_vint(0x20)); // attributes: archive 位
        type_body.extend_from_slice(&crc32_ieee(content).to_le_bytes());
        type_body.extend_from_slice(&encode_vint(0)); // compression info: version 0 / store
        type_body.extend_from_slice(&encode_vint(0)); // host_os: Windows
        type_body.extend_from_slice(&encode_vint(name.len() as u64));
        type_body.extend_from_slice(name.as_bytes());

        let mut body = Vec::new();
        body.extend_from_slice(&encode_vint(2)); // header type = File
        body.extend_from_slice(&encode_vint(0x0002)); // common flags: DATA_AREA present
        body.extend_from_slice(&encode_vint(content.len() as u64)); // data area size
        body.extend_from_slice(&type_body);

        let header_size_bytes = encode_vint(body.len() as u64);

        let mut crc_input = Vec::new();
        crc_input.extend_from_slice(&header_size_bytes);
        crc_input.extend_from_slice(&body);

        let mut result = Vec::new();
        result.extend_from_slice(&crc32_ieee(&crc_input).to_le_bytes());
        result.extend_from_slice(&header_size_bytes);
        result.extend_from_slice(&body);
        result
    }

    /// 自造 RAR5 夹具（真 RAR5 文件）：签名 + 主头 + 各文件头/数据 + 结束头。
    pub(crate) fn build_rar5_fixture(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let mut archive = Vec::new();

        // RAR5 签名
        archive.extend_from_slice(&[0x52, 0x61, 0x72, 0x21, 0x1A, 0x07, 0x01, 0x00]);
        // 主头（type 1）：archive_flags = 0
        archive.extend_from_slice(&build_rar5_header(1, 0, &encode_vint(0)));

        for (name, content) in entries {
            archive.extend_from_slice(&build_rar5_file_header(name, content));
            archive.extend_from_slice(content);
        }

        // 结束头（type 5）：end_flags = 0
        archive.extend_from_slice(&build_rar5_header(5, 0, &encode_vint(0)));

        archive
    }

    /// 自造传统 ZipCrypto 加密 zip 夹具（真 zip 文件）。
    pub(crate) fn build_zipcrypto_zip_fixture(
        archive_path: &Path,
        entries: &[(&str, &[u8])],
        password: &str,
    ) {
        use zip::unstable::write::FileOptionsExt;

        let mut writer = zip::ZipWriter::new(fs::File::create(archive_path).unwrap());
        let options = zip::write::SimpleFileOptions::default()
            .with_deprecated_encryption(password.as_bytes())
            .unwrap();

        for (name, content) in entries {
            writer.start_file(*name, options).unwrap();
            writer.write_all(content).unwrap();
        }

        writer.finish().unwrap();
    }

    /// 自造 AES 加密 7z 夹具（真 7z 文件）。
    ///
    /// `encrypt_header = true` 是「加密头」：没密码连目录都列不出来；
    /// `false` 是「加密条目」：头明文可列目录，读内容才要密码。
    pub(crate) fn build_7z_encrypted_fixture(
        archive_path: &Path,
        entries: &[(&str, &[u8])],
        password: &str,
        encrypt_header: bool,
    ) {
        use sevenz_rust2::encoder_options::{AesEncoderOptions, Lzma2Options};
        use sevenz_rust2::Password;

        let mut writer = sevenz_rust2::ArchiveWriter::create(archive_path).unwrap();
        writer.set_content_methods(vec![
            AesEncoderOptions::new(Password::new(password)).into(),
            Lzma2Options::default().into(),
        ]);
        writer.set_encrypt_header(encrypt_header);

        for (name, content) in entries {
            writer
                .push_archive_entry(sevenz_rust2::ArchiveEntry::new_file(name), Some(*content))
                .unwrap();
        }

        writer.finish().unwrap();
    }

    /// RAR5 文件加密 extra 记录（类型 0x01）的 body：version + enc_flags +
    /// kdf_count + salt + iv + check_data。`enc_flags` 只置 `0x0001`
    /// （password check），不置 `0x0002`（use hash MAC），CRC32 直接对明文算。
    fn build_rar5_encryption_extra(
        password: &str,
        salt: &[u8; 16],
        iv: &[u8; 16],
        kdf_count: u8,
    ) -> (Vec<u8>, [u8; 32]) {
        use sha2::{Digest, Sha256};

        let material = unrar_rs::derive_rar5_material(password, salt, kdf_count).unwrap();
        let key = material.key;
        let psw_check = material.psw_check;
        let check_digest = Sha256::digest(psw_check);

        let mut body = Vec::new();
        body.extend_from_slice(&encode_vint(0)); // version
        body.extend_from_slice(&encode_vint(0x0001)); // enc_flags: PSWCHECK
        body.push(kdf_count);
        body.extend_from_slice(salt);
        body.extend_from_slice(iv);
        body.extend_from_slice(&psw_check);
        body.extend_from_slice(&check_digest[..4]);

        let type_bytes = encode_vint(0x01); // FILE_ENCRYPTION
        let record_size = type_bytes.len() + body.len();

        let mut extra = Vec::new();
        extra.extend_from_slice(&encode_vint(record_size as u64));
        extra.extend_from_slice(&type_bytes);
        extra.extend_from_slice(&body);

        (extra, key)
    }

    /// RAR5 加密成员文件头（type 2）：EXTRA_AREA + DATA_AREA，密文数据区跟在头后。
    fn build_rar5_encrypted_file_header(
        name: &str,
        plaintext: &[u8],
        password: &str,
    ) -> (Vec<u8>, Vec<u8>) {
        assert_eq!(
            plaintext.len() % 16,
            0,
            "AES-CBC RAR5 fixture needs block-aligned plaintext"
        );

        let salt = [0x5Au8; 16];
        let iv = [0xC3u8; 16];
        let kdf_count = 8u8;

        let (extra, key) = build_rar5_encryption_extra(password, &salt, &iv, kdf_count);
        let ciphertext = unrar_rs::test_support::encrypt_aes256_cbc(&key, &iv, plaintext);

        let mut type_fields = Vec::new();
        type_fields.extend_from_slice(&encode_vint(0x0004)); // file_flags: CRC32_PRESENT
        type_fields.extend_from_slice(&encode_vint(plaintext.len() as u64)); // unpacked_size
        type_fields.extend_from_slice(&encode_vint(0x20)); // attributes: archive 位
        type_fields.extend_from_slice(&crc32_ieee(plaintext).to_le_bytes());
        type_fields.extend_from_slice(&encode_vint(0)); // compression info: store
        type_fields.extend_from_slice(&encode_vint(0)); // host_os: Windows
        type_fields.extend_from_slice(&encode_vint(name.len() as u64));
        type_fields.extend_from_slice(name.as_bytes());

        let mut body = Vec::new();
        body.extend_from_slice(&encode_vint(2)); // header type = File
        body.extend_from_slice(&encode_vint(0x0003)); // common flags: EXTRA_AREA | DATA_AREA
        body.extend_from_slice(&encode_vint(extra.len() as u64));
        body.extend_from_slice(&encode_vint(ciphertext.len() as u64));
        body.extend_from_slice(&type_fields);
        body.extend_from_slice(&extra);

        let header_size_bytes = encode_vint(body.len() as u64);

        let mut crc_input = Vec::new();
        crc_input.extend_from_slice(&header_size_bytes);
        crc_input.extend_from_slice(&body);

        let mut header = Vec::new();
        header.extend_from_slice(&crc32_ieee(&crc_input).to_le_bytes());
        header.extend_from_slice(&header_size_bytes);
        header.extend_from_slice(&body);

        (header, ciphertext)
    }

    /// 自造 RAR5 成员加密夹具（真 RAR5 文件：头明文可列目录，读成员要密码）。
    pub(crate) fn build_rar5_encrypted_fixture(
        entries: &[(&str, &[u8])],
        password: &str,
    ) -> Vec<u8> {
        let mut archive = Vec::new();

        // RAR5 签名
        archive.extend_from_slice(&[0x52, 0x61, 0x72, 0x21, 0x1A, 0x07, 0x01, 0x00]);
        // 主头（type 1）：archive_flags = 0
        archive.extend_from_slice(&build_rar5_header(1, 0, &encode_vint(0)));

        for (name, plaintext) in entries {
            let (header, ciphertext) = build_rar5_encrypted_file_header(name, plaintext, password);
            archive.extend_from_slice(&header);
            archive.extend_from_slice(&ciphertext);
        }

        // 结束头（type 5）：end_flags = 0
        archive.extend_from_slice(&build_rar5_header(5, 0, &encode_vint(0)));

        archive
    }

    /// 批次 202 真机验收夹具落盘：只有对应环境变量给了路径才写，正常单测运行是 no-op。
    ///
    /// 变量：`SFM_ZIPCRYPTO_FIXTURE_OUT` / `SFM_SEVENZ_HEADER_FIXTURE_OUT` /
    /// `SFM_SEVENZ_DATA_FIXTURE_OUT` / `SFM_RAR_ENCRYPTED_FIXTURE_OUT`，
    /// 密码统一由 `SFM_B202_FIXTURE_PASSWORD` 覆盖（默认 `fluxfile202`）。
    #[test]
    fn emit_b202_encrypted_fixtures_when_env_is_set() {
        let password = std::env::var("SFM_B202_FIXTURE_PASSWORD")
            .unwrap_or_else(|_| "fluxfile202".to_string());

        if let Some(out) = std::env::var_os("SFM_ZIPCRYPTO_FIXTURE_OUT") {
            let out_path = PathBuf::from(out);
            build_zipcrypto_zip_fixture(
                &out_path,
                &[
                    ("docs/readme.txt", b"zipcrypto readme 202\n"),
                    ("top.txt", b"zipcrypto top 202\n"),
                ],
                &password,
            );
            assert!(out_path.exists());
        }

        if let Some(out) = std::env::var_os("SFM_SEVENZ_HEADER_FIXTURE_OUT") {
            let out_path = PathBuf::from(out);
            build_7z_encrypted_fixture(
                &out_path,
                &[
                    ("docs/readme.txt", b"sevenz header readme 202\n"),
                    ("top.txt", b"sevenz header top 202\n"),
                ],
                &password,
                true,
            );
            assert!(out_path.exists());
        }

        if let Some(out) = std::env::var_os("SFM_SEVENZ_DATA_FIXTURE_OUT") {
            let out_path = PathBuf::from(out);
            build_7z_encrypted_fixture(
                &out_path,
                &[
                    ("docs/readme.txt", b"sevenz data readme 202\n"),
                    ("top.txt", b"sevenz data top 202\n"),
                ],
                &password,
                false,
            );
            assert!(out_path.exists());
        }

        if let Some(out) = std::env::var_os("SFM_RAR_ENCRYPTED_FIXTURE_OUT") {
            let out_path = PathBuf::from(out);
            let bytes = build_rar5_encrypted_fixture(
                &[
                    ("docs/readme.txt", b"rar5 encrypted readme 202 lines\n"),
                    ("top.txt", b"rar5 top 202 ok\n"),
                ],
                &password,
            );
            fs::write(&out_path, bytes).unwrap();
            assert!(out_path.exists());
        }
    }

    /// 把 RAR5 夹具写到盘上，给真机验收用（本机没装能写 rar 的工具）。
    ///
    /// 只在 `#[cfg(test)]` 下编译，不进产品二进制；触发方式：
    /// `SFM_RAR_FIXTURE_OUT=<路径> cargo test --lib emit_rar_fixture -- --ignored`
    #[test]
    #[ignore = "fixture emitter for the real machine acceptance"]
    fn emit_rar_fixture_for_acceptance() {
        let out = std::env::var("SFM_RAR_FIXTURE_OUT")
            .expect("SFM_RAR_FIXTURE_OUT must point at the target file");
        let bytes = build_rar5_fixture(&[
            ("docs/readme.txt", b"rar5 payload for the native shell\r\nsecond line\r\n"),
            ("root.txt", b"root\r\n"),
        ]);
        let len = bytes.len();
        std::fs::write(&out, bytes).expect("the fixture could not be written");
        println!("RAR_FIXTURE_WRITTEN {} bytes={}", out, len);
    }

    #[test]
    fn extracts_7z_into_destination() {
        let dir = temp_dir();
        let archive_path = dir.join("bundle.7z");

        build_7z_fixture(
            &archive_path,
            &[
                ("hello.txt", &b"sevenz payload"[..]),
                ("nested/deep.txt", &b"deep payload"[..]),
            ],
        );

        let dest = dir.join("out");
        extract_archive_to_directory_with_sink(&archive_path, &dest, None, None, None).unwrap();

        assert_eq!(
            fs::read(dest.join("hello.txt")).unwrap(),
            b"sevenz payload",
            "7z top-level file missing or wrong"
        );
        assert_eq!(
            fs::read(dest.join("nested").join("deep.txt")).unwrap(),
            b"deep payload",
            "7z nested file missing or wrong"
        );

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn extracts_rar_into_destination() {
        let dir = temp_dir();
        let archive_path = dir.join("bundle.rar");

        let bytes = build_rar5_fixture(&[
            ("hello.txt", &b"rar payload"[..]),
            ("nested/deep.txt", &b"deep payload"[..]),
        ]);

        fs::write(&archive_path, &bytes).unwrap();

        let dest = dir.join("out");
        extract_archive_to_directory_with_sink(&archive_path, &dest, None, None, None).unwrap();

        assert_eq!(
            fs::read(dest.join("hello.txt")).unwrap(),
            b"rar payload",
            "rar top-level file missing or wrong"
        );
        assert_eq!(
            fs::read(dest.join("nested").join("deep.txt")).unwrap(),
            b"deep payload",
            "rar nested file missing or wrong"
        );

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn rar_entry_with_unsafe_path_never_escapes_destination() {
        let dir = temp_dir();
        let archive_path = dir.join("evil.rar");

        let bytes = build_rar5_fixture(&[("../evil.txt", &b"pwn"[..])]);
        fs::write(&archive_path, &bytes).unwrap();

        let dest = dir.join("out");
        let result = extract_archive_to_directory_with_sink(&archive_path, &dest, None, None, None);

        // 两种合法结局：直接拒绝，或者被规范化后落在 dest 里。
        // 不可接受的是写到 dest 外面去。
        if let Err(message) = &result {
            assert!(
                message.contains("unsafe path"),
                "unexpected error: {}",
                message
            );
        }

        assert!(
            !dir.join("evil.txt").exists(),
            "rar entry escaped the destination directory"
        );

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn rejects_file_that_is_not_a_rar_archive() {
        let dir = temp_dir();
        let archive_path = dir.join("fake.rar");

        fs::write(&archive_path, b"not a rar archive at all").unwrap();

        let error = extract_archive_to_directory_with_sink(
            &archive_path,
            &dir.join("out"),
            None,
            None,
            None,
        )
        .unwrap_err();

        assert!(
            error.contains("RAR archive"),
            "unexpected error: {}",
            error
        );

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn extracts_renamed_zip_into_destination_by_magic_bytes() {
        use zip::write::SimpleFileOptions;
        use zip::ZipWriter;

        let dir = temp_dir();

        for file_name in ["renamed.bin", "noext"] {
            let archive_path = dir.join(file_name);
            {
                let mut writer = ZipWriter::new(fs::File::create(&archive_path).unwrap());
                writer
                    .start_file("nested/hello.txt", SimpleFileOptions::default())
                    .unwrap();
                writer.write_all(b"zip payload").unwrap();
                writer
                    .start_file("top.txt", SimpleFileOptions::default())
                    .unwrap();
                writer.write_all(b"top level").unwrap();
                writer.finish().unwrap();
            }

            let dest = dir.join(format!("out-{}", file_name));
            extract_archive_to_directory_with_sink(&archive_path, &dest, None, None, None).unwrap();
            assert_eq!(
                fs::read(dest.join("nested").join("hello.txt")).unwrap(),
                b"zip payload",
                "renamed zip {} should extract by magic bytes",
                file_name
            );
        }

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn extracts_gzip_wrapped_tar_named_tar_into_destination() {
        let dir = temp_dir();
        let archive_path = dir.join("disguised.tar");

        {
            let mut tar_bytes = Vec::new();
            {
                let mut builder = tar::Builder::new(&mut tar_bytes);
                let payload = b"gzip wrapped tar";
                let mut header = tar::Header::new_gnu();
                header.set_size(payload.len() as u64);
                header.set_mode(0o644);
                header.set_cksum();
                builder
                    .append_data(&mut header, "wrapped/inside.txt", &payload[..])
                    .unwrap();
                builder.finish().unwrap();
            }

            let mut encoder =
                flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
            encoder.write_all(&tar_bytes).unwrap();
            fs::write(&archive_path, encoder.finish().unwrap()).unwrap();
        }

        assert_eq!(
            ArchiveFormat::detect_from_path(&archive_path),
            Some(ArchiveFormat::TarGz)
        );

        let dest = dir.join("out");
        extract_archive_to_directory_with_sink(&archive_path, &dest, None, None, None).unwrap();
        assert_eq!(
            fs::read(dest.join("wrapped").join("inside.txt")).unwrap(),
            b"gzip wrapped tar"
        );

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn detect_archive_format_recognizes_renamed_zip_for_frontend() {
        use zip::write::SimpleFileOptions;
        use zip::ZipWriter;

        let dir = temp_dir();
        let archive_path = dir.join("renamed.bin");
        {
            let mut writer = ZipWriter::new(fs::File::create(&archive_path).unwrap());
            writer
                .start_file("inside.txt", SimpleFileOptions::default())
                .unwrap();
            writer.write_all(b"zip payload").unwrap();
            writer.finish().unwrap();
        }

        let info = detect_archive_format(archive_path.to_string_lossy().to_string())
            .unwrap()
            .expect("renamed zip should be detected");

        assert_eq!(info.format, "zip");
        assert!(info.browsable);
        assert!(info.extractable);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn detect_archive_format_skips_office_and_ebook_zip_containers() {
        use zip::write::SimpleFileOptions;
        use zip::ZipWriter;

        let dir = temp_dir();

        // 阳性对照：普通改名 zip 仍会被认出（见上一个测试）。
        // 阴性对照：pptx（OOXML 容器）不能被当成压缩包。
        let pptx_path = dir.join("slides.pptx");
        {
            let mut writer = ZipWriter::new(fs::File::create(&pptx_path).unwrap());
            writer
                .start_file("[Content_Types].xml", SimpleFileOptions::default())
                .unwrap();
            writer.write_all(b"<Types/>").unwrap();
            writer
                .start_file("ppt/presentation.xml", SimpleFileOptions::default())
                .unwrap();
            writer.write_all(b"<presentation/>").unwrap();
            writer.finish().unwrap();
        }
        assert!(detect_archive_format(pptx_path.to_string_lossy().to_string())
            .unwrap()
            .is_none());

        // 改名的 OOXML 文档同样不能被当成压缩包。
        let renamed_docx = dir.join("report.bin");
        {
            let mut writer = ZipWriter::new(fs::File::create(&renamed_docx).unwrap());
            writer
                .start_file("[Content_Types].xml", SimpleFileOptions::default())
                .unwrap();
            writer.write_all(b"<Types/>").unwrap();
            writer.finish().unwrap();
        }
        assert!(detect_archive_format(renamed_docx.to_string_lossy().to_string())
            .unwrap()
            .is_none());

        // ODF 演示文稿（mimetype 标记）也不能被当成压缩包。
        let odp_path = dir.join("slides.odp");
        {
            let mut writer = ZipWriter::new(fs::File::create(&odp_path).unwrap());
            writer
                .start_file("mimetype", SimpleFileOptions::default())
                .unwrap();
            writer
                .write_all(b"application/vnd.oasis.opendocument.presentation")
                .unwrap();
            writer.finish().unwrap();
        }
        assert!(detect_archive_format(odp_path.to_string_lossy().to_string())
            .unwrap()
            .is_none());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn detect_archive_format_returns_none_for_plain_text_and_directories() {
        let dir = temp_dir();
        let text_path = dir.join("notes.txt");
        fs::write(&text_path, b"just some plain text").unwrap();

        assert!(detect_archive_format(text_path.to_string_lossy().to_string())
            .unwrap()
            .is_none());

        // 目录即使名字像压缩包也不能被扩展名兜底命中。
        let directory_path = dir.join("folder.zip");
        fs::create_dir(&directory_path).unwrap();
        assert!(detect_archive_format(directory_path.to_string_lossy().to_string())
            .unwrap()
            .is_none());

        // 不存在的路径同样返回 None。
        let missing_path = dir.join("missing.zip");
        assert!(detect_archive_format(missing_path.to_string_lossy().to_string())
            .unwrap()
            .is_none());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn detect_archive_format_marks_single_file_compression_not_browsable() {
        let dir = temp_dir();
        let gz_path = dir.join("renamed-document.bin");

        {
            let file = fs::File::create(&gz_path).unwrap();
            let mut encoder = flate2::write::GzEncoder::new(file, flate2::Compression::default());
            encoder.write_all(b"single file compression").unwrap();
            encoder.finish().unwrap();
        }

        let info = detect_archive_format(gz_path.to_string_lossy().to_string())
            .unwrap()
            .expect("gzip stream should be detected");

        assert_eq!(info.format, "gz");
        assert!(!info.browsable);
        assert!(info.extractable);

        let _ = fs::remove_dir_all(&dir);
    }
}
