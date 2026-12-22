// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! 路径「站点」判定：一条路径落在本地磁盘、远程空间、归档内部，还是虚拟位置。
//!
//! 设计借鉴自 Arke 的 `site_of` / `off_disk` 思路（clean-room 重实现，
//! 不复制其 AGPL 源码；本项目许可见根目录 LICENSE）。目的是把散落各处的
//! `starts_with("//wsl.localhost")` 之类的前缀判断收口到一处，
//! 避免某一处漏挡某个前缀。
//!
//! FORK-MODIFICATION 2026-12-22（批次 110）：三类自定义地址名全部退役，
//! 判定口径随之改成「与 Windows 一致的写法」：
//! - 远程空间：`<scheme>://<连接id>/<远端路径>`（`ftp` / `sftp` / `ftps` / …）
//! - 归档内部：`<归档包本机路径>/<包内路径>`（归档根保留尾斜杠）
//! - 「位置 / 此电脑」虚拟页：`shell:MyComputerFolder`
//!
//! 五态：
//! - [`PathSite::Remote`]：远程空间（`ftp://conn-a/pub` 等），见
//!   [`crate::remote::path::REMOTE_URL_SCHEMES`]
//! - [`PathSite::Archive`]：归档内部路径（`C:/Users/demo/a.zip/docs/readme`，只读浏览）
//! - [`PathSite::Virtual`]：`shell:MyComputerFolder`（位置页）、`//wsl.localhost/...`、
//!   `//wsl$/...`（与前端 `src/utils/virtual-path-constants.ts` 保持一致）
//! - [`PathSite::ShellNamespace`]：Windows shell namespace 路径（`::{...}` / `shell:...`，
//!   批次 89 纳入；`dir_reader::is_shell_namespace_path` 与 `lib.rs` 的启动参数过滤
//!   都改为本站点判定的派生调用）
//! - [`PathSite::Local`]：其余一切（本地盘符、普通 UNC、空串等）
//!
//! 约定：空串按 `Local` 返回，调用方若需要区分「空路径」请先自行判空。
//!
//! 批次 88（P1-2 第二阶段）：本站点判定是**唯一权威**。
//! [`crate::remote::is_remote_path`] 与本站点共用同一个原语
//! （`remote_url_scheme_of`），两边永远一致。

use crate::archive::browse::is_archive_location_path;
use crate::remote::remote_url_scheme_of;

/// 一条路径所在的站点。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathSite {
    /// 本地文件系统（盘符路径或普通 UNC 共享）。
    Local,
    /// 远程空间：`<scheme>://<连接id>/<远端路径>`。
    Remote,
    /// 归档内部路径：`<归档包本机路径>/<包内路径>`（只读，批次 90 起）。
    Archive,
    /// 虚拟位置：`shell:MyComputerFolder`（位置页）、`//wsl.localhost`、`//wsl$`。
    Virtual,
    /// Windows shell namespace 路径：`::{...}`、`shell:...`（不透明路径，不是本地盘路径）。
    ShellNamespace,
}

/// 「位置 / 此电脑」虚拟页的地址，等于前端 `LOCATIONS_VIRTUAL_PATH`。
const LOCATIONS_VIRTUAL_PATH: &str = "shell:MyComputerFolder";

/// 虚拟位置前缀（小写、正斜杠归一后比较）。
const VIRTUAL_PREFIXES: [&str; 2] = ["//wsl.localhost", "//wsl$"];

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

/// 「位置 / 此电脑」虚拟页判定。
///
/// 口径与前端 `isVirtualLocationPath` 逐字一致：trim → 反斜杠转正斜杠 →
/// 去尾斜杠 → 小写比较。
fn is_locations_virtual_path(path: &str) -> bool {
    let normalized = path.trim().replace('\\', "/");
    let normalized = normalized.trim_end_matches('/');

    // `shell:\MyComputerFolder` 归一化后是 `shell:/MyComputerFolder`，
    // 与 `shell:MyComputerFolder` 只差一个斜杠 —— shell 命名空间不认这个
    // 斜杠，比较前把它去掉（大小写不敏感）。
    let candidate = match normalized.get(..6) {
        Some(head) if head.eq_ignore_ascii_case("shell:") => {
            let rest = normalized.get(6..).unwrap_or("");
            let rest = rest.strip_prefix('/').unwrap_or(rest);
            format!("{}{}", head, rest)
        }
        _ => normalized.to_string(),
    };

    candidate.eq_ignore_ascii_case(LOCATIONS_VIRTUAL_PATH)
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

    // 远程：`ftp://` / `sftp://` / … —— scheme 命中白名单即算远程。
    if remote_url_scheme_of(trimmed).is_some() {
        return PathSite::Remote;
    }

    // FORK-MODIFICATION 2026-12-19（批次 90）：归档内部路径（只读浏览）。
    //
    // 批次 110 起归档地址不再有自定义 scheme，改成普通本机路径 +
    // 包内路径；判据是**严格**版「已经位于归档内部」（有包内路径，或带尾斜杠的归档根）。
    // 宽松版「能拆出归档候选」不能用于站点判定 —— 本机的 `.zip` 文件
    // 也能拆出候选，用宽松判会把它们误判成「已经在归档里」。
    if is_archive_location_path(trimmed) {
        return PathSite::Archive;
    }

    // 「位置 / 此电脑」虚拟页：必须排在 shell namespace 之前 ——
    // `shell:MyComputerFolder` 本身也是 shell 命名空间节点，
    // 但它在应用里是「位置」这一层，站点判定不能把它降级。
    if is_locations_virtual_path(trimmed) {
        return PathSite::Virtual;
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
        assert_eq!(site_of("ftp://"), PathSite::Remote);
        assert_eq!(site_of("ftp://conn1/home/user"), PathSite::Remote);
        assert_eq!(site_of("sftp://conn1/home/user"), PathSite::Remote);
        assert_eq!(site_of("baidupan://conn1/home/user"), PathSite::Remote);
        assert_eq!(site_of("  ftp://conn1/  "), PathSite::Remote);
    }

    #[test]
    fn locations_virtual_path_is_virtual() {
        assert_eq!(site_of("shell:MyComputerFolder"), PathSite::Virtual);
        assert_eq!(site_of("shell:mycomputerfolder"), PathSite::Virtual);
        assert_eq!(site_of("  shell:MyComputerFolder  "), PathSite::Virtual);
        assert_eq!(site_of("shell:MyComputerFolder/"), PathSite::Virtual);
        assert_eq!(site_of(r"shell:\MyComputerFolder"), PathSite::Virtual);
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
    fn remote_scheme_needs_a_known_scheme() {
        assert_eq!(site_of("ftp://"), PathSite::Remote);
        assert_eq!(site_of("ftpx://conn-a"), PathSite::Local);
        assert_eq!(site_of("http://conn-a"), PathSite::Local);
        // 旧的自定义地址名已经退役，不再是任何站点。
        assert_eq!(site_of("sfm://remote/conn-a"), PathSite::Local);
        assert_eq!(site_of("sfm://locations"), PathSite::Local);
        assert_eq!(site_of("sfm://archive/C:/a.zip::"), PathSite::Local);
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
        assert_eq!(site_of("SHELL:Downloads"), PathSite::ShellNamespace);
        assert_eq!(site_of("  shell:Downloads  "), PathSite::ShellNamespace);
        // 普通路径里含 shell: 字样不是 shell namespace。
        assert_eq!(site_of(r"C:\shell:folder"), PathSite::Local);
        assert_eq!(site_of("D:/::{not-a-prefix}"), PathSite::Local);
    }

    #[test]
    fn archive_paths_are_archive() {
        assert_eq!(
            site_of("C:/Users/demo/a.zip/docs/readme"),
            PathSite::Archive
        );
        // 归档根保留尾斜杠 —— 带尾斜杠才算「已经位于归档内部」。
        assert_eq!(site_of("C:/Users/demo/a.zip/"), PathSite::Archive);
        assert_eq!(site_of("//server/share/a.zip/docs"), PathSite::Archive);
        // 本机的压缩包**文件**仍然是本机文件，不是「归档内部」。
        assert_eq!(site_of("C:/Users/demo/a.zip"), PathSite::Local);
    }

    #[test]
    fn derived_is_remote_path_agrees_with_site_of() {
        let paths = [
            "ftp://",
            "ftp://conn-a",
            "ftp://conn-a/pub/../x",
            "  ftp://conn-a/  ",
            "sftp://conn-a/pub",
            "shell:MyComputerFolder",
            r"\\wsl.localhost\Ubuntu",
            "//wsl$/Ubuntu",
            "C:/Users",
            r"\\server\share",
            "//server/share",
            "",
            "ftpx://conn-a",
            "C:/Users/demo/a.zip/docs",
            "C:/Users/demo/a.zip/",
            "C:/Users/demo/a.zip",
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
