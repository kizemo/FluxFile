// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

// FORK-MODIFICATION 2026-12-27（批次 168）：远程目录的递归删除编排。
//
// 背景：`RemoteProvider::remove_path` 对目录要求「必须为空」（SFTP 的 `rmdir`、
// FTP 的 `RMD` 本来就是这样），所以原生远程页对一个非空目录点删除，只能得到一条
// 「这个远端目录不是空的，…不支持递归删除」的错误。Vue 版同样没有递归删除。
//
// 这里补上编排层：**后序**遍历（先把子项删干净，再删目录自己），只依赖
// `RemoteProvider` 的 `read_dir` 与 `remove_path`，FTP / FTPS / SFTP 共用同一套规则。
//
// 三条硬规则，每一条都有单测盯住：
// 1. **不吞失败**：某个条目删不掉时继续删同一层的其余兄弟项，最后把
//    「哪条路径 + 为什么」如实交回调用方；绝不把删了一半报成成功。
// 2. **不跟符号链接走**：带 `is_symlink` 的条目一律当成「一条非目录条目」删掉
//    （`is_dir = false`），不进它、也不动它指向的目标 —— 否则远端存在
//    「链接指回祖先」的布局时递归会绕成死循环，更糟的是删到链接之外的东西。
// 3. **不碰远端根目录**：`/` 永远拒绝删除。
//
// 这一层**不得出现 `tauri::` 任何路径**（原因见 `remote/mod.rs` 顶部）。

use crate::remote::error::RemoteError;
use crate::remote::path::{join_remote_parent_and_name, normalize_remote_path};
use crate::remote::provider::RemoteProvider;
use std::future::Future;
use std::pin::Pin;

/// 目录递归的最大层数。到达这一层就停下并记一条失败，而不是无限下探。
///
/// 正常远端的目录层级（几十层已是极端）远小于这个数；它挡的是
/// 「服务器把目录报成自己的子目录」这类畸形布局。
pub const REMOTE_REMOVE_MAX_DEPTH: usize = 64;

/// 一条删不掉的条目。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteRemoveFailure {
    /// 远端逻辑路径（`/pub/sub/a.txt` 这种形态，不含 scheme 与连接 id）。
    pub path: String,
    /// 给用户看的原因 —— provider 的错误原文，原样带回来，不改写。
    pub message: String,
}

/// 一次递归删除的完整结果。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RemoteRemoveReport {
    /// 真正删掉的条目数（**含目录本身**）。目录因未清空而被留下时不计入。
    pub removed: usize,
    /// 删不掉的条目；按「遇到的顺序」排列。空 ⇒ 整棵树都删干净了。
    pub failures: Vec<RemoteRemoveFailure>,
}

impl RemoteRemoveReport {
    /// 整棵树是否已经删干净。
    pub fn is_complete(&self) -> bool {
        self.failures.is_empty()
    }

    /// 第一处失败的路径与原因（用于 toast 的「一句话」摘要）。
    pub fn first_failure(&self) -> Option<&RemoteRemoveFailure> {
        self.failures.first()
    }
}

/// 删除远端目录 `remote_path` **及其全部内容**。
///
/// 结果永远落在返回值里（不 panic、不半途返回错误）：一次部分失败也必须
/// 让调用方知道「删掉了多少、哪几条没删掉、为什么」。整棵树删干净时
/// `report.failures` 为空、`report.removed` 等于删掉的条目总数（含目录本身）。
pub async fn remove_tree(
    provider: &dyn RemoteProvider,
    connection_id: &str,
    remote_path: &str,
) -> RemoteRemoveReport {
    let mut report = RemoteRemoveReport::default();

    let Some(normalized) = normalize_remote_path(remote_path) else {
        report.failures.push(RemoteRemoveFailure {
            path: remote_path.to_string(),
            message: format!("远端路径含有不合法的段：{remote_path}"),
        });
        return report;
    };

    // 规则 3：远端根目录拒绝删除。
    //
    // 注意这里比的是**逻辑路径**的根 `"/"`，不是 `is_remote_root_path`
    // —— 后者判的是 URL 形态的 `ftp://`，那是另一层的东西。
    // 带 `..` 的写法（`/pub/..`）在 `normalize_remote_path` 那一步已经返回
    // `None`，走上面的「路径不合法」分支，同样一条都删不掉。
    if normalized == "/" {
        report.failures.push(RemoteRemoveFailure {
            path: normalized,
            message: "远端根目录不允许删除。".to_string(),
        });
        return report;
    }

    remove_directory(provider, connection_id, &normalized, 0, &mut report).await;

    report
}

/// 递归删除一个目录。
///
/// 返回值是「这个目录本身是否已经被删掉」。目录没能被删掉时仍然继续处理
/// 其余分支，**不在这里记失败** —— 真正的失败已经在子项那一层记过了，
/// 再给父目录记一条只会把「哪一条删不掉、为什么」淹掉。
fn remove_directory<'a>(
    provider: &'a dyn RemoteProvider,
    connection_id: &'a str,
    remote_path: &'a str,
    depth: usize,
    report: &'a mut RemoteRemoveReport,
) -> Pin<Box<dyn Future<Output = bool> + Send + 'a>> {
    Box::pin(async move {
        if depth >= REMOTE_REMOVE_MAX_DEPTH {
            report.failures.push(RemoteRemoveFailure {
                path: remote_path.to_string(),
                message: format!("目录层级超过 {REMOTE_REMOVE_MAX_DEPTH} 层，已跳过这一支。"),
            });
            return false;
        }

        let entries: Vec<_> = match provider.read_dir(connection_id, remote_path).await {
            Ok(entries) => entries,
            Err(error) => {
                report.failures.push(RemoteRemoveFailure {
                    path: remote_path.to_string(),
                    message: error.message.clone(),
                });
                return false;
            }
        };

        let mut children_all_removed = true;
        for entry in entries {
            let child_path = join_remote_parent_and_name(remote_path, &entry.name);
            let removed = if entry.is_dir && !entry.is_symlink {
                remove_directory(provider, connection_id, &child_path, depth + 1, report).await
            } else {
                // 规则 2：符号链接（哪怕指向目录）按一条非目录条目删掉。
                match provider.remove_path(connection_id, &child_path, false).await {
                    Ok(()) => {
                        report.removed += 1;
                        true
                    }
                    Err(error) => {
                        report.failures.push(RemoteRemoveFailure {
                            path: child_path,
                            message: error.message.clone(),
                        });
                        false
                    }
                }
            };
            if !removed {
                children_all_removed = false;
            }
        }

        if !children_all_removed {
            // 子项没删干净 ⇒ 目录本身也留着（`rmdir` 本来就会拒绝）。
            return false;
        }

        match provider.remove_path(connection_id, remote_path, true).await {
            Ok(()) => {
                report.removed += 1;
                true
            }
            Err(error) => {
                report.failures.push(RemoteRemoveFailure {
                    path: remote_path.to_string(),
                    message: error.message.clone(),
                });
                false
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::remote::fake::FakeRemoteProvider;
    use crate::remote::path::build_remote_path;
    use crate::remote::provider::RemoteEntry;
    use crate::remote::RemoteProvider;
    use std::collections::{BTreeMap, HashMap};

    const CONN: &str = "conn-a";

    /// 一棵三层的树：`/pub` 下有 `readme.txt`、`sub/deep.txt`、`sub/inner/leaf.txt`。
    async fn nested_provider() -> FakeRemoteProvider {
        let provider = FakeRemoteProvider::sample();
        provider.make_dir(CONN, "/pub/sub").await.unwrap();
        provider.make_dir(CONN, "/pub/sub/inner").await.unwrap();
        provider
            .write_file(CONN, "/pub/sub/inner/leaf.txt", b"leaf".to_vec())
            .await
            .unwrap();
        provider
            .write_file(CONN, "/pub/sub/deep.txt", b"deep".to_vec())
            .await
            .unwrap();
        provider
    }

    fn entry(connection_id: &str, remote_path: &str, is_dir: bool, is_symlink: bool) -> RemoteEntry {
        let name = remote_path.rsplit('/').next().unwrap_or("").to_string();
        RemoteEntry {
            name,
            path: build_remote_path(connection_id, remote_path).expect("valid connection id"),
            is_dir,
            size: 0,
            modified_time: 1_700_000_000_000,
            is_hidden: false,
            is_symlink,
            entry_id: None,
            thumbnail_url: None,
        }
    }

    #[tokio::test]
    async fn a_non_empty_directory_is_removed_bottom_up_without_any_failure() {
        let provider = nested_provider().await;

        let report = remove_tree(&provider, CONN, "/pub").await;

        assert!(
            report.is_complete(),
            "不该有失败：{:?}",
            report.failures
        );
        // leaf.txt + inner + deep.txt + sub + readme.txt + pub 自己
        assert_eq!(report.removed, 6);
        let root = provider.child_names(CONN, "/").unwrap_or_default();
        assert!(root.contains(&"empty".to_string()), "无关的兄弟目录不该被动到");
        assert!(!root.contains(&"pub".to_string()));
        assert!(provider.read_dir(CONN, "/pub").await.is_err());
    }

    #[tokio::test]
    async fn an_empty_directory_is_removed_and_removed_counts_one() {
        let provider = FakeRemoteProvider::sample();

        let report = remove_tree(&provider, CONN, "/empty").await;

        assert!(report.is_complete());
        assert_eq!(report.removed, 1);
        assert!(!provider
            .child_names(CONN, "/")
            .unwrap_or_default()
            .contains(&"empty".to_string()));
    }

    #[tokio::test]
    async fn the_root_directory_is_never_removed() {
        let provider = FakeRemoteProvider::sample();

        let report = remove_tree(&provider, CONN, "/").await;
        assert_eq!(report.removed, 0);
        assert_eq!(report.failures.len(), 1);
        assert!(
            report.failures[0].message.contains("根目录"),
            "{}",
            report.failures[0].message
        );

        // 带 `..` 的写法在规范化那一步就被拒，同样一条都删不掉。
        let report = remove_tree(&provider, CONN, "/pub/..").await;
        assert_eq!(report.removed, 0);
        assert_eq!(report.failures.len(), 1);
        assert!(
            report.failures[0].message.contains("不合法"),
            "{}",
            report.failures[0].message
        );

        // 根下的条目一个都不能少。
        let root = provider.child_names(CONN, "/").unwrap_or_default();
        assert!(root.contains(&"pub".to_string()));
        assert!(root.contains(&"empty".to_string()));
    }

    #[tokio::test]
    async fn a_listing_failure_is_reported_and_leaves_everything_alone() {
        let provider = FakeRemoteProvider::sample();

        let report = remove_tree(&provider, CONN, "/does-not-exist").await;

        assert_eq!(report.removed, 0);
        assert_eq!(report.failures.len(), 1);
        assert_eq!(report.failures[0].path, "/does-not-exist");
        assert!(!report.failures[0].message.is_empty());
        // 兄弟目录都在。
        assert!(provider
            .child_names(CONN, "/")
            .unwrap_or_default()
            .contains(&"pub".to_string()));
    }

    /// 拒绝删除指定路径的 provider：用来把「删到一半失败」变成可断言的结果。
    struct RefusingProvider {
        inner: FakeRemoteProvider,
        refuse: &'static str,
    }

    #[async_trait::async_trait]
    impl RemoteProvider for RefusingProvider {
        fn url_scheme(&self) -> &'static str {
            self.inner.url_scheme()
        }

        async fn read_dir(
            &self,
            connection_id: &str,
            remote_path: &str,
        ) -> Result<Vec<RemoteEntry>, RemoteError> {
            self.inner.read_dir(connection_id, remote_path).await
        }

        async fn read_file(
            &self,
            connection_id: &str,
            remote_path: &str,
        ) -> Result<Vec<u8>, RemoteError> {
            self.inner.read_file(connection_id, remote_path).await
        }

        async fn write_file(
            &self,
            connection_id: &str,
            remote_path: &str,
            content: Vec<u8>,
        ) -> Result<(), RemoteError> {
            self.inner
                .write_file(connection_id, remote_path, content)
                .await
        }

        async fn write_file_with_progress(
            &self,
            connection_id: &str,
            remote_path: &str,
            content: Vec<u8>,
            on_progress: &(dyn Fn(u64) + Send + Sync),
        ) -> Result<(), RemoteError> {
            self.inner
                .write_file_with_progress(connection_id, remote_path, content, on_progress)
                .await
        }

        async fn make_dir(
            &self,
            connection_id: &str,
            remote_path: &str,
        ) -> Result<(), RemoteError> {
            self.inner.make_dir(connection_id, remote_path).await
        }

        async fn set_permissions(
            &self,
            connection_id: &str,
            remote_path: &str,
            mode: u32,
        ) -> Result<(), RemoteError> {
            self.inner
                .set_permissions(connection_id, remote_path, mode)
                .await
        }

        async fn get_permissions(
            &self,
            connection_id: &str,
            remote_path: &str,
        ) -> Result<Option<u32>, RemoteError> {
            self.inner.get_permissions(connection_id, remote_path).await
        }

        async fn remove_path(
            &self,
            connection_id: &str,
            remote_path: &str,
            is_dir: bool,
        ) -> Result<(), RemoteError> {
            if remote_path == self.refuse {
                return Err(RemoteError::protocol(format!(
                    "mock: 服务器拒绝删除 {remote_path}"
                )));
            }
            self.inner
                .remove_path(connection_id, remote_path, is_dir)
                .await
        }

        async fn rename_path(
            &self,
            connection_id: &str,
            from_path: &str,
            new_name: &str,
        ) -> Result<(), RemoteError> {
            self.inner
                .rename_path(connection_id, from_path, new_name)
                .await
        }
    }

    #[tokio::test]
    async fn one_refused_entry_keeps_going_and_is_reported_with_the_rest_removed() {
        let provider = RefusingProvider {
            inner: nested_provider().await,
            refuse: "/pub/sub/deep.txt",
        };

        let report = remove_tree(&provider, CONN, "/pub").await;

        // 失败如实报出来，而且只有那一条。
        assert_eq!(report.failures.len(), 1, "{:?}", report.failures);
        assert_eq!(report.failures[0].path, "/pub/sub/deep.txt");
        assert!(report.failures[0].message.contains("mock"));
        // 同一层与其它分支该删的都删了：leaf.txt + inner + readme.txt
        assert_eq!(report.removed, 3);
        assert!(!report.is_complete());

        // 留着的只有含失败条目的那一支。
        let root = provider.inner.child_names(CONN, "/").unwrap_or_default();
        assert!(root.contains(&"pub".to_string()));
        let pub_children = provider.inner.child_names(CONN, "/pub").unwrap_or_default();
        assert_eq!(
            pub_children,
            std::collections::HashSet::from(["sub".to_string()]),
            "readme.txt 应该已经被删掉"
        );
        let sub_children = provider.inner.child_names(CONN, "/pub/sub").unwrap_or_default();
        assert_eq!(
            sub_children,
            std::collections::HashSet::from(["deep.txt".to_string()]),
            "inner 应该已经被删掉"
        );
    }

    #[tokio::test]
    async fn a_symlink_to_a_directory_is_removed_without_entering_it() {
        let mut directories: BTreeMap<String, Vec<RemoteEntry>> = BTreeMap::new();
        directories.insert(
            "/".to_string(),
            vec![entry("conn-b", "/top", true, false)],
        );
        directories.insert(
            "/top".to_string(),
            vec![entry("conn-b", "/top/link", true, true)],
        );
        // 链接指向的目录里还有内容：递归绝不能进去。
        directories.insert(
            "/top/link".to_string(),
            vec![entry("conn-b", "/top/link/keep.txt", false, false)],
        );
        let mut tree = HashMap::new();
        tree.insert("conn-b".to_string(), directories);
        let provider = FakeRemoteProvider::new(tree);

        let report = remove_tree(&provider, "conn-b", "/top").await;

        assert!(report.is_complete(), "{:?}", report.failures);
        // link（当非目录条目删） + top 自己 = 2；若误入链接会变成 3。
        assert_eq!(report.removed, 2);
        assert!(provider.child_names("conn-b", "/").unwrap_or_default().is_empty());
    }

    #[tokio::test]
    async fn a_tree_deeper_than_the_limit_stops_at_the_limit_and_reports_it() {
        let depth_limit = REMOTE_REMOVE_MAX_DEPTH;
        let mut directories: BTreeMap<String, Vec<RemoteEntry>> = BTreeMap::new();
        directories.insert("/".to_string(), vec![entry("c-deep", "/d0", true, false)]);
        // 逐层嵌套：`/d0` → `/d0/d1` → `/d0/d1/d2` … 一直到第 `depth_limit` 层。
        let mut current = "/d0".to_string();
        for level in 0..depth_limit {
            let child = format!("{current}/d{}", level + 1);
            directories.insert(
                current.clone(),
                vec![entry("c-deep", &child, true, false)],
            );
            current = child;
        }
        directories.insert(current.clone(), Vec::new());
        let expected_skipped = current;
        let mut tree = HashMap::new();
        tree.insert("c-deep".to_string(), directories);
        let provider = FakeRemoteProvider::new(tree);

        let report = remove_tree(&provider, "c-deep", "/d0").await;

        assert_eq!(report.failures.len(), 1, "{:?}", report.failures);
        assert_eq!(report.failures[0].path, expected_skipped);
        assert!(report.failures[0].message.contains("层级"));
        // 链尾被跳过 ⇒ 整条链都不能删（后序：子项没删干净目录就留着）。
        assert_eq!(report.removed, 0);
    }
}
