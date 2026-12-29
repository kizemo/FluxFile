// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! Batch 204: rename and delete of entries inside an archive, written back
//! into the archive file itself.
//!
//! Batch 205: creating a new folder inside an archive uses the same rewrite
//! path (temporary file next to the archive, conflict and format checks).
//! The supported formats are the ones the browser page can list and rewrite
//! without a new dependency: zip, tar, tar.gz, tar.bz2 and tar.xz. Everything
//! else (7z, rar, single file compressed streams and encrypted zip archives)
//! is refused with a Chinese message and the archive is left untouched.
//!
//! The rewrite goes to a temporary file next to the archive and replaces the
//! archive only after the whole rewrite succeeded, so a failure leaves the
//! original file as it was.

use std::fs::{self, File, OpenOptions};
use std::io::{self, BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use super::browse::{decode_entry_name, split_inner_segments};
use super::encoding::detect_zip_entry_encoding;
use super::formats::ArchiveFormat;

/// The archive format cannot be rewritten by this module.
///
/// Batch 205: the format names are separated with ` / ` and the sentence ends
/// with a Chinese word on purpose. The Windows font fallback of the Slint
/// dialog drops full-width `、` and `）` when they sit between ASCII tokens,
/// so `zip、tar` and a trailing `）。` used to render as blank gaps.
pub const ARCHIVE_WRITE_UNSUPPORTED: &str =
    "暂不支持修改此格式的归档，仅支持 zip / tar / tar.gz / tar.bz2 / tar.xz 这几种格式。";
/// The archive carries encrypted entries; it is not rewritten.
pub const ARCHIVE_WRITE_ENCRYPTED: &str = "暂不支持修改已加密的归档。";
/// No entry of the archive matches the inner path.
pub const ARCHIVE_WRITE_ENTRY_MISSING: &str = "归档中不存在该条目。";
/// Another entry in the same folder already uses the new name.
pub const ARCHIVE_WRITE_NAME_CONFLICT: &str = "这个文件夹中已存在同名条目。";
/// The new name is empty.
pub const ARCHIVE_WRITE_NAME_EMPTY: &str = "名称不能为空。";
/// The new name is not a plain file name.
pub const ARCHIVE_WRITE_NAME_INVALID: &str =
    "名称不能包含 \\ / : * ? \" < > | 或控制字符，也不能以空格或点结尾。";
/// The archive file itself is gone.
pub const ARCHIVE_WRITE_ARCHIVE_MISSING: &str = "找不到这个归档文件。";
/// The inner path is empty or contains a `..` segment.
pub const ARCHIVE_WRITE_PATH_INVALID: &str = "这个归档条目的路径无效。";
/// A read or write error happened while rewriting the archive.
const ARCHIVE_WRITE_FAILED: &str = "写入归档失败，请检查文件权限或磁盘空间。";

/// What the rewrite does to the entry (and its children, for a folder).
enum EntryChange<'a> {
    Rename { parent: &'a [String], new_name: &'a str },
    Delete,
    /// Batch 205: add a folder entry under `parent`.
    CreateDirectory { parent: &'a [String], new_name: &'a str },
}

/// Batch 204: renames an entry inside the archive, writing the change back
/// into the archive file.
pub fn rename_archive_entry(
    archive_path: &Path,
    inner_path: &str,
    new_name: &str,
) -> Result<(), String> {
    let format = require_supported(archive_path)?;
    let target = normalize_inner_path(inner_path)?;
    validate_new_name(new_name)?;
    let trimmed = new_name.trim();
    if target.last().map(String::as_str) == Some(trimmed) {
        return Ok(());
    }
    let parent = target[..target.len() - 1].to_vec();
    let change = EntryChange::Rename {
        parent: &parent,
        new_name: trimmed,
    };
    if matches!(format, ArchiveFormat::Zip) {
        rewrite_zip(archive_path, &target, &change)
    }
    else {
        rewrite_tar(archive_path, format, &target, &change)
    }
}

/// Batch 204: deletes an entry (and the entries below it, for a folder) from
/// the archive, writing the change back into the archive file.
pub fn delete_archive_entry(archive_path: &Path, inner_path: &str) -> Result<(), String> {
    let format = require_supported(archive_path)?;
    let target = normalize_inner_path(inner_path)?;
    if matches!(format, ArchiveFormat::Zip) {
        rewrite_zip(archive_path, &target, &EntryChange::Delete)
    }
    else {
        rewrite_tar(archive_path, format, &target, &EntryChange::Delete)
    }
}

/// Batch 205: creates a new folder inside the archive, writing the change
/// back into the archive file. `parent_inner` is the folder the new entry is
/// created in; an empty string means the archive root.
pub fn create_directory_in_archive(
    archive_path: &Path,
    parent_inner: &str,
    new_name: &str,
) -> Result<(), String> {
    let format = require_supported(archive_path)?;
    let parent = normalize_parent_path(parent_inner)?;
    validate_new_name(new_name)?;
    let trimmed = new_name.trim();
    let mut target = parent.clone();
    target.push(trimmed.to_string());
    let change = EntryChange::CreateDirectory {
        parent: &parent,
        new_name: trimmed,
    };
    if matches!(format, ArchiveFormat::Zip) {
        rewrite_zip(archive_path, &target, &change)
    }
    else {
        rewrite_tar(archive_path, format, &target, &change)
    }
}

/// Only zip and the tar family can be rewritten; the archive file must exist.
fn require_supported(archive_path: &Path) -> Result<ArchiveFormat, String> {
    if !archive_path.is_file() {
        return Err(ARCHIVE_WRITE_ARCHIVE_MISSING.to_string());
    }
    let Some(format) = ArchiveFormat::detect_from_path(archive_path) else {
        return Err(ARCHIVE_WRITE_UNSUPPORTED.to_string());
    };
    match format {
        ArchiveFormat::Zip
        | ArchiveFormat::Tar
        | ArchiveFormat::TarGz
        | ArchiveFormat::TarBz2
        | ArchiveFormat::TarXz => Ok(format),
        _ => Err(ARCHIVE_WRITE_UNSUPPORTED.to_string()),
    }
}

/// The inner path must be a non-empty safe relative path.
fn normalize_inner_path(inner_path: &str) -> Result<Vec<String>, String> {
    let segments =
        split_inner_segments(inner_path).ok_or_else(|| ARCHIVE_WRITE_PATH_INVALID.to_string())?;
    if segments.is_empty() {
        return Err(ARCHIVE_WRITE_PATH_INVALID.to_string());
    }
    Ok(segments)
}

/// Batch 205: the folder a new entry is created in. Unlike an entry path it
/// may be empty (the archive root), but every segment must still be safe.
fn normalize_parent_path(parent_inner: &str) -> Result<Vec<String>, String> {
    split_inner_segments(parent_inner).ok_or_else(|| ARCHIVE_WRITE_PATH_INVALID.to_string())
}

/// A new leaf name must be one plain file name (no separators, no reserved
/// characters, no leading/trailing whitespace or trailing dot).
fn validate_new_name(new_name: &str) -> Result<(), String> {
    let name = new_name.trim();
    if name.is_empty() {
        return Err(ARCHIVE_WRITE_NAME_EMPTY.to_string());
    }
    if name != new_name
        || name == "."
        || name == ".."
        || name.ends_with('.')
        || name.ends_with(' ')
        || name.chars().any(|ch| {
            ch.is_control() || matches!(ch, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|')
        })
    {
        return Err(ARCHIVE_WRITE_NAME_INVALID.to_string());
    }
    Ok(())
}

/// Whether the entry segments sit at the target or below it.
fn is_within(segments: Option<&[String]>, target: &[String]) -> bool {
    let Some(segments) = segments else {
        return false;
    };
    segments.len() >= target.len() && segments[..target.len()] == target[..]
}

/// The segments an entry gets after the rename, or `None` when the entry is
/// not part of the renamed folder.
fn renamed_segments(
    segments: Option<&[String]>,
    target: &[String],
    parent: &[String],
    new_name: &str,
) -> Option<Vec<String>> {
    let segments = segments?;
    if !is_within(Some(segments), target) {
        return None;
    }
    let mut out = Vec::with_capacity(segments.len());
    out.extend(parent.iter().cloned());
    out.push(new_name.to_string());
    out.extend(segments[target.len()..].iter().cloned());
    Some(out)
}

/// At least one entry of the archive must be the target or sit below it.
fn ensure_target_exists(entries: &[Option<Vec<String>>], target: &[String]) -> Result<(), String> {
    if entries
        .iter()
        .any(|segments| is_within(segments.as_deref(), target))
    {
        Ok(())
    }
    else {
        Err(ARCHIVE_WRITE_ENTRY_MISSING.to_string())
    }
}

/// Another entry of the same folder already uses the new name (compared
/// without case, like the Windows file system does).
fn has_name_conflict(
    entries: &[Option<Vec<String>>],
    target: &[String],
    parent: &[String],
    new_name: &str,
) -> bool {
    let wanted = new_name.to_lowercase();
    entries.iter().any(|segments| {
        let Some(segments) = segments.as_deref() else {
            return false;
        };
        // The new name must sit in the same folder as the target. Entries
        // below the target are being renamed themselves, so they are skipped.
        if segments.len() <= parent.len() {
            return false;
        }
        if segments[..parent.len()] != parent[..] {
            return false;
        }
        if is_within(Some(segments), target) {
            return false;
        }
        // A folder may exist only as the prefix of its children (archives
        // written by `Compress-Archive` carry no directory header), so any
        // entry at this depth or below counts as a conflict.
        segments[parent.len()].to_lowercase() == wanted
    })
}

/// Batch 205: whether the folder `parent` already has an entry (a file or a
/// folder, even one stored only through its children) called `new_name`.
fn has_folder_conflict(
    entries: &[Option<Vec<String>>],
    parent: &[String],
    new_name: &str,
) -> bool {
    let wanted = new_name.to_lowercase();
    entries.iter().any(|segments| {
        let Some(segments) = segments.as_deref() else {
            return false;
        };
        segments.len() > parent.len()
            && segments[..parent.len()] == parent[..]
            && segments[parent.len()].to_lowercase() == wanted
    })
}

/// The temporary file of a rewrite: same folder as the archive, so the final
/// rename stays on the same volume and replaces the archive atomically.
fn temp_output_path(archive_path: &Path) -> PathBuf {
    let parent = archive_path.parent().unwrap_or_else(|| Path::new("."));
    let stem = archive_path
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_else(|| "archive".to_string());
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    parent.join(format!(
        ".{stem}.fluxfile-write-{}-{nanos}.tmp",
        std::process::id()
    ))
}

/// Logs the original error for diagnostics and hands back the message the
/// interface shows (Chinese only).
fn write_failed(context: &str, error: impl std::fmt::Display) -> String {
    eprintln!("[archive-write] {context}: {error}");
    ARCHIVE_WRITE_FAILED.to_string()
}

/// Renames or deletes entries in a zip archive. Every entry is copied raw
/// (compressed stream untouched) through `raw_copy_file_rename`.
fn rewrite_zip(
    archive_path: &Path,
    target: &[String],
    change: &EntryChange<'_>,
) -> Result<(), String> {
    let tmp = temp_output_path(archive_path);
    let result = (|| -> Result<(), String> {
        let file = File::open(archive_path).map_err(|error| write_failed("open zip", error))?;
        let mut archive =
            zip::ZipArchive::new(file).map_err(|error| write_failed("read zip", error))?;

        let mut raw_names: Vec<Vec<u8>> = Vec::with_capacity(archive.len());
        let mut is_dir_flags: Vec<bool> = Vec::with_capacity(archive.len());
        for index in 0..archive.len() {
            let entry = archive
                .by_index_raw(index)
                .map_err(|error| write_failed("read zip entry", error))?;
            if entry.encrypted() {
                return Err(ARCHIVE_WRITE_ENCRYPTED.to_string());
            }
            let raw = entry.name_raw().to_vec();
            let is_dir = entry.is_dir() || raw.ends_with(b"/") || raw.ends_with(b"\\");
            raw_names.push(raw);
            is_dir_flags.push(is_dir);
        }

        let non_utf8: Vec<Vec<u8>> = raw_names
            .iter()
            .filter(|raw| std::str::from_utf8(raw).is_err())
            .cloned()
            .collect();
        let detected = if non_utf8.is_empty() {
            None
        }
        else {
            detect_zip_entry_encoding(&non_utf8)
        };
        let names: Vec<String> = raw_names
            .iter()
            .map(|raw| {
                decode_entry_name(raw, detected.as_deref())
                    .unwrap_or_else(|| String::from_utf8_lossy(raw).into_owned())
            })
            .collect();
        let segments: Vec<Option<Vec<String>>> = names
            .iter()
            .map(|name| split_inner_segments(name))
            .collect();

        if !matches!(change, EntryChange::CreateDirectory { .. }) {
            ensure_target_exists(&segments, target)?;
        }
        match change {
            EntryChange::Rename { parent, new_name } => {
                if has_name_conflict(&segments, target, parent, new_name) {
                    return Err(ARCHIVE_WRITE_NAME_CONFLICT.to_string());
                }
            }
            EntryChange::CreateDirectory { parent, new_name } => {
                if has_folder_conflict(&segments, parent, new_name) {
                    return Err(ARCHIVE_WRITE_NAME_CONFLICT.to_string());
                }
            }
            EntryChange::Delete => {}
        }

        let out = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp)
            .map_err(|error| write_failed("create temp", error))?;
        let mut writer = zip::ZipWriter::new(out);

        for index in 0..names.len() {
            let entry_segments = segments[index].as_deref();
            let mapped: Option<String> = match change {
                EntryChange::Delete => {
                    if is_within(entry_segments, target) {
                        None
                    }
                    else {
                        Some(names[index].clone())
                    }
                }
                EntryChange::Rename { parent, new_name } => {
                    match renamed_segments(entry_segments, target, parent, new_name) {
                        Some(new_segments) => {
                            let mut joined = new_segments.join("/");
                            if is_dir_flags[index]
                                || names[index].ends_with('/')
                                || names[index].ends_with('\\')
                            {
                                joined.push('/');
                            }
                            Some(joined)
                        }
                        None => Some(names[index].clone()),
                    }
                }
                EntryChange::CreateDirectory { .. } => Some(names[index].clone()),
            };
            let Some(out_name) = mapped else {
                continue;
            };
            let entry = archive
                .by_index_raw(index)
                .map_err(|error| write_failed("read zip entry", error))?;
            writer
                .raw_copy_file_rename(entry, out_name)
                .map_err(|error| write_failed("write zip entry", error))?;
        }

        if let EntryChange::CreateDirectory { parent, new_name } = change {
            let mut segments: Vec<String> = parent.to_vec();
            segments.push(new_name.to_string());
            let dir_name = format!("{}/", segments.join("/"));
            writer
                .add_directory(dir_name, zip::write::SimpleFileOptions::default())
                .map_err(|error| write_failed("write zip directory", error))?;
        }

        let out = writer
            .finish()
            .map_err(|error| write_failed("finish zip", error))?;
        out.sync_all()
            .map_err(|error| write_failed("sync zip", error))?;
        Ok(())
    })();

    if let Err(error) = result {
        let _ = fs::remove_file(&tmp);
        return Err(error);
    }
    if let Err(error) = fs::rename(&tmp, archive_path) {
        let _ = fs::remove_file(&tmp);
        return Err(write_failed("replace archive", error));
    }
    Ok(())
}

/// The write side of a tar rewrite: plain or wrapped in its compressor.
enum TarSink {
    Plain(BufWriter<File>),
    Gz(flate2::write::GzEncoder<BufWriter<File>>),
    Bz2(bzip2::write::BzEncoder<BufWriter<File>>),
    Xz(xz2::write::XzEncoder<BufWriter<File>>),
}

impl TarSink {
    fn new(format: ArchiveFormat, file: File) -> io::Result<Self> {
        let writer = BufWriter::new(file);
        Ok(match format {
            ArchiveFormat::Tar => TarSink::Plain(writer),
            ArchiveFormat::TarGz => {
                TarSink::Gz(flate2::write::GzEncoder::new(writer, flate2::Compression::default()))
            }
            ArchiveFormat::TarBz2 => {
                TarSink::Bz2(bzip2::write::BzEncoder::new(writer, bzip2::Compression::default()))
            }
            ArchiveFormat::TarXz => TarSink::Xz(xz2::write::XzEncoder::new(writer, 6)),
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "unsupported tar sink",
                ));
            }
        })
    }

    fn finish(self) -> io::Result<()> {
        let mut writer = match self {
            TarSink::Plain(writer) => writer,
            TarSink::Gz(encoder) => encoder.finish()?,
            TarSink::Bz2(encoder) => encoder.finish()?,
            TarSink::Xz(encoder) => encoder.finish()?,
        };
        writer.flush()?;
        writer.get_ref().sync_all()?;
        Ok(())
    }
}

impl Write for TarSink {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        match self {
            TarSink::Plain(writer) => writer.write(buf),
            TarSink::Gz(encoder) => encoder.write(buf),
            TarSink::Bz2(encoder) => encoder.write(buf),
            TarSink::Xz(encoder) => encoder.write(buf),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        match self {
            TarSink::Plain(writer) => writer.flush(),
            TarSink::Gz(encoder) => encoder.flush(),
            TarSink::Bz2(encoder) => encoder.flush(),
            TarSink::Xz(encoder) => encoder.flush(),
        }
    }
}

/// Renames or deletes entries in a tar stream (plain or compressed). Every
/// header is cloned, so mode, mtime, owner and link fields survive the copy.
fn rewrite_tar(
    archive_path: &Path,
    format: ArchiveFormat,
    target: &[String],
    change: &EntryChange<'_>,
) -> Result<(), String> {
    let tmp = temp_output_path(archive_path);
    let result = (|| -> Result<(), String> {
        let file = File::open(archive_path).map_err(|error| write_failed("open tar", error))?;
        let reader: Box<dyn Read> = match format {
            ArchiveFormat::Tar => Box::new(file),
            ArchiveFormat::TarGz => Box::new(flate2::read::GzDecoder::new(file)),
            ArchiveFormat::TarBz2 => Box::new(bzip2::read::BzDecoder::new(file)),
            ArchiveFormat::TarXz => Box::new(xz2::read::XzDecoder::new(file)),
            _ => return Err(ARCHIVE_WRITE_UNSUPPORTED.to_string()),
        };
        let out = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp)
            .map_err(|error| write_failed("create temp", error))?;
        let sink = TarSink::new(format, out).map_err(|error| write_failed("open encoder", error))?;
        let mut builder = tar::Builder::new(sink);
        let mut tar_archive = tar::Archive::new(reader);
        let entries = tar_archive
            .entries()
            .map_err(|error| write_failed("read tar", error))?;
        let mut found = false;
        let mut all_segments: Vec<Option<Vec<String>>> = Vec::new();

        for entry in entries {
            let mut entry = entry.map_err(|error| write_failed("read tar entry", error))?;
            let mut header = entry.header().clone();
            let original_name = String::from_utf8_lossy(entry.path_bytes().as_ref()).into_owned();
            let kind = header.entry_type();
            let is_dir = kind.is_dir() || original_name.ends_with('/');
            let segments = split_inner_segments(&original_name);
            all_segments.push(segments.clone());

            let write_name: String = match change {
                EntryChange::CreateDirectory { .. } => original_name,
                EntryChange::Delete => {
                    if is_within(segments.as_deref(), target) {
                        found = true;
                        continue;
                    }
                    original_name
                }
                EntryChange::Rename { parent, new_name } => {
                    if is_within(segments.as_deref(), target) {
                        found = true;
                        let mut joined =
                            renamed_segments(segments.as_deref(), target, parent, new_name)
                                .unwrap_or_default()
                                .join("/");
                        if is_dir || original_name.ends_with('/') || original_name.ends_with('\\') {
                            joined.push('/');
                        }
                        joined
                    }
                    else {
                        original_name
                    }
                }
            };

            let link_target: Option<PathBuf> =
                if matches!(kind, tar::EntryType::Symlink | tar::EntryType::Link) {
                    entry
                        .link_name()
                        .ok()
                        .flatten()
                        .map(|path| path.into_owned())
                }
                else {
                    None
                };
            if let Some(link_target) = link_target {
                builder
                    .append_link(&mut header, write_name.as_str(), link_target.as_path())
                    .map_err(|error| write_failed("write tar link", error))?;
            }
            else {
                builder
                    .append_data(&mut header, write_name.as_str(), &mut entry)
                    .map_err(|error| write_failed("write tar entry", error))?;
            }
        }

        if !matches!(change, EntryChange::CreateDirectory { .. }) && !found {
            return Err(ARCHIVE_WRITE_ENTRY_MISSING.to_string());
        }
        match change {
            EntryChange::Rename { parent, new_name } => {
                if has_name_conflict(&all_segments, target, parent, new_name) {
                    return Err(ARCHIVE_WRITE_NAME_CONFLICT.to_string());
                }
            }
            EntryChange::CreateDirectory { parent, new_name } => {
                if has_folder_conflict(&all_segments, parent, new_name) {
                    return Err(ARCHIVE_WRITE_NAME_CONFLICT.to_string());
                }
                let mut segments: Vec<String> = parent.to_vec();
                segments.push(new_name.to_string());
                let dir_name = format!("{}/", segments.join("/"));
                let mut header = tar::Header::new_gnu();
                header.set_size(0);
                header.set_mode(0o755);
                header.set_entry_type(tar::EntryType::Directory);
                let now = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map(|duration| duration.as_secs())
                    .unwrap_or(0);
                header.set_mtime(now);
                builder
                    .append_data(&mut header, dir_name.as_str(), io::empty())
                    .map_err(|error| write_failed("write tar directory", error))?;
            }
            EntryChange::Delete => {}
        }
        let sink = builder
            .into_inner()
            .map_err(|error| write_failed("finish tar", error))?;
        sink.finish()
            .map_err(|error| write_failed("finish archive", error))?;
        Ok(())
    })();

    if let Err(error) = result {
        let _ = fs::remove_file(&tmp);
        return Err(error);
    }
    if let Err(error) = fs::rename(&tmp, archive_path) {
        let _ = fs::remove_file(&tmp);
        return Err(write_failed("replace archive", error));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write_zip_fixture(path: &Path) {
        let file = File::create(path).unwrap();
        let mut writer = zip::ZipWriter::new(file);
        let options = zip::write::SimpleFileOptions::default();
        writer.add_directory("docs/", options).unwrap();
        for (name, body) in [
            ("docs/readme.txt", "readme body"),
            ("docs/nested/inner.txt", "inner body"),
            ("top.txt", "top body"),
            ("中文名.txt", "cn body"),
        ] {
            writer.start_file(name, options).unwrap();
            writer.write_all(body.as_bytes()).unwrap();
        }
        writer.finish().unwrap();
    }

    fn read_zip_entries(path: &Path) -> Vec<(String, String)> {
        let file = File::open(path).unwrap();
        let mut archive = zip::ZipArchive::new(file).unwrap();
        let mut out = Vec::new();
        for index in 0..archive.len() {
            let mut entry = archive.by_index(index).unwrap();
            let name = entry.name().to_string();
            let mut body = String::new();
            entry.read_to_string(&mut body).unwrap();
            out.push((name, body));
        }
        out
    }

    fn build_tar_bytes() -> Vec<u8> {
        let mut builder = tar::Builder::new(Vec::new());
        let mut dir_header = tar::Header::new_gnu();
        dir_header.set_size(0);
        dir_header.set_mode(0o755);
        dir_header.set_entry_type(tar::EntryType::Directory);
        builder
            .append_data(&mut dir_header, "docs/", io::empty())
            .unwrap();
        for (name, body) in [
            ("docs/readme.txt", "readme body"),
            ("docs/nested/inner.txt", "inner body"),
            ("top.txt", "top body"),
            ("中文名.txt", "cn body"),
        ] {
            let mut header = tar::Header::new_gnu();
            header.set_size(body.len() as u64);
            header.set_mode(0o644);
            header.set_entry_type(tar::EntryType::Regular);
            builder
                .append_data(&mut header, name, body.as_bytes())
                .unwrap();
        }
        builder.into_inner().unwrap()
    }

    fn write_tar_fixture(path: &Path) {
        let bytes = build_tar_bytes();
        let name = path.file_name().unwrap().to_string_lossy().to_string();
        if name.ends_with(".tar.gz") {
            let mut encoder =
                flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
            encoder.write_all(&bytes).unwrap();
            fs::write(path, encoder.finish().unwrap()).unwrap();
        }
        else if name.ends_with(".tar.bz2") {
            let mut encoder =
                bzip2::write::BzEncoder::new(Vec::new(), bzip2::Compression::default());
            encoder.write_all(&bytes).unwrap();
            fs::write(path, encoder.finish().unwrap()).unwrap();
        }
        else if name.ends_with(".tar.xz") {
            let mut encoder = xz2::write::XzEncoder::new(Vec::new(), 6);
            encoder.write_all(&bytes).unwrap();
            fs::write(path, encoder.finish().unwrap()).unwrap();
        }
        else {
            fs::write(path, &bytes).unwrap();
        }
    }

    fn read_tar_entries(path: &Path) -> Vec<(String, String)> {
        let file = File::open(path).unwrap();
        let name = path.file_name().unwrap().to_string_lossy().to_string();
        let reader: Box<dyn Read> = if name.ends_with(".tar.gz") {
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
        let mut out = Vec::new();
        for entry in archive.entries().unwrap() {
            let mut entry = entry.unwrap();
            let entry_name = String::from_utf8_lossy(entry.path_bytes().as_ref()).into_owned();
            let mut body = String::new();
            entry.read_to_string(&mut body).unwrap();
            out.push((entry_name, body));
        }
        out
    }

    #[test]
    fn zip_rename_file_and_keep_other_entries() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("sample.zip");
        write_zip_fixture(&path);

        rename_archive_entry(&path, "docs/readme.txt", "renamed.txt").unwrap();

        let entries = read_zip_entries(&path);
        let names: Vec<&str> = entries.iter().map(|(name, _)| name.as_str()).collect();
        assert!(names.contains(&"docs/renamed.txt"), "names={names:?}");
        assert!(!names.contains(&"docs/readme.txt"));
        assert!(names.contains(&"docs/nested/inner.txt"));
        assert!(names.contains(&"top.txt"));
        assert!(names.contains(&"中文名.txt"));
        let body = entries
            .iter()
            .find(|(name, _)| name == "docs/renamed.txt")
            .unwrap()
            .1
            .as_str();
        assert_eq!(body, "readme body");
    }

    #[test]
    fn zip_rename_directory_moves_children() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("sample.zip");
        write_zip_fixture(&path);

        rename_archive_entry(&path, "docs", "手册").unwrap();

        let entries = read_zip_entries(&path);
        let names: Vec<&str> = entries.iter().map(|(name, _)| name.as_str()).collect();
        assert!(names.contains(&"手册/"), "names={names:?}");
        assert!(names.contains(&"手册/readme.txt"));
        assert!(names.contains(&"手册/nested/inner.txt"));
        assert!(!names.iter().any(|name| name.starts_with("docs/")));
        assert!(names.contains(&"top.txt"));
        assert!(names.contains(&"中文名.txt"));
        let body = entries
            .iter()
            .find(|(name, _)| name == "手册/nested/inner.txt")
            .unwrap()
            .1
            .as_str();
        assert_eq!(body, "inner body");
    }

    #[test]
    fn zip_delete_file_and_directory() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("sample.zip");
        write_zip_fixture(&path);

        delete_archive_entry(&path, "top.txt").unwrap();
        let entries = read_zip_entries(&path);
        let names: Vec<&str> = entries.iter().map(|(name, _)| name.as_str()).collect();
        assert!(!names.contains(&"top.txt"));
        assert!(names.contains(&"docs/readme.txt"));

        delete_archive_entry(&path, "docs").unwrap();
        let entries = read_zip_entries(&path);
        let names: Vec<&str> = entries.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(names, vec!["中文名.txt"]);
        assert_eq!(entries[0].1, "cn body");
    }

    #[test]
    fn zip_rejects_conflict_invalid_names_and_missing_entries() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("sample.zip");
        write_zip_fixture(&path);

        assert_eq!(
            rename_archive_entry(&path, "top.txt", "中文名.txt").unwrap_err(),
            ARCHIVE_WRITE_NAME_CONFLICT
        );
        assert_eq!(
            rename_archive_entry(&path, "top.txt", "docs").unwrap_err(),
            ARCHIVE_WRITE_NAME_CONFLICT
        );
        assert_eq!(
            rename_archive_entry(&path, "top.txt", "").unwrap_err(),
            ARCHIVE_WRITE_NAME_EMPTY
        );
        for bad in ["a/b", "..", "bad:name", "trailing.", " space"] {
            assert_eq!(
                rename_archive_entry(&path, "top.txt", bad).unwrap_err(),
                ARCHIVE_WRITE_NAME_INVALID,
                "bad={bad:?}"
            );
        }
        assert_eq!(
            rename_archive_entry(&path, "nope.txt", "other.txt").unwrap_err(),
            ARCHIVE_WRITE_ENTRY_MISSING
        );
        assert_eq!(
            delete_archive_entry(&path, "nope").unwrap_err(),
            ARCHIVE_WRITE_ENTRY_MISSING
        );
        assert_eq!(
            delete_archive_entry(&path, "../top.txt").unwrap_err(),
            ARCHIVE_WRITE_PATH_INVALID
        );
        assert_eq!(
            delete_archive_entry(&path, "").unwrap_err(),
            ARCHIVE_WRITE_PATH_INVALID
        );
        // Nothing above touched the archive.
        assert_eq!(read_zip_entries(&path).len(), 5);
    }

    #[test]
    fn zip_encrypted_archive_is_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("secret.zip");
        let file = File::create(&path).unwrap();
        let mut writer = zip::ZipWriter::new(file);
        let options = zip::write::SimpleFileOptions::default()
            .with_aes_encryption(zip::AesMode::Aes256, "secret");
        writer.start_file("secret.txt", options).unwrap();
        writer.write_all(b"hi").unwrap();
        writer.finish().unwrap();

        assert_eq!(
            delete_archive_entry(&path, "secret.txt").unwrap_err(),
            ARCHIVE_WRITE_ENCRYPTED
        );
        assert_eq!(
            rename_archive_entry(&path, "secret.txt", "plain.txt").unwrap_err(),
            ARCHIVE_WRITE_ENCRYPTED
        );
    }

    #[test]
    fn unsupported_formats_and_missing_archive_are_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let seven = dir.path().join("archive.7z");
        fs::write(&seven, b"not really a seven zip").unwrap();
        assert_eq!(
            delete_archive_entry(&seven, "a.txt").unwrap_err(),
            ARCHIVE_WRITE_UNSUPPORTED
        );

        let single = dir.path().join("single.gz");
        fs::write(&single, b"not a tar stream").unwrap();
        assert_eq!(
            rename_archive_entry(&single, "a.txt", "b.txt").unwrap_err(),
            ARCHIVE_WRITE_UNSUPPORTED
        );

        let missing = dir.path().join("missing.zip");
        assert_eq!(
            delete_archive_entry(&missing, "a.txt").unwrap_err(),
            ARCHIVE_WRITE_ARCHIVE_MISSING
        );
    }

    #[test]
    fn tar_formats_rename_delete_and_reject_conflicts() {
        for suffix in ["tar", "tar.gz", "tar.bz2", "tar.xz"] {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join(format!("sample.{suffix}"));
            write_tar_fixture(&path);

            rename_archive_entry(&path, "top.txt", "renamed.txt").unwrap();
            let entries = read_tar_entries(&path);
            let names: Vec<&str> = entries.iter().map(|(name, _)| name.as_str()).collect();
            assert!(names.contains(&"renamed.txt"), "suffix={suffix} names={names:?}");
            assert!(!names.contains(&"top.txt"), "suffix={suffix}");
            assert!(names.iter().any(|name| name.ends_with("中文名.txt")));
            let body = entries
                .iter()
                .find(|(name, _)| name == "renamed.txt")
                .unwrap()
                .1
                .as_str();
            assert_eq!(body, "top body", "suffix={suffix}");

            assert_eq!(
                rename_archive_entry(&path, "top.txt", "other.txt").unwrap_err(),
                ARCHIVE_WRITE_ENTRY_MISSING,
                "suffix={suffix}"
            );
            assert_eq!(
                rename_archive_entry(&path, "renamed.txt", "中文名.txt").unwrap_err(),
                ARCHIVE_WRITE_NAME_CONFLICT,
                "suffix={suffix}"
            );

            delete_archive_entry(&path, "docs").unwrap();
            let entries = read_tar_entries(&path);
            let names: Vec<&str> = entries.iter().map(|(name, _)| name.as_str()).collect();
            assert!(
                !names.iter().any(|name| name.starts_with("docs")),
                "suffix={suffix} names={names:?}"
            );
            assert!(names.contains(&"renamed.txt"), "suffix={suffix}");
            assert!(names.iter().any(|name| name.ends_with("中文名.txt")));
            let body = entries
                .iter()
                .find(|(name, _)| name == "renamed.txt")
                .unwrap()
                .1
                .as_str();
            assert_eq!(body, "top body", "suffix={suffix}");

            assert_eq!(
                delete_archive_entry(&path, "docs").unwrap_err(),
                ARCHIVE_WRITE_ENTRY_MISSING,
                "suffix={suffix}"
            );
        }
    }

    #[test]
    fn conflicts_cover_folders_stored_only_through_their_children() {
        let dir = tempfile::tempdir().unwrap();

        // zip written without a directory header, the shape `Compress-Archive`
        // and `ZipFile.CreateFromDirectory` produce on Windows.
        let zpath = dir.path().join("implicit.zip");
        {
            let file = File::create(&zpath).unwrap();
            let mut writer = zip::ZipWriter::new(file);
            let options = zip::write::SimpleFileOptions::default();
            for (name, body) in [("docs/readme.txt", "readme body"), ("top.txt", "top body")] {
                writer.start_file(name, options).unwrap();
                writer.write_all(body.as_bytes()).unwrap();
            }
            writer.finish().unwrap();
        }
        assert_eq!(
            rename_archive_entry(&zpath, "top.txt", "docs").unwrap_err(),
            ARCHIVE_WRITE_NAME_CONFLICT
        );
        assert_eq!(
            rename_archive_entry(&zpath, "top.txt", "DOCS").unwrap_err(),
            ARCHIVE_WRITE_NAME_CONFLICT
        );
        let entries = read_zip_entries(&zpath);
        let names: Vec<&str> = entries.iter().map(|(name, _)| name.as_str()).collect();
        assert!(names.contains(&"top.txt"), "names={names:?}");
        assert!(names.contains(&"docs/readme.txt"), "names={names:?}");

        // tar with the same shape: no directory entry for `docs`.
        let tpath = dir.path().join("implicit.tar");
        {
            let mut builder = tar::Builder::new(Vec::new());
            for (name, body) in [("docs/readme.txt", "readme body"), ("top.txt", "top body")] {
                let mut header = tar::Header::new_gnu();
                header.set_size(body.len() as u64);
                header.set_mode(0o644);
                header.set_entry_type(tar::EntryType::Regular);
                builder
                    .append_data(&mut header, name, body.as_bytes())
                    .unwrap();
            }
            fs::write(&tpath, builder.into_inner().unwrap()).unwrap();
        }
        assert_eq!(
            rename_archive_entry(&tpath, "top.txt", "docs").unwrap_err(),
            ARCHIVE_WRITE_NAME_CONFLICT
        );
        assert_eq!(
            rename_archive_entry(&tpath, "top.txt", "DOCS").unwrap_err(),
            ARCHIVE_WRITE_NAME_CONFLICT
        );
        let entries = read_tar_entries(&tpath);
        let names: Vec<&str> = entries.iter().map(|(name, _)| name.as_str()).collect();
        assert!(names.contains(&"top.txt"), "names={names:?}");
        assert!(names.contains(&"docs/readme.txt"), "names={names:?}");
    }

    #[test]
    fn zip_creates_directory_at_root_and_inside_folder() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("sample.zip");
        write_zip_fixture(&path);

        create_directory_in_archive(&path, "", "fresh").unwrap();
        create_directory_in_archive(&path, "docs", "子目录").unwrap();

        let entries = read_zip_entries(&path);
        let names: Vec<&str> = entries.iter().map(|(name, _)| name.as_str()).collect();
        assert!(names.contains(&"fresh/"), "names={names:?}");
        assert!(names.contains(&"docs/子目录/"), "names={names:?}");
        assert!(names.contains(&"top.txt"));
        assert!(names.contains(&"中文名.txt"));
        let body = entries
            .iter()
            .find(|(name, _)| name == "docs/readme.txt")
            .unwrap()
            .1
            .as_str();
        assert_eq!(body, "readme body");
    }

    #[test]
    fn zip_create_directory_rejects_conflicts_invalid_names_and_encryption() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("sample.zip");
        write_zip_fixture(&path);

        assert_eq!(
            create_directory_in_archive(&path, "", "top.txt").unwrap_err(),
            ARCHIVE_WRITE_NAME_CONFLICT
        );
        assert_eq!(
            create_directory_in_archive(&path, "", "docs").unwrap_err(),
            ARCHIVE_WRITE_NAME_CONFLICT
        );
        assert_eq!(
            create_directory_in_archive(&path, "docs", "README.TXT").unwrap_err(),
            ARCHIVE_WRITE_NAME_CONFLICT
        );
        assert_eq!(
            create_directory_in_archive(&path, "", "").unwrap_err(),
            ARCHIVE_WRITE_NAME_EMPTY
        );
        for bad in ["a/b", "..", "bad:name", "trailing.", " space"] {
            assert_eq!(
                create_directory_in_archive(&path, "", bad).unwrap_err(),
                ARCHIVE_WRITE_NAME_INVALID,
                "bad={bad:?}"
            );
        }
        assert_eq!(
            create_directory_in_archive(&path, "../docs", "fresh").unwrap_err(),
            ARCHIVE_WRITE_PATH_INVALID
        );
        // Nothing above touched the archive.
        assert_eq!(read_zip_entries(&path).len(), 5);

        // Implicit folder: stored only as the prefix of its children.
        let implicit = dir.path().join("implicit.zip");
        {
            let file = File::create(&implicit).unwrap();
            let mut writer = zip::ZipWriter::new(file);
            let options = zip::write::SimpleFileOptions::default();
            writer.start_file("docs/readme.txt", options).unwrap();
            writer.write_all(b"readme body").unwrap();
            writer.finish().unwrap();
        }
        assert_eq!(
            create_directory_in_archive(&implicit, "", "DOCS").unwrap_err(),
            ARCHIVE_WRITE_NAME_CONFLICT
        );

        let secret = dir.path().join("secret.zip");
        {
            let file = File::create(&secret).unwrap();
            let mut writer = zip::ZipWriter::new(file);
            let options = zip::write::SimpleFileOptions::default()
                .with_aes_encryption(zip::AesMode::Aes256, "secret");
            writer.start_file("secret.txt", options).unwrap();
            writer.write_all(b"hi").unwrap();
            writer.finish().unwrap();
        }
        assert_eq!(
            create_directory_in_archive(&secret, "", "fresh").unwrap_err(),
            ARCHIVE_WRITE_ENCRYPTED
        );
    }

    #[test]
    fn tar_formats_create_directory_and_reject_conflicts() {
        for suffix in ["tar", "tar.gz", "tar.bz2", "tar.xz"] {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join(format!("sample.{suffix}"));
            write_tar_fixture(&path);

            create_directory_in_archive(&path, "", "fresh").unwrap();
            create_directory_in_archive(&path, "docs", "子目录").unwrap();
            let entries = read_tar_entries(&path);
            let names: Vec<&str> = entries
                .iter()
                .map(|(name, _)| name.trim_end_matches('/'))
                .collect();
            assert!(names.contains(&"fresh"), "suffix={suffix} names={names:?}");
            assert!(
                names.contains(&"docs/子目录"),
                "suffix={suffix} names={names:?}"
            );
            assert!(names.contains(&"top.txt"), "suffix={suffix} names={names:?}");
            let body = entries
                .iter()
                .find(|(name, _)| name == "docs/readme.txt")
                .unwrap()
                .1
                .as_str();
            assert_eq!(body, "readme body", "suffix={suffix}");

            assert_eq!(
                create_directory_in_archive(&path, "", "docs").unwrap_err(),
                ARCHIVE_WRITE_NAME_CONFLICT,
                "suffix={suffix}"
            );
            assert_eq!(
                create_directory_in_archive(&path, "docs", "nested").unwrap_err(),
                ARCHIVE_WRITE_NAME_CONFLICT,
                "suffix={suffix}"
            );
            assert_eq!(
                create_directory_in_archive(&path, "docs", "a/b").unwrap_err(),
                ARCHIVE_WRITE_NAME_INVALID,
                "suffix={suffix}"
            );
        }
    }

    #[test]
    fn create_directory_rejects_unsupported_and_missing_archives() {
        let dir = tempfile::tempdir().unwrap();
        let seven = dir.path().join("archive.7z");
        fs::write(&seven, b"not really a seven zip").unwrap();
        assert_eq!(
            create_directory_in_archive(&seven, "", "fresh").unwrap_err(),
            ARCHIVE_WRITE_UNSUPPORTED
        );

        let single = dir.path().join("single.gz");
        fs::write(&single, b"not a tar stream").unwrap();
        assert_eq!(
            create_directory_in_archive(&single, "", "fresh").unwrap_err(),
            ARCHIVE_WRITE_UNSUPPORTED
        );

        let missing = dir.path().join("missing.zip");
        assert_eq!(
            create_directory_in_archive(&missing, "", "fresh").unwrap_err(),
            ARCHIVE_WRITE_ARCHIVE_MISSING
        );
    }
}
