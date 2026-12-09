// SPDX-License-Identifier: GPL-3.0-or-later
//! 旧品牌 → FluxFile 的个人资料迁移。
//!
//! 触发时机：Tauri `setup` 钩子内、`startup_storage_bootstrap::start_preload`
//! 之前 —— 前端读的是 `start_preload` 生成的存储快照，所以迁移必须排在它前面，
//! 否则迁移过来的资料进不了首屏。
//!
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
//!
//! # 复制排除清单（2026-12-09 评审后增补）
//!
//! - 目录 `EBWebView`：WebView2 用户数据目录，与旧品牌实例绑定，可能被运行中的
//!   旧进程占用，复制会损坏 profile；新品牌首次启动自动重建。
//! - 目录 `icon-probes`：图标探针缓存，新品牌启动时自动重建（`system_icons.rs`）。
//! - 文件 `*.log`：运行时日志，不是用户资料。
//!
//! `logs/batch-rename-history.json`（批量改名撤销历史）**要迁** —— 它是用户资料。
//!
//! # 目标占用判定（2026-12-09 评审后增补）
//!
//! 新品牌自己在启动早期就会在 Local 目录里造出 `icon-probes/` 与 `logs/`
//! （`system_icons.rs` / `startup_probe.rs`），它们不是用户资料。
//! 因此目标目录里只有「应用自造脚手架」时**不算占用**，迁移照常进行；
//! 否则 Local 半边在真机必然被「目标已非空」挡掉。
//!
//! # 部分失败与续传（2026-12-09 评审后增补；同日补硬杀续传）
//!
//! 复制开始前先**预写**「进行中」标记（`migrated: false` + `partial: true`）；
//! 逐文件复制走 `.migration-part` 临时名 + 原子 rename，标记本身也先写 tmp
//! 再 rename。因此无论复制中途失败还是进程被**硬杀**，目标目录都有可续传的
//! 标记，下次启动对同一配对**续传**（只补缺失文件，目标已存在的文件仍然不
//! 覆盖；part 残件会被重拷并由 rename 消费）。预写标记本身失败则立即中止，
//! 一个文件都不复制。标记按**配对**写，不写全局聚合结果 —— legacy 原目录与
//! 安装器备份可能指向同一个目标目录，聚合结果会让续传判断失真。

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

/// 迁移标记文件名（固定）。标记落在**目标目录**里。
pub const MIGRATION_MARKER_FILE: &str = "migration-v1.json";

/// 逐文件复制的临时名后缀：先复制到 `<文件名>.migration-part`，再原子 rename
/// 成正式名。复制中途进程被硬杀时最多留下 part 残件，续传会重拷并由 rename
/// 消费掉它，绝不会留下半截的正式文件。
const MIGRATION_PART_SUFFIX: &str = ".migration-part";

/// 标记原子写的临时文件名（先写 tmp 再 rename 成 `migration-v1.json`）。
const MIGRATION_MARKER_TMP_FILE: &str = "migration-v1.json.tmp";

/// 复制时跳过的目录名（可重建缓存，见模块文档）。
const EXCLUDED_DIR_NAMES: &[&str] = &["EBWebView", "icon-probes"];

/// 一次迁移的结果。
#[derive(Debug, Default, Clone)]
pub struct MigrationOutcome {
    /// 是否真的执行了复制（所有配对都没有失败）。
    pub migrated: bool,
    /// 有配对复制了文件但**没做完**（存在失败项）⇒ 目标目录里留了可续传的标记。
    pub partial: bool,
    /// 实际使用的源目录。
    pub sources_used: Vec<PathBuf>,
    /// 实际写入的目标目录。
    pub targets: Vec<PathBuf>,
    /// 没迁移时的原因（`target-not-empty` / `no-legacy-source` / `already-migrated` /
    /// `nothing-to-migrate`）。
    pub skipped_reason: Option<&'static str>,
    /// 逐条失败原因。
    pub failures: Vec<String>,
    /// 复制成功的文件总数（汇总日志要能回答「到底复制了多少文件」）。
    pub copied_files: usize,
    /// 迁移成功的配对数。
    pub pairs_migrated: usize,
    /// 被跳过的配对数（`skipped_reason` 只是**原因**，不是计数）。
    pub pairs_skipped: usize,
    /// 被跳过的条目明细（可重建缓存目录、符号链接等不支持的文件类型）。
    ///
    /// 这些条目**不计入 `failures`**：它们不是「复制失败」，而是「本来就不复制」。
    /// 计入 failures 会让标记永远停在 `migrated: false` ⇒ 每次启动都重扫整棵源树。
    /// 但也**不许静默** ⇒ 写进标记的 `skipped` 字段，并出现在汇总日志里。
    pub skipped: Vec<String>,
}

/// 文件名是不是运行时日志（`.log`）。
fn is_log_file_name(name: &str) -> bool {
    name.to_ascii_lowercase().ends_with(".log")
}

/// 目录名是不是可重建缓存（复制时跳过，目标侧视为脚手架）。
///
/// 大小写不敏感：Windows 的文件系统本身大小写不敏感，旧目录里出现
/// `ebwebview/`（小写）时也必须排除，否则会连 WebView2 profile 一起复制。
fn is_excluded_dir_name(name: &str) -> bool {
    EXCLUDED_DIR_NAMES
        .iter()
        .any(|excluded| excluded.eq_ignore_ascii_case(name))
}

/// 目录里有没有至少一个条目。读不动（不存在 / 没权限）一律当「空」。
fn dir_has_entries(path: &Path) -> bool {
    fs::read_dir(path).map(|mut it| it.next().is_some()).unwrap_or(false)
}

/// 目录的**直接**子项是不是都没有用户资料（只有 `*.log` 文件，或空目录）。
///
/// 用来识别应用自造的脚手架目录（典型是 `logs/`，此时里面只有 `startup-probe.log`）。
fn dir_has_no_user_data(path: &Path) -> bool {
    let Ok(entries) = fs::read_dir(path) else {
        return false; // 读不动 → 保守当「有数据」
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        let Ok(kind) = entry.file_type() else {
            return false;
        };
        if kind.is_dir() || !is_log_file_name(&name) {
            return false;
        }
    }
    true
}

/// 目标目录里有没有「实质数据」（应用自造脚手架不算）。
fn target_is_occupied(path: &Path) -> bool {
    let Ok(entries) = fs::read_dir(path) else {
        return false; // 读不动 → 当空（与旧实现一致）
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        let Ok(kind) = entry.file_type() else {
            return true; // 拿不到类型 → 保守当占用
        };
        if kind.is_dir() {
            if is_excluded_dir_name(&name) {
                continue; // 可重建缓存目录
            }
            if dir_has_no_user_data(&entry.path()) {
                continue; // 应用自建的 logs/（只有 *.log）
            }
            return true;
        }
        if is_log_file_name(&name) {
            continue; // 运行时日志
        }
        if name.ends_with(MIGRATION_PART_SUFFIX) {
            continue; // 半截复制残件：续传会重拷并由 rename 消费，不算用户数据
        }
        if name == MIGRATION_MARKER_TMP_FILE {
            continue; // 标记原子写的临时文件，不算用户数据
        }
        return true;
    }
    false
}

/// 递归复制目录树。**不删除**源文件，目标已存在的文件不覆盖。
///
/// 返回实际复制的文件数。`budget` 是仅供测试使用的「复制预算」：`Some(n)` 时
/// 第 n+1 个文件会被记一条失败并跳过，用来确定性地制造「部分失败」场景；
/// 生产路径恒为 `None`。
///
/// `skipped` 记「本来就不复制」的条目（可重建缓存目录、符号链接等不支持的
/// 文件类型）。它们**不进 `failures`** —— 不是复制失败，计入 failures 会让
/// 标记永远停在 `migrated: false`，每次启动都重扫整棵源树；但也不许静默，
/// 所以要写进标记的 `skipped` 字段并出现在汇总日志里。
fn copy_tree(
    src: &Path,
    dst: &Path,
    failures: &mut Vec<String>,
    skipped: &mut Vec<String>,
    budget: &mut Option<usize>,
) -> usize {
    let entries = match fs::read_dir(src) {
        Ok(entries) => entries,
        Err(err) => {
            failures.push(format!("read_dir {}: {}", src.display(), err));
            return 0;
        }
    };
    let mut copied = 0usize;
    for entry in entries.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy().into_owned();
        let from = entry.path();
        let to = dst.join(&name);
        let kind = match entry.file_type() {
            Ok(kind) => kind,
            Err(err) => {
                failures.push(format!("file_type {}: {}", from.display(), err));
                continue;
            }
        };
        if kind.is_dir() {
            if is_excluded_dir_name(&name) {
                skipped.push(format!("excluded cache directory: {}", from.display()));
                continue; // 可重建缓存目录，不复制
            }
            if let Err(err) = fs::create_dir_all(&to) {
                failures.push(format!("create_dir {}: {}", to.display(), err));
                continue;
            }
            copied += copy_tree(&from, &to, failures, skipped, budget);
        } else if kind.is_file() {
            if is_log_file_name(&name) {
                // 运行时日志：有意排除，不逐条记账（数量可能很大，会把标记撑爆）。
                continue;
            }
            if to.exists() {
                continue; // 目标已存在 → 不覆盖用户新数据
            }
            if let Some(remaining) = budget.as_mut() {
                if *remaining == 0 {
                    failures.push(format!("copy budget exhausted at {}", from.display()));
                    continue;
                }
                *remaining -= 1;
            }
            // 逐文件原子化：先复制到 part 临时名，再 rename 成正式名。
            // 中途被硬杀时最多留下 part 残件；续传时 `to` 不存在 ⇒ 重拷并消费它。
            let part = dst.join(format!("{name}{MIGRATION_PART_SUFFIX}"));
            match fs::copy(&from, &part) {
                Ok(_) => match fs::rename(&part, &to) {
                    Ok(_) => copied += 1,
                    Err(err) => failures.push(format!(
                        "rename {} -> {}: {}",
                        part.display(),
                        to.display(),
                        err
                    )),
                },
                Err(err) => failures.push(format!(
                    "copy {} -> {}: {}",
                    from.display(),
                    part.display(),
                    err
                )),
            }
        } else {
            // 符号链接等特殊文件：不复制，但**必须记账**，不能静默吞掉。
            skipped.push(format!(
                "unsupported file type (symlink or special file): {}",
                from.display()
            ));
        }
    }
    copied
}

/// 迁移标记里的状态。
struct MarkerState {
    /// 标记里记录的「已经迁完」。
    migrated: bool,
}

/// 读目标目录里的迁移标记。读不到 / 解析失败 / 缺 `migrated` 字段 ⇒ `None`。
///
/// `None` 有两种含义，调用方靠 `marker_exists()` 区分：
/// - 文件不存在 ⇒ 从没迁过；
/// - 文件存在但**损坏** ⇒ 按「非续传」处理，绝不把旧数据合并进一个可能
///   已经有真实用户数据的目录（评审 Minor 6）。
fn read_marker(target: &Path) -> Option<MarkerState> {
    let raw = fs::read_to_string(target.join(MIGRATION_MARKER_FILE)).ok()?;
    let value: serde_json::Value = serde_json::from_str(&raw).ok()?;
    let migrated = value.get("migrated")?.as_bool()?;
    Some(MarkerState { migrated })
}

/// 每个配对一行日志：源 / 目标 / 结果 / 复制文件数 / 失败数 / 耗时。
fn log_pair(src: &Path, dst: &Path, outcome: &MigrationOutcome, copied: usize, started: Instant) {
    let result = if outcome.migrated {
        "migrated"
    } else if outcome.partial {
        "partial"
    } else if !outcome.failures.is_empty() {
        "failed"
    } else {
        outcome.skipped_reason.unwrap_or("unknown")
    };
    log::info!(
        "[migration] pair source='{}' target='{}' result={} files_copied={} failures={} elapsed_ms={}",
        src.display(),
        dst.display(),
        result,
        copied,
        outcome.failures.len(),
        started.elapsed().as_millis()
    );
}

/// 迁移一个 (源目录, 目标目录) 配对。
fn migrate_one(src: &Path, dst: &Path, budget: &mut Option<usize>) -> MigrationOutcome {
    let started = Instant::now();
    let mut outcome = MigrationOutcome::default();

    // 源不存在或为空 → 试下一个候选源（旧目录已被卸载器清空时改用安装器备份）
    if !src.exists() || !dir_has_entries(src) {
        outcome.skipped_reason = Some("no-legacy-source");
        outcome.pairs_skipped += 1;
        log_pair(src, dst, &outcome, 0, started);
        return outcome;
    }

    // 目标里已经有标记：
    // - `migrated: true`  ⇒ 已经迁完，不再重复迁移；
    // - `migrated: false` ⇒ 上次没做完 ⇒ 续传（只补缺失文件），
    //   且**不受**「目标已占用」阻挡；
    // - 标记存在但**损坏**（解析失败 / 缺 `migrated` 字段）⇒ 按「非续传」处理：
    //   绝不把旧数据合并进一个可能已经有真实用户数据的目录。
    let resume = if !marker_exists(dst) {
        false
    } else {
        match read_marker(dst) {
            Some(state) if state.migrated => {
                outcome.skipped_reason = Some("already-migrated");
                outcome.pairs_skipped += 1;
                log_pair(src, dst, &outcome, 0, started);
                return outcome;
            }
            Some(_) => true,
            None => {
                log::warn!(
                    "[migration] marker '{}' is unreadable; treating it as not migrated: target='{}'",
                    MIGRATION_MARKER_FILE,
                    dst.display()
                );
                false
            }
        }
    };

    // 目标已有实质数据 → 不覆盖用户新数据（续传时例外）
    if !resume && target_is_occupied(dst) {
        outcome.skipped_reason = Some("target-not-empty");
        outcome.pairs_skipped += 1;
        log_pair(src, dst, &outcome, 0, started);
        return outcome;
    }

    if let Err(err) = fs::create_dir_all(dst) {
        outcome.failures.push(format!("create_dir {}: {}", dst.display(), err));
        log_pair(src, dst, &outcome, 0, started);
        return outcome;
    }

    // 复制开始前先预写「进行中」标记：进程在复制中途被硬杀时，下次启动
    // 能凭它续传（否则无标记的半截目标会被「目标已占用」守卫永久挡掉）。
    // 预写本身失败则立即中止、一个文件都不复制 —— 没有标记就没有续传。
    if !resume {
        let in_progress = MigrationOutcome {
            partial: true,
            sources_used: vec![src.to_path_buf()],
            targets: vec![dst.to_path_buf()],
            ..MigrationOutcome::default()
        };
        if let Err(err) = write_marker(dst, &in_progress) {
            outcome.failures.push(format!("write_marker(pre) {}: {}", dst.display(), err));
            outcome.sources_used.push(src.to_path_buf());
            outcome.targets.push(dst.to_path_buf());
            log_pair(src, dst, &outcome, 0, started);
            return outcome;
        }
    }

    let mut failures = Vec::new();
    let mut skipped = Vec::new();
    let copied = copy_tree(src, dst, &mut failures, &mut skipped, budget);
    outcome.copied_files = copied;
    outcome.skipped = skipped;

    if !failures.is_empty() {
        // 部分失败：留一个可续传的标记，下次启动接着补缺失文件。
        outcome.partial = true;
        outcome.failures = failures;
        outcome.sources_used.push(src.to_path_buf());
        outcome.targets.push(dst.to_path_buf());
        if let Err(err) = write_marker(dst, &outcome) {
            outcome.failures.push(format!("write_marker {}: {}", dst.display(), err));
        }
        log_pair(src, dst, &outcome, copied, started);
        return outcome;
    }

    if copied == 0 {
        if resume {
            // 续传把剩余文件补完（或已无缺失）⇒ 写终态标记，不再永远停在
            // partial。copied_files 记本次运行数（累计数拿不到，可接受）。
            outcome.migrated = true;
            outcome.pairs_migrated += 1;
            outcome.sources_used.push(src.to_path_buf());
            outcome.targets.push(dst.to_path_buf());
            if let Err(err) = write_marker(dst, &outcome) {
                outcome.failures.push(format!("write_marker {}: {}", dst.display(), err));
            }
            log_pair(src, dst, &outcome, 0, started);
            return outcome;
        }
        // 源里只有可重建缓存 / 运行时日志，没有可迁的用户资料。
        // 撤掉预写标记，保持「无标记」终态（与备份兜底语义配对）。
        let _ = fs::remove_file(dst.join(MIGRATION_MARKER_FILE));
        outcome.skipped_reason = Some("nothing-to-migrate");
        outcome.pairs_skipped += 1;
        log_pair(src, dst, &outcome, 0, started);
        return outcome;
    }

    outcome.migrated = true;
    outcome.pairs_migrated += 1;
    outcome.sources_used.push(src.to_path_buf());
    outcome.targets.push(dst.to_path_buf());
    if let Err(err) = write_marker(dst, &outcome) {
        outcome.failures.push(format!("write_marker {}: {}", dst.display(), err));
    }
    log_pair(src, dst, &outcome, copied, started);
    outcome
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
/// - 源不存在或为空 → 试下一个候选源（例如旧目录已被旧卸载器清空，改用安装器备份）；
/// - 目标已有实质数据 → 不覆盖用户新数据，跳过（`target-not-empty`）；
/// - 目标已有可续传标记（上次没做完，含硬杀残局）→ 续传，只补缺失文件；
/// - 目标已存在的单个文件也不覆盖；逐文件复制走 part 临时名 + 原子 rename；
/// - 复制前**预写**「进行中」标记；完成后写终态 `migration-v1.json` 标记，
///   **失败也会写**（`partial: true`），硬杀后下次启动也能续传。
pub fn migrate_legacy_data(pairs: &[(PathBuf, PathBuf)]) -> MigrationOutcome {
    migrate_legacy_data_with_budget(pairs, None)
}

/// 带「复制预算」的内部版本 —— 仅测试用它确定性地制造部分失败。
fn migrate_legacy_data_with_budget(
    pairs: &[(PathBuf, PathBuf)],
    budget: Option<usize>,
) -> MigrationOutcome {
    let mut aggregate = MigrationOutcome::default();
    let mut budget = budget;
    for (src, dst) in pairs {
        let outcome = migrate_one(src, dst, &mut budget);
        aggregate.migrated |= outcome.migrated;
        aggregate.partial |= outcome.partial;
        aggregate.sources_used.extend(outcome.sources_used);
        aggregate.targets.extend(outcome.targets);
        aggregate.failures.extend(outcome.failures);
        aggregate.skipped.extend(outcome.skipped);
        aggregate.copied_files += outcome.copied_files;
        aggregate.pairs_migrated += outcome.pairs_migrated;
        aggregate.pairs_skipped += outcome.pairs_skipped;
        if outcome.migrated || outcome.partial {
            aggregate.skipped_reason = None;
        } else if aggregate.skipped_reason.is_none() {
            aggregate.skipped_reason = outcome.skipped_reason;
        }
    }
    if !aggregate.migrated
        && !aggregate.partial
        && aggregate.failures.is_empty()
        && aggregate.skipped_reason.is_none()
    {
        aggregate.skipped_reason = Some("no-legacy-source");
    }
    aggregate
}

/// 把迁移结果写成标记文件（`migration-v1.json`）到目标目录里。
///
/// 用 `serde_json` 生成合法 JSON（不是拼字符串），字段：
/// `version` / `migrated` / `partial` / `sources` / `targets` / `skipped_reason` /
/// `failures` / `copied_files` / `pairs_migrated` / `pairs_skipped` / `skipped`。
pub fn write_marker(target: &Path, outcome: &MigrationOutcome) -> std::io::Result<()> {
    fs::create_dir_all(target)?;
    let body = serde_json::json!({
        "version": "v1",
        "migrated": outcome.migrated,
        "partial": outcome.partial,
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
        "copied_files": outcome.copied_files,
        "pairs_migrated": outcome.pairs_migrated,
        "pairs_skipped": outcome.pairs_skipped,
        "skipped": outcome.skipped,
    });
    let bytes = serde_json::to_vec(&body)
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::Other, error))?;
    // 原子写：先写 tmp 再 rename 成正式名，硬杀不会留下半截标记
    // （半截标记会被 read_marker 判「损坏」而失去续传能力）。
    let tmp = target.join(MIGRATION_MARKER_TMP_FILE);
    fs::write(&tmp, bytes)?;
    fs::rename(&tmp, target.join(MIGRATION_MARKER_FILE))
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

    fn write_file(p: &Path, rel: &str, body: &str) {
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

    /// 标记往返 —— 迁移成功后目标目录里有合法 JSON 标记。
    #[test]
    fn marker_round_trip_is_valid_json() {
        let legacy = tempdir().unwrap();
        let newdir = tempdir().unwrap();
        write_file(legacy.path(), "settings.json", "{\"theme\":\"dark\"}");

        let outcome = migrate_legacy_data(&[(legacy.path().to_path_buf(), newdir.path().to_path_buf())]);
        assert!(outcome.migrated);
        assert!(marker_exists(newdir.path()));

        let body = fs::read_to_string(newdir.path().join(MIGRATION_MARKER_FILE)).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&body).unwrap();
        assert_eq!(parsed["version"], "v1");
        assert_eq!(parsed["migrated"], serde_json::json!(true));
        assert_eq!(parsed["partial"], serde_json::json!(false));
        assert_eq!(parsed["sources"].as_array().unwrap().len(), 1);
        assert_eq!(parsed["targets"].as_array().unwrap().len(), 1);
        assert!(parsed["skipped_reason"].is_null());
        assert!(parsed["failures"].as_array().unwrap().is_empty());
        assert_eq!(parsed["copied_files"], serde_json::json!(1));
        assert_eq!(parsed["pairs_migrated"], serde_json::json!(1));
        assert_eq!(parsed["pairs_skipped"], serde_json::json!(0));
        assert!(parsed["skipped"].as_array().unwrap().is_empty());
    }

    /// 目标里只有应用自造脚手架（`icon-probes/`、`logs/` 里的 `*.log`）时不算占用。
    #[test]
    fn scaffold_only_target_is_not_occupied() {
        let legacy = tempdir().unwrap();
        let newdir = tempdir().unwrap();
        write_file(legacy.path(), "logs/batch-rename-history.json", "[]");
        write_file(newdir.path(), "icon-probes/probe.bin", "");
        write_file(newdir.path(), "logs/startup-probe.log", "boot");

        let outcome = migrate_legacy_data(&[(legacy.path().to_path_buf(), newdir.path().to_path_buf())]);

        assert!(outcome.migrated, "scaffold-only target must not block migration");
        assert!(newdir.path().join("logs/batch-rename-history.json").exists());
        assert_eq!(
            fs::read_to_string(newdir.path().join("logs/batch-rename-history.json")).unwrap(),
            "[]"
        );
    }

    /// 可重建缓存与运行时日志不复制，用户资料照常复制。
    #[test]
    fn excludes_rebuildable_caches_and_runtime_logs() {
        let legacy = tempdir().unwrap();
        let newdir = tempdir().unwrap();
        write_file(legacy.path(), "EBWebView/profile.dat", "webview");
        write_file(legacy.path(), "icon-probes/probe.bin", "probe");
        write_file(legacy.path(), "logs/Alpha File Manager.log", "runtime");
        write_file(legacy.path(), "logs/batch-rename-history.json", "[]");
        write_file(legacy.path(), "user-data/user-settings.json", "{}");

        let outcome = migrate_legacy_data(&[(legacy.path().to_path_buf(), newdir.path().to_path_buf())]);

        assert!(outcome.migrated);
        assert!(!newdir.path().join("EBWebView").exists());
        assert!(!newdir.path().join("icon-probes").exists());
        assert!(!newdir.path().join("logs/Alpha File Manager.log").exists());
        assert!(newdir.path().join("logs/batch-rename-history.json").exists());
        assert!(newdir.path().join("user-data/user-settings.json").exists());
    }

    /// 部分失败 → 目标目录留下可续传的标记（`migrated: false` / `partial: true`）。
    #[test]
    fn partial_failure_writes_resumable_marker() {
        let legacy = tempdir().unwrap();
        let newdir = tempdir().unwrap();
        write_file(legacy.path(), "a.txt", "a");
        write_file(legacy.path(), "b.txt", "b");

        // 复制预算 1：只允许复制 1 个文件，第 2 个文件被记成失败。
        let outcome = migrate_legacy_data_with_budget(
            &[(legacy.path().to_path_buf(), newdir.path().to_path_buf())],
            Some(1),
        );

        assert!(!outcome.migrated);
        assert!(outcome.partial);
        assert!(!outcome.failures.is_empty());
        assert!(marker_exists(newdir.path()));

        let body = fs::read_to_string(newdir.path().join(MIGRATION_MARKER_FILE)).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&body).unwrap();
        assert_eq!(parsed["migrated"], serde_json::json!(false));
        assert_eq!(parsed["partial"], serde_json::json!(true));
        assert!(!parsed["failures"].as_array().unwrap().is_empty());
    }

    /// 下次启动续传：只补缺失文件，补齐后标记翻成 `migrated: true`。
    #[test]
    fn resumes_after_partial_failure() {
        let legacy = tempdir().unwrap();
        let newdir = tempdir().unwrap();
        write_file(legacy.path(), "a.txt", "a");
        write_file(legacy.path(), "b.txt", "b");

        let first = migrate_legacy_data_with_budget(
            &[(legacy.path().to_path_buf(), newdir.path().to_path_buf())],
            Some(1),
        );
        assert!(first.partial);
        assert!(newdir.path().join("a.txt").exists());
        assert!(!newdir.path().join("b.txt").exists());

        let second = migrate_legacy_data(&[(legacy.path().to_path_buf(), newdir.path().to_path_buf())]);

        assert!(second.migrated);
        assert!(!second.partial);
        assert!(second.failures.is_empty());
        assert_eq!(fs::read_to_string(newdir.path().join("a.txt")).unwrap(), "a");
        assert_eq!(fs::read_to_string(newdir.path().join("b.txt")).unwrap(), "b");

        let body = fs::read_to_string(newdir.path().join(MIGRATION_MARKER_FILE)).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&body).unwrap();
        assert_eq!(parsed["migrated"], serde_json::json!(true));
        assert_eq!(parsed["partial"], serde_json::json!(false));
    }

    /// 备份兜底不能被上一次的部分失败堵死：legacy 失败后，backup 仍要接手。
    ///
    /// 判别力要点：**必须让 legacy 源不可用**（把它改名移走）。
    /// 否则 legacy 配对自己就能续传成功，断言在「backup 被完全堵死」的实现下
    /// 同样成立 —— 那是假绿（评审 Important 3）。
    #[test]
    fn backup_takes_over_after_partial_failure() {
        let root = tempdir().unwrap();
        let legacy = root.path().join("legacy");
        let backup = root.path().join("backup");
        fs::create_dir_all(&legacy).unwrap();
        fs::create_dir_all(&backup).unwrap();
        let newdir = tempdir().unwrap();
        write_file(&legacy, "a.txt", "a");
        write_file(&legacy, "b.txt", "b");
        write_file(&backup, "a.txt", "a");
        write_file(&backup, "b.txt", "b");

        let first = migrate_legacy_data_with_budget(
            &[(legacy.clone(), newdir.path().to_path_buf())],
            Some(1),
        );
        assert!(first.partial);
        assert!(
            !newdir.path().join("b.txt").exists(),
            "the copy budget must leave one file behind"
        );

        // legacy 原目录被旧卸载器清空（这里用改名模拟）⇒ 这一对没有源可用。
        fs::rename(&legacy, root.path().join("legacy-wiped")).unwrap();

        // 第二次：legacy 配对无源 ⇒ **必须**由 backup 配对接手补齐缺失文件。
        let second = migrate_legacy_data(&[
            (legacy.clone(), newdir.path().to_path_buf()),
            (backup.clone(), newdir.path().to_path_buf()),
        ]);

        assert!(second.migrated, "backup must take over the missing file");
        assert!(
            newdir.path().join("b.txt").exists(),
            "backup must supply the file the legacy source failed to copy"
        );
        assert_eq!(fs::read_to_string(newdir.path().join("b.txt")).unwrap(), "b");
    }

    /// 标记损坏 ⇒ 按「非续传」处理：绝不把旧数据合并进已有真实用户数据的目录。
    #[test]
    fn corrupted_marker_is_not_treated_as_resume() {
        let legacy = tempdir().unwrap();
        let newdir = tempdir().unwrap();
        write_file(legacy.path(), "old-from-legacy.json", "old");
        write_file(newdir.path(), "real-user-data.json", "new");
        // 标记存在但不是合法 JSON（写坏 / 手工改坏）。
        fs::write(newdir.path().join(MIGRATION_MARKER_FILE), "{not json").unwrap();

        let outcome = migrate_legacy_data(&[(legacy.path().to_path_buf(), newdir.path().to_path_buf())]);

        assert!(!outcome.migrated);
        assert_eq!(outcome.skipped_reason, Some("target-not-empty"));
        assert!(
            !newdir.path().join("old-from-legacy.json").exists(),
            "a corrupted marker must not turn into merging legacy data into real user data"
        );
        assert_eq!(
            fs::read_to_string(newdir.path().join("real-user-data.json")).unwrap(),
            "new"
        );
    }

    /// 目录名排除**大小写不敏感**：旧目录里是 `ebwebview/`（小写）时也必须排除，
    /// 否则会连 WebView2 profile（487 MB）一起复制。
    #[test]
    fn excluded_dir_names_are_case_insensitive() {
        let legacy = tempdir().unwrap();
        let newdir = tempdir().unwrap();
        write_file(legacy.path(), "ebwebview/profile.dat", "webview");
        write_file(legacy.path(), "user-data/user-settings.json", "{}");

        let outcome = migrate_legacy_data(&[(legacy.path().to_path_buf(), newdir.path().to_path_buf())]);

        assert!(outcome.migrated);
        assert!(
            !newdir.path().join("ebwebview").exists(),
            "cache directories must be excluded regardless of case"
        );
        assert!(newdir.path().join("user-data/user-settings.json").exists());
        assert!(
            !outcome.skipped.is_empty(),
            "skipped entries must stay visible in the outcome"
        );
    }

    /// 预写标记失败 ⇒ 必须在复制**之前**中止该配对（硬杀续传的前提：
    /// 任何复制发生前，目标目录里先有可续传标记；写不进标记就不许复制）。
    #[test]
    fn prewrite_marker_failure_aborts_before_copying() {
        let legacy = tempdir().unwrap();
        let newdir = tempdir().unwrap();
        write_file(legacy.path(), "user-data/user-settings.json", "{}");
        // 把标记路径占成目录 ⇒ write_marker 必然失败（rename 到目录上失败）。
        fs::create_dir_all(newdir.path().join(MIGRATION_MARKER_FILE)).unwrap();

        let outcome = migrate_legacy_data(&[(legacy.path().to_path_buf(), newdir.path().to_path_buf())]);

        assert!(!outcome.migrated);
        assert!(!outcome.failures.is_empty(), "pre-write marker failure must be recorded");
        assert!(
            !newdir.path().join("user-data/user-settings.json").exists(),
            "must abort before copying when the in-progress marker cannot be written"
        );
        assert!(
            !newdir.path().join("user-data").exists(),
            "no copy side effects may be left behind"
        );
    }

    /// 硬杀续传：上次复制被杀时留下半截 `*.migration-part`，
    /// 续传必须用「part 临时名 + rename」把它消费掉，目标文件完整、无残留。
    #[test]
    fn resumes_killed_copy_with_leftover_part_file() {
        let legacy = tempdir().unwrap();
        let newdir = tempdir().unwrap();
        write_file(legacy.path(), "a.txt", "a");
        write_file(legacy.path(), "b.txt", "b-longer-body");
        write_file(newdir.path(), "a.txt", "a");
        write_file(newdir.path(), "b.txt.migration-part", "b-lo");
        let in_progress = MigrationOutcome {
            partial: true,
            sources_used: vec![legacy.path().to_path_buf()],
            targets: vec![newdir.path().to_path_buf()],
            copied_files: 1,
            ..MigrationOutcome::default()
        };
        write_marker(newdir.path(), &in_progress).unwrap();

        let outcome = migrate_legacy_data(&[(legacy.path().to_path_buf(), newdir.path().to_path_buf())]);

        assert!(outcome.migrated);
        assert!(!outcome.partial);
        assert_eq!(fs::read_to_string(newdir.path().join("a.txt")).unwrap(), "a");
        assert_eq!(fs::read_to_string(newdir.path().join("b.txt")).unwrap(), "b-longer-body");
        assert!(
            !newdir.path().join("b.txt.migration-part").exists(),
            "leftover part file must be consumed by the atomic rename"
        );
        let body = fs::read_to_string(newdir.path().join(MIGRATION_MARKER_FILE)).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&body).unwrap();
        assert_eq!(parsed["migrated"], serde_json::json!(true));
        assert_eq!(parsed["partial"], serde_json::json!(false));
    }

    /// 续传时源里已无可补文件（copied == 0）⇒ 必须写终态 `migrated: true`，
    /// 不能把标记永远留在 partial（否则每次启动都重扫整棵源树）。
    #[test]
    fn resume_with_nothing_left_writes_final_marker() {
        let legacy = tempdir().unwrap();
        let newdir = tempdir().unwrap();
        write_file(legacy.path(), "a.txt", "a");
        write_file(newdir.path(), "a.txt", "a");
        let in_progress = MigrationOutcome { partial: true, ..MigrationOutcome::default() };
        write_marker(newdir.path(), &in_progress).unwrap();

        let outcome = migrate_legacy_data(&[(legacy.path().to_path_buf(), newdir.path().to_path_buf())]);

        assert!(outcome.migrated);
        let parsed: serde_json::Value = serde_json::from_str(
            &fs::read_to_string(newdir.path().join(MIGRATION_MARKER_FILE)).unwrap(),
        )
        .unwrap();
        assert_eq!(parsed["migrated"], serde_json::json!(true));
    }

    /// 保留性守卫：全新配对且源里只有可重建缓存/日志（nothing-to-migrate）时，
    /// 预写的 in-progress 标记必须被撤销，终态保持「无标记」。
    #[test]
    fn nothing_to_migrate_leaves_no_marker() {
        let legacy = tempdir().unwrap();
        let newdir = tempdir().unwrap();
        write_file(legacy.path(), "EBWebView/profile.dat", "webview");
        write_file(legacy.path(), "logs/runtime.log", "boot");

        let outcome = migrate_legacy_data(&[(legacy.path().to_path_buf(), newdir.path().to_path_buf())]);

        assert!(!outcome.migrated);
        assert_eq!(outcome.skipped_reason, Some("nothing-to-migrate"));
        assert!(!marker_exists(newdir.path()), "pre-written marker must be revoked");
    }
}
