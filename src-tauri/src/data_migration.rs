// SPDX-License-Identifier: GPL-3.0-or-later
//! 旧品牌 → FluxFile 的个人资料迁移。
//!
//! 触发时机：进程启动最早期（在任何读取 app_data_dir 的逻辑之前）。
//! 语义：**只复制，不删除**。旧目录原地保留，便于回退。
//!
//! 旧目录若已被旧卸载器清空，则用安装器（Task 6，NSIS）留在
//! `%TEMP%\FluxFileLegacyBackup` 的备份兜底。
//!
//! # 顺序契约（调用方按位置配对，改动即破坏跨 Task 契约）
//!
//! - [`legacy_data_dirs()`] 固定返回 **[Roaming, Local]**：
//!   先 `dirs::data_dir()`（`%APPDATA%`），后 `dirs::data_local_dir()`（`%LOCALAPPDATA%`）。
//! - [`backup_data_dirs()`] 固定返回 **[Roaming, Local]**：
//!   `%TEMP%\FluxFileLegacyBackup\Roaming`、`%TEMP%\FluxFileLegacyBackup\Local`。
//!   这个路径是**与 Task 6（NSIS 安装器）的跨 Task 契约**，安装器会写死它，不得改动。
//!
//! 本模块本身不认识「Roaming / Local」概念，只认「(源目录, 目标目录)」配对。

use std::fs;
use std::path::{Path, PathBuf};

/// 迁移标记文件名（固定）。标记落在**目标目录**里。
pub const MIGRATION_MARKER_FILE: &str = "migration-v1.json";

/// 一次迁移的结果。
#[derive(Debug, Default, Clone)]
pub struct MigrationOutcome {
    /// 是否真的执行了复制。
    pub migrated: bool,
    /// 实际使用的源目录。
    pub sources_used: Vec<PathBuf>,
    /// 实际写入的目标目录。
    pub targets: Vec<PathBuf>,
    /// 没迁移时的原因（`target-not-empty` / `no-legacy-source`）。
    pub skipped_reason: Option<&'static str>,
    /// 逐条失败原因。
    pub failures: Vec<String>,
}

/// 目录里有没有至少一个条目。读不动（不存在 / 没权限）一律当「空」。
fn dir_has_entries(path: &Path) -> bool {
    fs::read_dir(path).map(|mut it| it.next().is_some()).unwrap_or(false)
}

/// 递归复制目录树。**不删除**源文件，目标已存在的文件不覆盖。
fn copy_tree(src: &Path, dst: &Path, failures: &mut Vec<String>) {
    let entries = match fs::read_dir(src) {
        Ok(e) => e,
        Err(err) => {
            failures.push(format!("read_dir {}: {}", src.display(), err));
            return;
        }
    };
    for entry in entries.flatten() {
        let from = entry.path();
        let to = dst.join(entry.file_name());
        let kind = match entry.file_type() {
            Ok(k) => k,
            Err(err) => {
                failures.push(format!("file_type {}: {}", from.display(), err));
                continue;
            }
        };
        if kind.is_dir() {
            if let Err(err) = fs::create_dir_all(&to) {
                failures.push(format!("create_dir {}: {}", to.display(), err));
                continue;
            }
            copy_tree(&from, &to, failures);
        } else if kind.is_file() {
            if to.exists() {
                continue; // 目标已存在 → 不覆盖用户新数据
            }
            if let Err(err) = fs::copy(&from, &to) {
                failures.push(format!("copy {} -> {}: {}", from.display(), to.display(), err));
            }
        }
    }
}

/// 旧品牌的个人资料目录，顺序固定为 **[Roaming, Local]**。
///
/// 目录名取自 `legacy_paths::LEGACY_IDENTIFIER`（旧品牌的 Tauri identifier）。
pub fn legacy_data_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(roaming) = dirs::data_dir() {
        dirs.push(roaming.join(crate::legacy_paths::LEGACY_IDENTIFIER));
    }
    if let Some(local) = dirs::data_local_dir() {
        dirs.push(local.join(crate::legacy_paths::LEGACY_IDENTIFIER));
    }
    dirs
}

/// 安装器留下的备份目录，顺序固定为 **[Roaming, Local]**。
///
/// `%TEMP%\FluxFileLegacyBackup\{Roaming,Local}` —— **与 Task 6（NSIS）的跨 Task
/// 契约**，路径不得改动。
pub fn backup_data_dirs() -> Vec<PathBuf> {
    let base = std::env::temp_dir().join("FluxFileLegacyBackup");
    vec![base.join("Roaming"), base.join("Local")]
}

/// 按 (源目录, 目标目录) 配对做迁移。
///
/// 规则：
/// - 源不存在或为空 → 试下一个候选源（旧目录已被卸载器清空时改用安装器备份）；
/// - 目标已有内容 → 不覆盖用户新数据，跳过；
/// - 目标已存在的单个文件也不覆盖。
pub fn migrate_legacy_data(pairs: &[(PathBuf, PathBuf)]) -> MigrationOutcome {
    let mut outcome = MigrationOutcome::default();
    let mut migrated_any = false;
    for (src, dst) in pairs {
        // 源不存在或为空 → 试下一个候选源（例如旧目录已被旧卸载器清空，改用安装器备份）
        if !src.exists() || !dir_has_entries(src) {
            continue;
        }
        // 目标已有内容 → 不覆盖用户新数据
        if dst.exists() && dir_has_entries(dst) {
            if !migrated_any {
                outcome.skipped_reason = Some("target-not-empty");
            }
            continue;
        }
        if let Err(err) = fs::create_dir_all(dst) {
            outcome.failures.push(format!("create_dir {}: {}", dst.display(), err));
            continue;
        }
        let mut failures = Vec::new();
        copy_tree(src, dst, &mut failures);
        if failures.is_empty() {
            migrated_any = true;
            outcome.sources_used.push(src.clone());
            outcome.targets.push(dst.clone());
        } else {
            outcome.failures.extend(failures);
        }
    }
    if !migrated_any && outcome.failures.is_empty() && outcome.skipped_reason.is_none() {
        outcome.skipped_reason = Some("no-legacy-source");
    }
    outcome.migrated = migrated_any;
    outcome
}

/// 把迁移结果写成标记文件（`migration-v1.json`）到目标目录里。
///
/// 用 `serde_json` 生成合法 JSON（不是拼字符串），字段：
/// `version` / `migrated` / `sources` / `targets` / `skipped_reason` / `failures`。
pub fn write_marker(target: &Path, outcome: &MigrationOutcome) -> std::io::Result<()> {
    fs::create_dir_all(target)?;
    let body = serde_json::json!({
        "version": "v1",
        "migrated": outcome.migrated,
        "sources": outcome
            .sources_used
            .iter()
            .map(|path| path.to_string_lossy().into_owned())
            .collect::<Vec<String>>(),
        "targets": outcome
            .targets
            .iter()
            .map(|path| path.to_string_lossy().into_owned())
            .collect::<Vec<String>>(),
        "skipped_reason": outcome.skipped_reason,
        "failures": outcome.failures,
    });
    let bytes = serde_json::to_vec(&body)
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::Other, error))?;
    fs::write(target.join(MIGRATION_MARKER_FILE), bytes)
}

/// 目标目录里是否已经有 v1 迁移标记。
pub fn marker_exists(target: &Path) -> bool {
    target.join(MIGRATION_MARKER_FILE).exists()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    fn write_file(p: &std::path::Path, rel: &str, body: &str) {
        let f = p.join(rel);
        fs::create_dir_all(f.parent().unwrap()).unwrap();
        fs::write(&f, body).unwrap();
    }

    #[test]
    fn copies_legacy_tree_into_new_dir() {
        let legacy = tempdir().unwrap();
        let newdir = tempdir().unwrap();
        write_file(legacy.path(), "settings.json", "{\"theme\":\"dark\"}");
        write_file(legacy.path(), "user-data/index/0/a.bin", "x");

        let outcome = migrate_legacy_data(&[(legacy.path().to_path_buf(), newdir.path().to_path_buf())]);

        assert!(outcome.migrated);
        assert_eq!(fs::read_to_string(newdir.path().join("settings.json")).unwrap(), "{\"theme\":\"dark\"}");
        assert_eq!(fs::read_to_string(newdir.path().join("user-data/index/0/a.bin")).unwrap(), "x");
    }

    #[test]
    fn skips_when_target_already_populated() {
        let legacy = tempdir().unwrap();
        let newdir = tempdir().unwrap();
        write_file(legacy.path(), "settings.json", "old");
        write_file(newdir.path(), "settings.json", "new");

        let outcome = migrate_legacy_data(&[(legacy.path().to_path_buf(), newdir.path().to_path_buf())]);

        assert!(!outcome.migrated);
        assert_eq!(outcome.skipped_reason, Some("target-not-empty"));
        assert_eq!(fs::read_to_string(newdir.path().join("settings.json")).unwrap(), "new");
    }

    #[test]
    fn falls_back_to_backup_when_legacy_was_wiped() {
        let legacy = tempdir().unwrap();   // 旧目录还在，但已被旧卸载器清空
        let backup = tempdir().unwrap();
        let newdir = tempdir().unwrap();
        write_file(backup.path(), "settings.json", "from-backup");

        let outcome = migrate_legacy_data(&[
            (legacy.path().to_path_buf(), newdir.path().to_path_buf()),
            (backup.path().to_path_buf(), newdir.path().to_path_buf()),
        ]);

        assert!(outcome.migrated);
        assert_eq!(fs::read_to_string(newdir.path().join("settings.json")).unwrap(), "from-backup");
    }

    /// Task 5 追加：标记往返 —— 写完标记 `marker_exists` 为真，且标记本身是合法 JSON。
    #[test]
    fn marker_round_trip_is_valid_json() {
        let legacy = tempdir().unwrap();
        let newdir = tempdir().unwrap();
        write_file(legacy.path(), "settings.json", "{\"theme\":\"dark\"}");

        let outcome = migrate_legacy_data(&[(legacy.path().to_path_buf(), newdir.path().to_path_buf())]);
        assert!(outcome.migrated);
        assert!(!marker_exists(newdir.path()));

        write_marker(newdir.path(), &outcome).unwrap();
        assert!(marker_exists(newdir.path()));

        let body = fs::read_to_string(newdir.path().join(MIGRATION_MARKER_FILE)).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&body).unwrap();
        assert_eq!(parsed["version"], "v1");
        assert_eq!(parsed["migrated"], serde_json::json!(true));
        assert_eq!(parsed["sources"].as_array().unwrap().len(), 1);
        assert_eq!(parsed["targets"].as_array().unwrap().len(), 1);
        assert!(parsed["skipped_reason"].is_null());
        assert!(parsed["failures"].as_array().unwrap().is_empty());
    }
}
