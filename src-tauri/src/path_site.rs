// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.

//! 路径「站点」判定：一条路径落在本地磁盘、远程空间，还是虚拟位置。
//!
//! 设计借鉴自 Arke 的 `site_of` / `off_disk` 思路（clean-room 重实现，
//! 不复制其 AGPL 源码；本项目许可见根目录 LICENSE）。目的是把散落各处的
//! `starts_with("sfm://")` / `starts_with("sfm://remote")` / `//wsl.localhost`
//! 判断收口到一处，避免某一处漏挡某个前缀。
//!
//! 五态（批次 90 新增归档）：
//! - [`PathSite::Remote`]：`sfm://remote`（及 `/...` 子路径），见
//!   [`crate::remote::path::REMOTE_SCHEME`]
//! - [`PathSite::Archive`]：`sfm://archive/<归档本机路径>::<内部路径>`（只读浏览）
//! - [`PathSite::Virtual`]：`sfm://locations`、`//wsl.localhost/...`、
//!   `//wsl$/...`（与前端 `src/utils/virtual-path-constants.ts` 保持一致）
//! - [`PathSite::ShellNamespace`]：Windows shell namespace 路径（`::{...}` / `shell:...`，
//!   批次 89 纳入；`dir_reader::is_shell_namespace_path` 与 `lib.rs` 的启动参数过滤
//!   都改为本站点判定的派生调用）
//! - [`PathSite::Local`]：其余一切（本地盘符、普通 UNC、空串等）
//!
//! 约定：空串按 `Local` 返回，调用方若需要区分「空路径」请先自行判空。
//!
//! 批次 88（P1-2 第二阶段）：本站点判定是**唯一权威**。`has_remote_scheme` 为
//! 本文件私有实现，[`crate::remote::is_remote_path`] 改为
//! `site_of(path) == PathSite::Remote` 的派生判定（不再自己拼前缀）。

use crate::archive::browse::ARCHIVE_SCHEME;
use crate::remote::REMOTE_SCHEME;

/// 一条路径所在的站点。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathSite {
    /// 本地文件系统（盘符路径或普通 UNC 共享）。
    Local,
    /// 远程空间：`sfm://remote/...`。
    Remote,
    /// 归档内部路径：`sfm://archive/<归档本机路径>::<内部路径>`（只读，批次 90）。
    Archive,
    /// 虚拟位置：`sfm://locations`、`//wsl.localhost`、`//wsl$`。
    Virtual,
    /// Windows shell namespace 路径：`::{...}`、`shell:...`（不透明路径，不是本地盘路径）。
    ShellNamespace,
}

/// 虚拟位置前缀（小写、正斜杠归一后比较）。
const VIRTUAL_PREFIXES: [&str; 3] = ["sfm://locations", "//wsl.localhost", "//wsl$"];

/// 前缀匹配：整段等于前缀，或前缀后紧跟 `/`（避免 `//wsl$foo` 误判）。
fn matches_prefix_with_boundary(normalized_lower: &str, prefix: &str) -> bool {
    if normalized_lower == prefix {
        return true;
    }

    match normalized_lower.strip_prefix(prefix) {
        Some(rest) => rest.starts_with('/'),
        None => false,
    }
}

/// `sfm://remote` 前缀判定：整段等于 scheme，或 scheme 后紧跟 `/`。
///
/// 与 `remote::path::is_remote_path` 旧实现逐字等价（大小写敏感、不做反斜杠归一）。
fn has_remote_scheme(path: &str) -> bool {
    path == REMOTE_SCHEME
        || path
            .strip_prefix(REMOTE_SCHEME)
            .is_some_and(|rest| rest.starts_with('/'))
}

/// `sfm://archive` 前缀判定：整段等于 scheme，或 scheme 后紧跟 `/`（大小写敏感，与 remote 一致）。
fn has_archive_scheme(path: &str) -> bool {
    path == ARCHIVE_SCHEME
        || path
            .strip_prefix(ARCHIVE_SCHEME)
            .is_some_and(|rest| rest.starts_with('/'))
}

/// Windows shell namespace 前缀：`::{...}`（字面量）或 `shell:...`（大小写不敏感）。
/// 与 `dir_reader::shell_namespace::is_shell_namespace_path` 旧实现逐字等价（先 trim）。
fn has_shell_namespace_prefix(trimmed: &str) -> bool {
    trimmed.starts_with("::{") || trimmed.to_ascii_lowercase().starts_with("shell:")
}

/// 判定一条路径属于哪个站点。
pub fn site_of(path: &str) -> PathSite {
    let trimmed = path.trim();

    if trimmed.is_empty() {
        return PathSite::Local;
    }

    if has_remote_scheme(trimmed) {
        return PathSite::Remote;
    }

    // FORK-MODIFICATION 2026-12-19（批次 90）：归档内部路径（只读浏览）。
    if has_archive_scheme(trimmed) {
        return PathSite::Archive;
    }

    if has_shell_namespace_prefix(trimmed) {
        return PathSite::ShellNamespace;
    }

    // 归一化：反斜杠转正斜杠、剥离尾部斜杠、转小写（仅用于前缀比较）。
    let normalized = trimmed.replace('\\', "/");
    let normalized_lower = normalized.trim_end_matches('/').to_ascii_lowercase();

    if VIRTUAL_PREFIXES
        .iter()
        .any(|prefix| matches_prefix_with_boundary(&normalized_lower, prefix))
    {
        return PathSite::Virtual;
    }

    PathSite::Local
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_drive_paths_are_local() {
        assert_eq!(site_of(r"C:\Users\demo"), PathSite::Local);
        assert_eq!(site_of("C:/Users/demo"), PathSite::Local);
        assert_eq!(site_of(r"  D:\data\file.txt  "), PathSite::Local);
    }

    #[test]
    fn plain_unc_paths_are_local() {
        assert_eq!(site_of(r"\\server\share\dir"), PathSite::Local);
        assert_eq!(site_of("//server/share/dir"), PathSite::Local);
    }

    #[test]
    fn remote_scheme_is_remote() {
        assert_eq!(site_of("sfm://remote"), PathSite::Remote);
        assert_eq!(site_of("sfm://remote/conn1/home/user"), PathSite::Remote);
        assert_eq!(site_of("  sfm://remote/conn1/  "), PathSite::Remote);
    }

    #[test]
    fn locations_virtual_path_is_virtual() {
        assert_eq!(site_of("sfm://locations"), PathSite::Virtual);
        assert_eq!(site_of("sfm://locations/"), PathSite::Virtual);
        assert_eq!(site_of("SFM://LOCATIONS/downloads"), PathSite::Virtual);
    }

    #[test]
    fn wsl_virtual_paths_are_virtual() {
        assert_eq!(site_of(r"\\wsl.localhost\Ubuntu\home"), PathSite::Virtual);
        assert_eq!(site_of("//wsl.localhost/Ubuntu/"), PathSite::Virtual);
        assert_eq!(site_of("//WSL.LOCALHOST"), PathSite::Virtual);
        assert_eq!(site_of(r"\\wsl$\Ubuntu"), PathSite::Virtual);
        assert_eq!(site_of("//wsl$/Ubuntu/"), PathSite::Virtual);
    }

    #[test]
    fn boundary_prevents_false_virtual_match() {
        assert_eq!(site_of("//wsl$backup/share"), PathSite::Local);
        assert_eq!(site_of("//wsl.localhost-backup/x"), PathSite::Local);
    }

    #[test]
    fn empty_path_is_local_by_convention() {
        assert_eq!(site_of(""), PathSite::Local);
        assert_eq!(site_of("   "), PathSite::Local);
    }

    #[test]
    fn remote_scheme_needs_a_slash_boundary() {
        assert_eq!(site_of("sfm://remote/"), PathSite::Remote);
        assert_eq!(site_of("sfm://remotex/conn-a"), PathSite::Local);
        assert_eq!(site_of("sfm://remote-backup"), PathSite::Local);
        // 远程前缀保持大小写敏感（与 REMOTE_SCHEME 契约一致）。
        assert_eq!(site_of("SFM://REMOTE/conn-a"), PathSite::Local);
    }

    #[test]
    fn shell_namespace_paths_are_shell_namespace() {
        assert_eq!(
            site_of("::{20D04FE0-3AEA-1069-A2D8-08002B30309D}"),
            PathSite::ShellNamespace
        );
        assert_eq!(
            site_of(r"::{20D04FE0-3AEA-1069-A2D8-08002B30309D}\D:\Phone"),
            PathSite::ShellNamespace
        );
        assert_eq!(site_of("shell:Programs"), PathSite::ShellNamespace);
        assert_eq!(site_of("SHELL:MyComputerFolder"), PathSite::ShellNamespace);
        assert_eq!(site_of("  shell:Downloads  "), PathSite::ShellNamespace);
        // 普通路径里含 shell: 字样不是 shell namespace。
        assert_eq!(site_of(r"C:\shell:folder"), PathSite::Local);
        assert_eq!(site_of("D:/::{not-a-prefix}"), PathSite::Local);
    }

    #[test]
    fn archive_paths_are_archive() {
        assert_eq!(site_of("sfm://archive"), PathSite::Archive);
        assert_eq!(
            site_of("sfm://archive/C:/Users/demo/a.zip::"),
            PathSite::Archive
        );
        assert_eq!(
            site_of("  sfm://archive/C:/Users/demo/a.zip::docs/readme  "),
            PathSite::Archive
        );
        // 边界：前缀后不是 `/` 的不算归档。
        assert_eq!(site_of("sfm://archivex/C:/a.zip::"), PathSite::Local);
        assert_eq!(site_of("sfm://archive-backup/C:/a.zip::"), PathSite::Local);
        assert_eq!(site_of("SFM://ARCHIVE/C:/a.zip::"), PathSite::Local);
    }

    #[test]
    fn derived_is_remote_path_agrees_with_site_of() {
        let paths = [
            "sfm://remote",
            "sfm://remote/conn-a",
            "sfm://remote/conn-a/pub/../x",
            "  sfm://remote/conn-a/  ",
            "sfm://locations",
            "sfm://locations/downloads",
            r"\\wsl.localhost\Ubuntu",
            "//wsl$/Ubuntu",
            "C:/Users",
            r"\\server\share",
            "//server/share",
            "",
            "sfm://remotex",
            "sfm://archive/C:/Users/demo/a.zip::",
            "sfm://archive/C:/Users/demo/a.zip::docs",
            "::{20D04FE0-3AEA-1069-A2D8-08002B30309D}",
            "shell:Programs",
        ];

        for path in paths {
            assert_eq!(
                crate::remote::is_remote_path(path),
                site_of(path) == PathSite::Remote,
                "is_remote_path 与 site_of 在 {path:?} 上不一致"
            );
        }
    }
}
