// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! 看门狗「结构性口径缺口」的**判别性复现探针**（只在测试构建里存在）。
//!
//! ## 要证明的那一件事
//!
//! `collect_webview_pids` 把「浏览器进程」定义为「父进程正好等于宿主 pid 的 webview 进程」
//! （`webview_guard.rs` 里 `if *parent == Some(host_pid)`）。
//! 于是只要浏览器进程仍然**挂在宿主进程树里**、但**不是宿主的直接子进程**，
//! 就会得到 `all_pids` 非空而 `browser_pids` 恒空 ⇒ `has_browser()` 恒 false
//! ⇒ 「浏览器进程消失」这条崩溃检测通道**整场运行静默失效**，而界面心跳照常新鲜。
//!
//! ## 装置：真实进程树 + 生产函数，不造假数据
//!
//! 1. 测试进程 P 拉起**真实的** `fluxfile.exe`（应用）⇒ 应用是 P 的直接子进程；
//! 2. WebView2 自己把浏览器进程拉成应用的直接子进程 ⇒ 浏览器是 **P 的孙进程**；
//! 3. 读整张**真实**进程表，用**生产函数** `collect_webview_pids` 以两个不同的 host_pid 各算一次：
//!    - **好样本** `host_pid = 应用 pid`：浏览器是直接子进程 ⇒ `browser_pids` 非空、`has_browser() == true`；
//!    - **坏样本** `host_pid = P 的 pid`：浏览器是后代但不是直接子进程
//!      ⇒ `all_pids` 非空、`browser_pids` 空、`has_browser() == false`。
//! 4. 两次调用读的是**同一张进程表**，唯一变量是「宿主是谁」
//!    ⇒ 差异只可能来自「必须是直接子进程」这一条假设。
//!
//! ## 跑法
//!
//! `.superpowers\sdd\build-fb4.cmd cargo-test <logfile> "webview_guard_probe -- --ignored --nocapture"`
//!
//! 产物：`.superpowers\sdd\w19c\probe-grandchild.txt`（末尾标记 `PROBE_DONE`）。

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System};

use crate::webview_guard::{collect_webview_pids, WEBVIEW_PROCESS_NAME};

/// 应用进程名（小写比较）。
const APP_PROCESS_NAME: &str = "fluxfile.exe";

/// 报告落盘位置：仓库内 `.superpowers/sdd/w19c/probe-grandchild.txt`。
fn report_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map(|root| {
            root.join(".superpowers")
                .join("sdd")
                .join("w19c")
                .join("probe-grandchild.txt")
        })
        .unwrap_or_else(|| PathBuf::from("probe-grandchild.txt"))
}

/// 读整张进程表。`with_cmdline` 为真时额外读命令行（用于 marker 校验）。
fn process_table(
    with_cmdline: bool,
) -> (Vec<(u32, Option<u32>, bool)>, HashMap<u32, String>) {
    let mut system = System::new();
    let kind = if with_cmdline {
        ProcessRefreshKind::everything()
    }
    else {
        ProcessRefreshKind::nothing()
    };
    system.refresh_processes_specifics(ProcessesToUpdate::All, true, kind);

    let mut entries: Vec<(u32, Option<u32>, bool)> = Vec::new();
    let mut cmdlines: HashMap<u32, String> = HashMap::new();
    for (pid, process) in system.processes() {
        let name = process.name().to_string_lossy().to_lowercase();
        let is_webview = name == WEBVIEW_PROCESS_NAME;
        entries.push((
            pid.as_u32(),
            process.parent().map(|parent| parent.as_u32()),
            is_webview,
        ));
        if with_cmdline && is_webview {
            let cmd = process
                .cmd()
                .iter()
                .map(|part| part.to_string_lossy().to_string())
                .collect::<Vec<_>>()
                .join(" ");
            cmdlines.insert(pid.as_u32(), cmd);
        }
    }

    (entries, cmdlines)
}

/// 列出某个名字的进程 pid。
fn processes_named(target: &str) -> Vec<u32> {
    let mut system = System::new();
    system.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing(),
    );
    system
        .processes()
        .iter()
        .filter(|(_, process)| process.name().to_string_lossy().to_lowercase() == target)
        .map(|(pid, _)| pid.as_u32())
        .collect()
}

/// 判断 `pid` 是否是 `ancestor` 的后代（沿父链回溯）。
fn is_descendant(pid: u32, ancestor: u32, parents: &HashMap<u32, Option<u32>>) -> bool {
    let mut current = pid;
    for _ in 0..32 {
        if current == ancestor {
            return true;
        }
        match parents.get(&current) {
            Some(Some(parent)) => current = *parent,
            _ => return false,
        }
    }
    false
}

/// 连同子进程一起强杀（webview 会跟着宿主一起收掉）。
fn kill_tree(pid: u32) {
    let _ = Command::new("taskkill")
        .args(["/PID", &pid.to_string(), "/T", "/F"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

fn write_report(content: &str) {
    let path = report_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(path, content);
}

/// **旧口径**的参考实现（2026-12-13 改口径之前的生产逻辑，原样保留用于对照）。
///
/// 旧逻辑：浏览器进程 = 父进程**正好等于**宿主 pid 的 webview 进程。
/// 它在「直接子进程」上是对的，在「后代但不是直接子进程」上恒空。
fn legacy_browser_pids(entries: &[(u32, Option<u32>, bool)], host_pid: u32) -> Vec<u32> {
    entries
        .iter()
        .filter(|(pid, parent, is_webview)| {
            *is_webview && *parent == Some(host_pid) && *pid != host_pid
        })
        .map(|(pid, _, _)| *pid)
        .collect()
}

#[test]
#[ignore = "取证用：会拉起真实应用进程，需要显式触发一次"]
fn probe_browser_descendant_but_not_direct_child() {
    let mut out = String::new();
    macro_rules! say {
        ($($arg:tt)*) => {{
            let line = format!($($arg)*);
            println!("{line}");
            out.push_str(&line);
            out.push('\n');
        }};
    }

    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let root = manifest.parent().unwrap_or(manifest);

    // 前置检查：机器上不能有别的 fluxfile.exe —— 单实例守卫会让探针拉起的实例
    // 立刻退出、探针只能干等（批次 66 §八 踩过）。
    let existing = processes_named(APP_PROCESS_NAME);
    say!("PRECHECK fluxfile.exe running = {existing:?}");
    if !existing.is_empty() {
        say!("PRECHECK_FAILED 另一个 fluxfile.exe 正在运行，单实例守卫会挡住探针");
        write_report(&out);
        panic!("precheck failed: another fluxfile.exe is running");
    }

    let mut candidates: Vec<PathBuf> = Vec::new();
    for profile in ["debug", "release"] {
        let exe = manifest.join("target").join(profile).join("fluxfile.exe");
        if exe.exists() {
            candidates.push(exe);
        }
    }
    say!("CANDIDATES {candidates:?}");

    let scratch = root
        .join(".superpowers")
        .join("sdd")
        .join("w19c")
        .join("probe-userdata");
    let _ = std::fs::create_dir_all(&scratch);

    // (exe, app_pid, browser_pid, 进程表, 命令行表)
    let mut captured: Option<(PathBuf, u32, u32, Vec<(u32, Option<u32>, bool)>, HashMap<u32, String>)> =
        None;

    for exe in candidates {
        say!("SPAWN {exe:?}");
        let mut child = match Command::new(&exe)
            // debug 构建里 SFM_E2E_DATA_DIR 生效 ⇒ 不碰真实 user-data。
            .env("SFM_E2E_DATA_DIR", &scratch)
            .current_dir(root)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            Ok(child) => child,
            Err(error) => {
                say!("SPAWN_FAILED {error}");
                continue;
            }
        };
        let app_pid = child.id();
        say!("APP pid={app_pid} launcher_pid={}", std::process::id());

        // 等 WebView2 浏览器进程出现（它是应用的直接子进程）。
        let deadline = Instant::now() + Duration::from_secs(90);
        let mut browser_pid: Option<u32> = None;
        while Instant::now() < deadline {
            let (table, _) = process_table(false);
            if let Some((pid, _, _)) = table
                .iter()
                .find(|(_, parent, is_webview)| *is_webview && *parent == Some(app_pid))
            {
                browser_pid = Some(*pid);
                break;
            }
            if let Ok(Some(status)) = child.try_wait() {
                say!("APP_EXITED_EARLY status={status}");
                break;
            }
            std::thread::sleep(Duration::from_millis(500));
        }

        let Some(browser_pid) = browser_pid else {
            say!("NO_BROWSER {exe:?}");
            kill_tree(app_pid);
            let _ = child.wait();
            continue;
        };

        // 抓最终进程表（含命令行）后再收进程。
        let (table, cmdlines) = process_table(true);
        kill_tree(app_pid);
        let _ = child.wait();
        say!("CAPTURED browser_pid={browser_pid}");
        captured = Some((exe, app_pid, browser_pid, table, cmdlines));
        break;
    }

    let Some((exe, app_pid, browser_pid, table, cmdlines)) = captured else {
        say!("PROBE_FAILED 没有候选 exe 拉起出 WebView2 浏览器进程");
        write_report(&out);
        panic!("probe failed: no candidate produced a WebView2 browser process");
    };

    let parents: HashMap<u32, Option<u32>> = table
        .iter()
        .map(|(pid, parent, _)| (*pid, *parent))
        .collect();
    let launcher_pid = std::process::id();

    say!("EXE={}", exe.display());
    say!(
        "APP pid={app_pid} ppid={:?} (必须是 launcher {launcher_pid} 的直接子进程)",
        parents.get(&app_pid)
    );
    say!(
        "BROWSER pid={browser_pid} ppid={:?}",
        parents.get(&browser_pid)
    );
    let browser_cmd = cmdlines.get(&browser_pid).cloned().unwrap_or_default();
    say!("BROWSER_CMD {browser_cmd}");
    let marker_ours = browser_cmd.contains("fluxfile.exe") || browser_cmd.contains("com.fluxfile.app");
    say!("MARKER ours? {marker_ours}");

    // 好样本：宿主 = 应用 ⇒ 浏览器是直接子进程。
    let good = collect_webview_pids(&table, app_pid);
    let legacy_good = legacy_browser_pids(&table, app_pid);
    say!(
        "GOOD host_pid={app_pid} current browser_pids={:?} legacy={legacy_good:?} has_browser={}",
        good.browser_pids,
        good.has_browser()
    );

    // 坏样本：宿主 = 拉起者 ⇒ 浏览器是后代但不是直接子进程。
    let bad = collect_webview_pids(&table, launcher_pid);
    let legacy_bad = legacy_browser_pids(&table, launcher_pid);
    say!(
        "BAD host_pid={launcher_pid} current browser_pids={:?} legacy={legacy_bad:?} has_browser={}",
        bad.browser_pids,
        bad.has_browser()
    );

    let app_is_direct_child = parents.get(&app_pid) == Some(&Some(launcher_pid));
    let browser_is_grandchild =
        parents.get(&browser_pid).copied().flatten() == Some(app_pid) && app_is_direct_child;
    say!("APP_IS_DIRECT_CHILD {app_is_direct_child}");
    say!("BROWSER_IS_GRANDCHILD {browser_is_grandchild}");

    // 旧口径留在这里当对照：它能认出「直接子进程」上的浏览器，
    // 但认不出「后代但不是直接子进程」上的那个 ⇒ 缺口一直存在。
    let legacy_gap = legacy_bad.is_empty() && !bad.all_pids.is_empty();
    let current_fixed = good.has_browser() && bad.has_browser();
    say!("LEGACY_GAP {legacy_gap}");
    say!("CURRENT_FIXED {current_fixed}");
    say!("PROBE_DONE");

    write_report(&out);

    assert!(
        browser_is_grandchild,
        "浏览器进程不是宿主的后代孙进程，判别性装置没成立"
    );
    assert!(
        legacy_gap,
        "旧口径没能复现缺口（bad 视角 legacy={legacy_bad:?}）——口径本身可能已经变了"
    );
    assert!(
        current_fixed,
        "新口径仍认不出挂在中间进程下的浏览器进程：口径退化！good={:?} bad={:?}",
        good, bad
    );
}
