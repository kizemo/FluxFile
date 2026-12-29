// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

// FORK-MODIFICATION 2026-12-20（批次 102）：归档内条目「解压到…」。
//
// 归档浏览视图是只读的；用户选中归档内的文件 / 目录后，右键「解压到…」
// 把选中的条目解到用户挑选的本机目录。实现刻意保持「格式无关」：
//   · 目录靠 `collect_archive_descendants` 展开成文件清单；
//   · 每个文件靠 `read_archive_entry_bytes` 读字节后写出；
// 复用的是已经过真机验收的读写通道，因此 zip / tar / tar.gz / tar.bz2 /
// tar.xz / 7z / rar 七种可浏览格式同时生效。
// 代价是每个文件都重新打开一次归档（大归档会慢），与本仓库「先正确、
// 后续再优化」的口径一致，已在 handoff 的已知取舍里登记。

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use crate::utils::normalize_path;

use super::browse::{
    build_archive_path, collect_archive_descendants_with_password, parse_archive_path,
    read_archive_entry_bytes_with_password, stat_archive_entry_with_password,
};
use super::jobs::ProgressSink;

/// 展开目录选区时的深度上限（基本等于「不设限」）。
const MAX_DESCENDANT_DEPTH: u32 = 1024;
/// 展开目录选区时的条目数上限。
const MAX_DESCENDANT_ENTRIES: usize = 1_000_000;

/// 把归档内相对路径校验并转成安全的相对文件路径。
fn safe_relative_path(inner: &str) -> Result<PathBuf, String> {
    if inner.is_empty() {
        return Err("Empty archive entry path".to_string());
    }

    let mut relative = PathBuf::new();

    for segment in inner.replace('\\', "/").split('/') {
        if segment.is_empty() || segment == "." || segment == ".." {
            return Err(format!("Unsafe archive entry path: {}", inner));
        }
        if segment.contains(':') || segment.contains('\0') {
            return Err(format!("Unsafe archive entry path: {}", inner));
        }
        relative.push(segment);
    }

    Ok(relative)
}

/// 把选区展开成待解出的文件清单 `(归档内路径, 大小)`；目录会递归展开。
fn collect_selection_files(
    archive_path: &str,
    inner_paths: &[String],
    password: Option<&str>,
) -> Result<Vec<(String, u64)>, String> {
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut files: Vec<(String, u64)> = Vec::new();

    for raw in inner_paths {
        let built = build_archive_path(archive_path, raw);
        let parsed = parse_archive_path(&built)
            .ok_or_else(|| format!("Invalid archive path: {}", built))?;

        if parsed.inner_path.is_empty() {
            continue;
        }
        if !seen.insert(parsed.inner_path.clone()) {
            continue;
        }

        let stat = stat_archive_entry_with_password(&built, password)?;

        if stat.is_dir {
            let hits = collect_archive_descendants_with_password(
                &built,
                MAX_DESCENDANT_DEPTH,
                MAX_DESCENDANT_ENTRIES,
                password,
            )?;
            for hit in hits {
                if !hit.is_file {
                    continue;
                }
                let Some(hit_parsed) = parse_archive_path(&hit.path) else {
                    continue;
                };
                if seen.insert(hit_parsed.inner_path.clone()) {
                    files.push((hit_parsed.inner_path, hit.size));
                }
            }
        } else {
            files.push((parsed.inner_path, stat.size));
        }
    }

    Ok(files)
}

/// 把归档内选区解压到本机目录 `destination_dir`，返回写出的文件数。
pub fn extract_archive_selection_to_directory(
    archive_path: &str,
    inner_paths: &[String],
    destination_dir: &Path,
    sink: Option<&ProgressSink>,
) -> Result<usize, String> {
    extract_archive_selection_to_directory_with_password(
        archive_path,
        inner_paths,
        destination_dir,
        sink,
        None,
    )
}

/// Batch 201: `extract_archive_selection_to_directory` with the password of
/// an encrypted zip / 7z / rar archive.
pub fn extract_archive_selection_to_directory_with_password(
    archive_path: &str,
    inner_paths: &[String],
    destination_dir: &Path,
    sink: Option<&ProgressSink>,
    password: Option<&str>,
) -> Result<usize, String> {
    let archive = normalize_path(archive_path.trim())
        .trim_end_matches('/')
        .to_string();

    if !Path::new(&archive).is_file() {
        return Err(format!("Archive file not found: {}", archive));
    }

    let files = collect_selection_files(&archive, inner_paths, password)?;
    let total = files.len();

    fs::create_dir_all(destination_dir)
        .map_err(|error| format!("Failed to create destination: {}", error))?;

    for (index, (inner, _size)) in files.iter().enumerate() {
        if let Some(sink) = sink {
            sink.check_cancelled()?;
        }

        let relative = safe_relative_path(inner)?;
        let output_path = destination_dir.join(&relative);
        let entry_protocol_path = build_archive_path(&archive, inner);
        let data = read_archive_entry_bytes_with_password(&entry_protocol_path, None, password)?;

        if data.truncated {
            return Err(format!("Archive entry was truncated while reading: {}", inner));
        }

        if let Some(parent) = output_path.parent() {
            fs::create_dir_all(parent)
                .map_err(|error| format!("Failed to create folder: {}", error))?;
        }

        fs::write(&output_path, &data.bytes)
            .map_err(|error| format!("Failed to write '{}': {}", output_path.display(), error))?;

        if let Some(sink) = sink {
            let percent = (((index + 1) * 100) / total.max(1)) as u32;
            sink.report(percent.min(100), inner.clone());
        }
    }

    Ok(total)
}

/// Batch 196: what an extraction would write into the target folder.
///
/// The plan is computed **before** anything is written, so the shell can ask
/// the user whether the files that already exist may be overwritten.
#[derive(Clone, Debug, Default)]
pub struct ExtractionPlan {
    /// The inner paths of the files the extraction writes.
    pub files: Vec<String>,
    /// The inner paths whose target file already exists in the destination.
    pub collisions: Vec<String>,
}

/// Batch 196: the files of a whole archive as inner paths (relative to the
/// archive root). The listing is format independent: it goes through the same
/// reader as the archive browser, so zip / tar / 7z / rar all work.
pub fn archive_file_inner_paths(archive_path: &str) -> Result<Vec<String>, String> {
    archive_file_inner_paths_with_password(archive_path, None)
}

/// Batch 201: `archive_file_inner_paths` with the password of an encrypted
/// header archive (7z / rar).
pub fn archive_file_inner_paths_with_password(
    archive_path: &str,
    password: Option<&str>,
) -> Result<Vec<String>, String> {
    let archive = normalize_path(archive_path.trim())
        .trim_end_matches('/')
        .to_string();

    if !Path::new(&archive).is_file() {
        return Err(format!("Archive file not found: {}", archive));
    }

    let hits = collect_archive_descendants_with_password(
        &archive,
        MAX_DESCENDANT_DEPTH,
        MAX_DESCENDANT_ENTRIES,
        password,
    )?;

    let mut files: Vec<String> = Vec::new();
    for hit in hits {
        if !hit.is_file {
            continue;
        }
        let Some(parsed) = parse_archive_path(&hit.path) else {
            continue;
        };
        if parsed.inner_path.is_empty() {
            continue;
        }
        if !files.contains(&parsed.inner_path) {
            files.push(parsed.inner_path);
        }
    }
    files.sort();

    Ok(files)
}

/// Batch 196: works out which files an extraction would write and which of
/// them already exist in the target folder. Nothing is written here.
pub fn plan_archive_extraction(
    archive_path: &str,
    inner_paths: &[String],
    destination_dir: &Path,
) -> Result<ExtractionPlan, String> {
    plan_archive_extraction_with_password(archive_path, inner_paths, destination_dir, None)
}

/// Batch 201: `plan_archive_extraction` with the password of an encrypted
/// header archive (7z / rar).
pub fn plan_archive_extraction_with_password(
    archive_path: &str,
    inner_paths: &[String],
    destination_dir: &Path,
    password: Option<&str>,
) -> Result<ExtractionPlan, String> {
    let files = collect_selection_files(archive_path, inner_paths, password)?;
    let mut plan = ExtractionPlan::default();

    for (inner, _size) in files {
        let relative = safe_relative_path(&inner)?;
        let target = destination_dir.join(&relative);
        if target.exists() {
            plan.collisions.push(inner.clone());
        }
        plan.files.push(inner);
    }

    Ok(plan)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use zip::write::SimpleFileOptions;
    use zip::ZipWriter;

    fn build_fixture_zip(dir: &tempfile::TempDir) -> String {
        let zip_path = dir.path().join("selection.zip");
        let mut writer = ZipWriter::new(fs::File::create(&zip_path).unwrap());
        let options = SimpleFileOptions::default();
        writer.add_directory("docs/", options).unwrap();
        writer.start_file("docs/readme.txt", options).unwrap();
        writer.write_all(b"hello").unwrap();
        writer.start_file("docs/inner/guide.txt", options).unwrap();
        writer.write_all(b"guide").unwrap();
        writer.start_file("root.txt", options).unwrap();
        writer.write_all(b"root").unwrap();
        writer.start_file("skip.txt", options).unwrap();
        writer.write_all(b"skip").unwrap();
        writer.finish().unwrap();
        zip_path.to_string_lossy().replace('\\', "/")
    }

    #[test]
    fn extracts_selected_file_and_directory_descendants_only() {
        let dir = tempfile::tempdir().unwrap();
        let zip_path = build_fixture_zip(&dir);
        let destination = dir.path().join("out");

        let count = extract_archive_selection_to_directory(
            &zip_path,
            &["docs".to_string(), "root.txt".to_string()],
            &destination,
            None,
        )
        .unwrap();

        assert_eq!(count, 3);
        assert_eq!(
            fs::read_to_string(destination.join("docs").join("readme.txt")).unwrap(),
            "hello"
        );
        assert_eq!(
            fs::read_to_string(destination.join("docs").join("inner").join("guide.txt")).unwrap(),
            "guide"
        );
        assert_eq!(
            fs::read_to_string(destination.join("root.txt")).unwrap(),
            "root"
        );
        assert!(!destination.join("skip.txt").exists());
    }

    #[test]
    fn rejects_unsafe_selection_segments() {
        assert!(safe_relative_path("../evil.txt").is_err());
        assert!(safe_relative_path("docs/../evil.txt").is_err());
        assert!(safe_relative_path("a:b.txt").is_err());
        assert!(safe_relative_path("").is_err());
        assert_eq!(
            safe_relative_path("docs/readme.txt").unwrap(),
            PathBuf::from("docs").join("readme.txt")
        );
    }

    // Batch 196: the plan tells the shell which files an extraction writes
    // and which of them would overwrite an existing file.

    #[test]
    fn lists_the_files_of_a_whole_archive() {
        let dir = tempfile::tempdir().unwrap();
        let zip_path = build_fixture_zip(&dir);

        let files = archive_file_inner_paths(&zip_path).unwrap();

        assert_eq!(
            files,
            vec![
                "docs/inner/guide.txt".to_string(),
                "docs/readme.txt".to_string(),
                "root.txt".to_string(),
                "skip.txt".to_string(),
            ]
        );
    }

    #[test]
    fn plans_the_files_and_the_collisions() {
        let dir = tempfile::tempdir().unwrap();
        let zip_path = build_fixture_zip(&dir);
        let destination = dir.path().join("out");

        let selection = vec!["docs".to_string(), "root.txt".to_string()];
        let plan = plan_archive_extraction(&zip_path, &selection, &destination).unwrap();
        assert_eq!(plan.files.len(), 3);
        assert!(plan.collisions.is_empty());

        extract_archive_selection_to_directory(&zip_path, &selection, &destination, None).unwrap();

        let plan = plan_archive_extraction(&zip_path, &selection, &destination).unwrap();
        assert_eq!(plan.files.len(), 3);
        assert_eq!(plan.collisions.len(), 3);
    }

    // Batch 203: extraction of the four encrypted archive kinds the password
    // chain covers. The right password writes the member files; a missing or
    // wrong password writes nothing and fails.

    fn assert_password_extraction(
        archive: &str,
        destination: &Path,
        expected: &[(&str, &[u8])],
    ) {
        let files = archive_file_inner_paths_with_password(archive, Some("fluxfile202"))
            .unwrap();
        let mut expected_names: Vec<String> = expected
            .iter()
            .map(|(name, _)| (*name).to_string())
            .collect();
        expected_names.sort();
        assert_eq!(files, expected_names);

        assert!(extract_archive_selection_to_directory_with_password(
            archive, &files, destination, None, None
        )
        .is_err());
        assert!(extract_archive_selection_to_directory_with_password(
            archive,
            &files,
            destination,
            None,
            Some("wrongpass")
        )
        .is_err());
        for (name, _) in expected {
            assert!(!destination.join(name).exists(), "written without password: {name}");
        }

        let count = extract_archive_selection_to_directory_with_password(
            archive,
            &files,
            destination,
            None,
            Some("fluxfile202"),
        )
        .unwrap();
        assert_eq!(count, expected.len());
        for (name, content) in expected {
            assert_eq!(fs::read(destination.join(name)).unwrap(), *content, "file: {name}");
        }

        let plan = plan_archive_extraction_with_password(
            archive,
            &files,
            destination,
            Some("fluxfile202"),
        )
        .unwrap();
        assert_eq!(plan.files, expected_names);
        assert_eq!(plan.collisions.len(), expected.len());
    }

    #[test]
    fn extracts_zipcrypto_archive_with_password() {
        let dir = tempfile::tempdir().unwrap();
        let archive_path = dir.path().join("zipcrypto.zip");
        let expected: &[(&str, &[u8])] = &[
            ("docs/readme.txt", b"zipcrypto readme 203\n"),
            ("top.txt", b"zipcrypto top 203\n"),
        ];
        crate::archive::formats::tests::build_zipcrypto_zip_fixture(
            &archive_path,
            &[("docs/readme.txt", expected[0].1), ("top.txt", expected[1].1)],
            "fluxfile202",
        );
        let archive = archive_path.to_string_lossy().replace('\\', "/");

        // Plaintext headers: the listing needs no password.
        assert_eq!(
            archive_file_inner_paths_with_password(&archive, None).unwrap(),
            vec!["docs/readme.txt".to_string(), "top.txt".to_string()]
        );

        assert_password_extraction(&archive, &dir.path().join("out"), expected);
    }

    #[test]
    fn extracts_sevenz_encrypted_header_archive_with_password() {
        let dir = tempfile::tempdir().unwrap();
        let archive_path = dir.path().join("header-locked.7z");
        let expected: &[(&str, &[u8])] = &[
            ("docs/readme.txt", b"sevenz header readme 203\n"),
            ("top.txt", b"sevenz header top 203\n"),
        ];
        crate::archive::formats::tests::build_7z_encrypted_fixture(
            &archive_path,
            &[("docs/readme.txt", expected[0].1), ("top.txt", expected[1].1)],
            "fluxfile202",
            true,
        );
        let archive = archive_path.to_string_lossy().replace('\\', "/");

        // Encrypted header: even the listing needs the password.
        assert!(archive_file_inner_paths_with_password(&archive, None).is_err());

        assert_password_extraction(&archive, &dir.path().join("out"), expected);
    }

    #[test]
    fn extracts_sevenz_encrypted_data_archive_with_password() {
        let dir = tempfile::tempdir().unwrap();
        let archive_path = dir.path().join("data-locked.7z");
        let expected: &[(&str, &[u8])] = &[
            ("docs/readme.txt", b"sevenz data readme 203\n"),
            ("top.txt", b"sevenz data top 203\n"),
        ];
        crate::archive::formats::tests::build_7z_encrypted_fixture(
            &archive_path,
            &[("docs/readme.txt", expected[0].1), ("top.txt", expected[1].1)],
            "fluxfile202",
            false,
        );
        let archive = archive_path.to_string_lossy().replace('\\', "/");

        assert_eq!(
            archive_file_inner_paths_with_password(&archive, None).unwrap(),
            vec!["docs/readme.txt".to_string(), "top.txt".to_string()]
        );

        assert_password_extraction(&archive, &dir.path().join("out"), expected);
    }

    #[test]
    fn extracts_rar5_encrypted_member_archive_with_password() {
        let dir = tempfile::tempdir().unwrap();
        let archive_path = dir.path().join("member-locked.rar");
        let expected: &[(&str, &[u8])] = &[
            ("docs/readme.txt", b"rar5 encrypted readme 203 lines\n"),
            ("top.txt", b"rar5 top 203 ok\n"),
        ];
        let bytes = crate::archive::formats::tests::build_rar5_encrypted_fixture(
            &[("docs/readme.txt", expected[0].1), ("top.txt", expected[1].1)],
            "fluxfile202",
        );
        fs::write(&archive_path, bytes).unwrap();
        let archive = archive_path.to_string_lossy().replace('\\', "/");

        assert_eq!(
            archive_file_inner_paths_with_password(&archive, None).unwrap(),
            vec!["docs/readme.txt".to_string(), "top.txt".to_string()]
        );

        assert_password_extraction(&archive, &dir.path().join("out"), expected);
    }
}
