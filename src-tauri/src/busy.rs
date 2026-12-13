// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! 「主机繁忙」信号：把「现在有重 IO 任务在跑」变成一个全局可读的计数。
//!
//! ## 为什么需要它
//!
//! 2026-12-12 真机事故：在 FluxFile 里删两个目录（一个 10 万条目、一个 200 条目）
//! 时，界面「无响应」。取证结论（见 `docs/handoff-2026-12-12-b62-*.md` 后续批次）：
//!
//! * 后端删除作业**完全正常** —— 288 秒删完 100,202 项，`failed=false`；
//! * 界面之所以像死了，是**看门狗误判**：那段时间机器被
//!   「批量删除」+「全局搜索对 E:/ 的 75 万文件全盘重扫」压满，
//!   心跳断了 **174 秒**（历史正常值是 5 秒，历史最大 7.4 秒），
//!   看门狗把「心跳迟到」当成「渲染进程崩溃」⇒ reload ⇒ 60 秒后弹原生框
//!   「界面渲染进程已崩溃，是否重启应用？」—— 而界面其实好好地活着。
//!
//! 所以必须有一样东西能回答「现在机器是不是忙」：
//!
//! * 看门狗用它放宽「卡死」判定（忙的时候不能凭心跳迟到判死）；
//! * 后台索引扫描用它给用户发起的删除让路。
//!
//! ## 为什么不依赖 tauri
//!
//! `cargo test --lib` 的测试二进制一旦链接到 `tauri::AppHandle` 就会在加载阶段
//! 以 `STATUS_ENTRYPOINT_NOT_FOUND (0xC0000139)` 崩掉（见 AGENTS.md）——
//! 所以这个模块刻意只依赖 `std::sync::atomic`，可以单测。

use std::sync::atomic::{AtomicUsize, Ordering};

/// 正在跑的重 IO 任务数（任何来源）。
static HOST_BUSY: AtomicUsize = AtomicUsize::new(0);

/// 正在跑的**用户发起的**重 IO 任务数。
static FOREGROUND_IO: AtomicUsize = AtomicUsize::new(0);

/// 登记一次重 IO 任务。drop 时自动注销。
///
/// 用法：
///
/// ```ignore
/// let _busy = busy::BusyGuard::foreground(); // 用户发起的批量删除
/// ```
#[derive(Debug)]
pub struct BusyGuard {
    foreground: bool,
}

impl BusyGuard {
    /// 后台任务（例如全局搜索索引扫描）。
    pub fn host() -> Self {
        HOST_BUSY.fetch_add(1, Ordering::SeqCst);
        BusyGuard { foreground: false }
    }

    /// 用户发起的任务（例如批量删除）。后台任务应当给它让路。
    pub fn foreground() -> Self {
        HOST_BUSY.fetch_add(1, Ordering::SeqCst);
        FOREGROUND_IO.fetch_add(1, Ordering::SeqCst);
        BusyGuard { foreground: true }
    }
}

impl Drop for BusyGuard {
    fn drop(&mut self) {
        if self.foreground {
            FOREGROUND_IO.fetch_sub(1, Ordering::SeqCst);
        }
        HOST_BUSY.fetch_sub(1, Ordering::SeqCst);
    }
}

/// 主机上有没有重 IO 任务在跑。
pub fn host_busy() -> bool {
    HOST_BUSY.load(Ordering::SeqCst) > 0
}

/// 有没有用户发起的重 IO 任务在跑（后台任务据此让路）。
pub fn foreground_io_active() -> bool {
    FOREGROUND_IO.load(Ordering::SeqCst) > 0
}

/// 当前重 IO 任务数（诊断用）。
pub fn host_busy_count() -> usize {
    HOST_BUSY.load(Ordering::SeqCst)
}

/// 当前用户发起的重 IO 任务数（诊断用）。
pub fn foreground_io_count() -> usize {
    FOREGROUND_IO.load(Ordering::SeqCst)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idle_host_is_not_busy() {
        // 测试是并行跑的，所以只能断言「没有自己登记的任务时为 0」，
        // 不能断言全局一定是 false —— 别的用例可能正登记着。
        let before = host_busy_count();
        let guard = BusyGuard::host();
        assert_eq!(host_busy_count(), before + 1);
        drop(guard);
        assert_eq!(host_busy_count(), before);
    }

    #[test]
    fn foreground_guard_marks_foreground_io() {
        let before_host = host_busy_count();
        let before_foreground = foreground_io_count();

        {
            let _guard = BusyGuard::foreground();
            assert_eq!(host_busy_count(), before_host + 1);
            assert_eq!(foreground_io_count(), before_foreground + 1);
            assert!(foreground_io_active());
        }

        assert_eq!(host_busy_count(), before_host);
        assert_eq!(foreground_io_count(), before_foreground);
    }

    #[test]
    fn host_guard_does_not_mark_foreground_io() {
        let before_foreground = foreground_io_count();

        let guard = BusyGuard::host();
        assert_eq!(foreground_io_count(), before_foreground);
        drop(guard);
    }

    #[test]
    fn nested_guards_are_counted_separately() {
        let before = host_busy_count();

        let outer = BusyGuard::host();
        let inner = BusyGuard::host();
        assert_eq!(host_busy_count(), before + 2);

        drop(inner);
        assert_eq!(host_busy_count(), before + 1);

        drop(outer);
        assert_eq!(host_busy_count(), before);
    }
}
