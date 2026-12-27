// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! 远端操作的超时口径（批次 163）。
//!
//! 两种口径并存，按操作类型分工：
//!
//! - **元数据类**（列目录 / 取属性 / 建目录 / 改名 / 删除 / 权限）：整次操作一个上限
//!   （[`super::sftp_provider::SFTP_OPERATION_TIMEOUT`] / `FTP_OPERATION_TIMEOUT` = 30 秒，
//!   由各 provider 的 `tokio::time::timeout` 施加）。
//! - **传输类**（下载 `read_file` / 上传 `write_file*`）：**无进展（空闲）超时** ——
//!   每完成一块就调一次 [`IdleClock::touch`]，只要还在出数据就重新计时；真的卡住
//!   （连续 `timeout` 没有任何进展）才放弃这次操作。
//!
//! 为什么改：整次 30 秒的上限与文件大小无关。48 MB 走 1.5 MB/s 的链路需要约 32 秒，
//! 旧口径会把它在 30 秒处整体掐断 —— 而它明明一直在前进（批次 161 的评估）。
//!
//! 取消**优先于**超时：[`prefer_cancelled`] 把「取消令牌已置位时返回的任何失败」
//! 统一成「传输已取消」，这样调用方（`remote::transfer`）能按取消分支处理
//! （删除半截的远端文件），而不是当成一次普通失败。

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use tokio::time::Instant;

use super::error::RemoteError;

/// 「无进展」计时器：记录最近一次进展（一块写完 / 读完）的时刻。
///
/// `touch` 只写一个毫秒时间戳、`remaining` 只读它 —— 两边可以在不同任务里并发调用。
#[derive(Debug)]
pub struct IdleClock {
    timeout: Duration,
    started: Instant,
    last_touch_ms: AtomicU64,
}

impl IdleClock {
    pub fn new(timeout: Duration) -> Self {
        Self {
            timeout,
            // 用 tokio 的 Instant 而不是 std 的：前者在测试里可以随 `time::pause`
            // 一起冻结、随 `sleep` 前进，超时逻辑才能用不睡真时间的方式精确验证。
            started: Instant::now(),
            last_touch_ms: AtomicU64::new(0),
        }
    }

    /// 记一次进展：把「多久没有动」的计时归零。
    pub fn touch(&self) {
        let now = self.started.elapsed().as_millis() as u64;
        self.last_touch_ms.store(now, Ordering::Relaxed);
    }

    /// 距离「无进展满 `timeout`」还剩多少时间（已经满了则为零）。
    pub fn remaining(&self) -> Duration {
        let now = self.started.elapsed().as_millis() as u64;
        let last = self.last_touch_ms.load(Ordering::Relaxed);
        let idle = now.saturating_sub(last);
        self.timeout.saturating_sub(Duration::from_millis(idle))
    }

    /// 空闲超时的错误文案（与其它超时同属 `Disconnected`）。
    pub fn idle_error(&self, what: &'static str) -> RemoteError {
        RemoteError::disconnected(format!(
            "{what}超过 {} 秒没有任何进展，已放弃这次操作",
            self.timeout.as_secs()
        ))
    }
}

/// 在「无进展超时」下运行 `work`：期间每一次 `clock.touch()` 都会把截止时间推后。
///
/// 循环里每次醒来都重新读一次 `remaining()`：被 `touch` 过就继续睡，
/// 没被 `touch` 过（剩余为零）就返回空闲超时错误。
pub async fn with_idle_timeout<T>(
    clock: &IdleClock,
    what: &'static str,
    work: impl std::future::Future<Output = Result<T, RemoteError>>,
) -> Result<T, RemoteError> {
    tokio::pin!(work);

    loop {
        let remaining = clock.remaining();
        if remaining.is_zero() {
            return Err(clock.idle_error(what));
        }

        tokio::select! {
            biased;
            result = &mut work => return result,
            _ = tokio::time::sleep(remaining) => {}
        }
    }
}

/// 取消优先于超时：取消令牌已置位时，底层返回的任何失败一律按「传输已取消」上报。
pub fn prefer_cancelled<T>(
    outcome: Result<T, RemoteError>,
    is_cancelled: &(dyn Fn() -> bool + Send + Sync),
) -> Result<T, RemoteError> {
    match outcome {
        Err(_) if is_cancelled() => Err(RemoteError::protocol("传输已取消")),
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::remote::error::RemoteErrorKind;

    #[tokio::test(start_paused = true)]
    async fn work_without_any_progress_times_out_after_the_idle_window() {
        let clock = IdleClock::new(Duration::from_secs(30));
        let started = Instant::now();

        let error = with_idle_timeout(
            &clock,
            "上传远程文件",
            std::future::pending::<Result<(), RemoteError>>(),
        )
        .await
        .expect_err("must time out");

        assert_eq!(error.kind, RemoteErrorKind::Disconnected);
        assert!(error.message.contains("超过 30 秒没有任何进展"));
        assert_eq!(started.elapsed(), Duration::from_secs(30));
    }

    #[tokio::test(start_paused = true)]
    async fn a_touch_resets_the_idle_deadline() {
        // 20 秒 + 20 秒 = 40 秒 > 30 秒：旧口径（整次 30 秒）会失败，
        // 空闲口径只要中间报过一次进展就会放行。
        let clock = IdleClock::new(Duration::from_secs(30));
        let started = Instant::now();

        let outcome = with_idle_timeout(&clock, "上传远程文件", async {
            tokio::time::sleep(Duration::from_secs(20)).await;
            clock.touch();
            tokio::time::sleep(Duration::from_secs(20)).await;
            Ok(7u8)
        })
        .await;

        assert_eq!(outcome.expect("must pass"), 7);
        assert_eq!(started.elapsed(), Duration::from_secs(40));
    }

    #[tokio::test(start_paused = true)]
    async fn a_stall_after_progress_aborts_one_idle_window_later() {
        let clock = IdleClock::new(Duration::from_secs(30));
        let started = Instant::now();

        let error = with_idle_timeout(&clock, "上传远程文件", async {
            tokio::time::sleep(Duration::from_secs(20)).await;
            clock.touch();
            std::future::pending::<Result<(), RemoteError>>().await
        })
        .await
        .expect_err("must time out");

        assert!(error.message.contains("没有任何进展"));
        // 20 秒（有进展）+ 30 秒（无进展）= 50 秒
        assert_eq!(started.elapsed(), Duration::from_secs(50));
    }

    #[tokio::test(start_paused = true)]
    async fn cancellation_wins_over_the_idle_timeout() {
        let clock = IdleClock::new(Duration::from_secs(30));

        let timed_out = with_idle_timeout(
            &clock,
            "上传远程文件",
            std::future::pending::<Result<(), RemoteError>>(),
        )
        .await
        .expect_err("must time out");
        assert_eq!(timed_out.kind, RemoteErrorKind::Disconnected);

        let error = prefer_cancelled::<()>(Err(timed_out), &|| true).expect_err("must be cancelled");
        assert_eq!(error.kind, RemoteErrorKind::Protocol);
        assert!(error.message.contains("传输已取消"));
    }

    #[tokio::test(start_paused = true)]
    async fn a_successful_outcome_is_not_rewritten_by_a_stale_token() {
        let clock = IdleClock::new(Duration::from_secs(30));

        let outcome = with_idle_timeout(&clock, "上传远程文件", async { Ok(5u8) }).await;

        assert_eq!(prefer_cancelled(outcome, &|| true).expect("ok stays ok"), 5);
    }

    #[tokio::test(start_paused = true)]
    async fn a_failure_without_a_cancelled_token_keeps_its_own_error() {
        let clock = IdleClock::new(Duration::from_secs(30));

        let outcome = with_idle_timeout(&clock, "上传远程文件", async {
            Err::<(), RemoteError>(RemoteError::not_found("远端没有这个路径"))
        })
        .await;

        let error = prefer_cancelled(outcome, &|| false).expect_err("must fail");
        assert_eq!(error.kind, RemoteErrorKind::NotFound);
    }
}
