// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! 多文件并发复制队列（批次 84 · 差异分析 `docs/arke-comparison-2026-12-18.md` 第四节第 3 项 / P0-2）。
//!
//! ## 做法
//!
//! - **小文件走有界并发队列**：`worker_count_for()` 决定线程数，上限 [`MAX_COPY_WORKERS`]；
//!   多个线程通过共享的 `AtomicUsize` 索引取任务（无锁分派）。
//! - **大文件走单流车道**：单文件 ≥ [`LARGE_FILE_THRESHOLD_BYTES`] 时只由**一个大文件
//!   线程**按顺序复制（同一时刻只有一个大文件在写）。把几路几百 MB / GB 的流并排跑
//!   会把顺序读带宽和磁盘队列打散，反而不快。
//! - **取消**：每个文件开始前检查取消标志；不中断已开始的单个文件的 `fs::copy`（与
//!   既有逐条目语义一致：点了取消最多再复制完当前这一个文件）。取消后未开始的任务
//!   不再执行。
//! - **进度**：按条目计量（成功完成的文件数），两个闸门「每 100ms 或每 500 个条目，
//!   取先到者」+ 第一条目立刻发一次 —— 口径与 `delete_tree.rs` 的 `ProgressThrottle`
//!   一致。进度回调**只在调用线程**上执行（工作线程只经 mpsc 发完成事件），
//!   因此调用方的 `&mut dyn FnMut` 不需要 `Send`。
//!
//! ## 红线
//!
//! 本模块**刻意不引用 `tauri::AppHandle` 与 `tauri::async_runtime::*`**（同
//! `delete_tree.rs`）：否则 `cargo test --lib` 链接时会拖进 tao 窗口链而崩在加载期。

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// 并发复制小文件的线程数上限（与 `delete_tree::MAX_PARALLEL_WORKERS` 同值）。
pub const MAX_COPY_WORKERS: usize = 4;

/// 「大文件」阈值：单文件 ≥ 8 MiB 走单流车道，其余走并发小文件车道。
pub const LARGE_FILE_THRESHOLD_BYTES: u64 = 8 * 1024 * 1024;

/// 进度节流的时间闸门（与 `delete_tree::PROGRESS_INTERVAL` 同值）。
pub const PROGRESS_INTERVAL: Duration = Duration::from_millis(100);

/// 进度节流的条目闸门（与 `delete_tree::PROGRESS_ITEM_INTERVAL` 同值）。
pub const PROGRESS_ITEM_INTERVAL: u64 = 500;

/// 一个文件的复制车道。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CopyLane {
    /// 小文件：走有界并发队列。
    Small,
    /// 大文件：走单流车道（一次只复制一个大文件）。
    Large,
}

/// 按文件字节数决定车道。
pub fn lane_for_size(size: u64) -> CopyLane {
    if size >= LARGE_FILE_THRESHOLD_BYTES {
        CopyLane::Large
    } else {
        CopyLane::Small
    }
}

/// 小文件工作线程数：有上限；大文件车道占用并发名额时相应减少小文件线程数，
/// 使「小文件线程 + 大文件车道」总数不超过 [`MAX_COPY_WORKERS`]。
pub fn worker_count_for(small_task_count: usize, has_large_lane: bool) -> usize {
    if small_task_count == 0 {
        return 0;
    }
    let budget = if has_large_lane {
        MAX_COPY_WORKERS.saturating_sub(1).max(1)
    } else {
        MAX_COPY_WORKERS
    };
    if small_task_count <= 1 {
        1
    } else {
        small_task_count.min(budget)
    }
}

/// 一个待复制的文件任务。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CopyTask {
    pub source: PathBuf,
    pub destination: PathBuf,
    /// 文件大小（决定车道）。
    pub size: u64,
    /// 相对路径（用于进度 detail，统一用 `/` 分隔）。
    pub relative: String,
}

/// 队列进度快照（只在调用线程上产生）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CopyProgress {
    /// 已成功复制的文件条目数。
    pub done: u64,
    /// 本队列的条目总数。
    pub total: u64,
    /// 最近一个完成（或失败）的条目标识。
    pub last_relative: String,
}

/// 队列执行结果。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CopyQueueOutcome {
    /// 成功复制的文件数。
    pub copied: u64,
    /// 失败的文件数。
    pub failed: u64,
    /// 是否因取消而提前结束。
    pub cancelled: bool,
    /// 最近一次失败的错误文本。
    pub last_error: Option<String>,
}

/// 单个复制任务的终态（批次 87）：把并发队列的结果归因回各自的顶层条目。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum CopyTaskOutcome {
    /// 因取消未能开始执行。
    #[default]
    NotStarted,
    /// 复制成功。
    Copied,
    /// 复制失败，携带 `destination: error` 文本。
    Failed(String),
}

enum QueueEvent {
    Copied(String),
    Failed(String),
}

#[allow(clippy::too_many_arguments)]
fn run_one_task(
    task: &CopyTask,
    task_index: usize,
    tx: &mpsc::Sender<QueueEvent>,
    copy_file: fn(&Path, &Path) -> std::io::Result<u64>,
    done: &AtomicU64,
    failed: &AtomicU64,
    last_error: &Mutex<Option<String>>,
    outcomes: &Mutex<Vec<CopyTaskOutcome>>,
) {
    match copy_file(&task.source, &task.destination) {
        Ok(_) => {
            done.fetch_add(1, Ordering::Relaxed);
            if let Ok(mut slots) = outcomes.lock() {
                if let Some(slot) = slots.get_mut(task_index) {
                    *slot = CopyTaskOutcome::Copied;
                }
            }
            let _ = tx.send(QueueEvent::Copied(task.relative.clone()));
        }
        Err(error) => {
            failed.fetch_add(1, Ordering::Relaxed);
            let message = format!("{}: {}", task.destination.display(), error);
            if let Ok(mut slot) = last_error.lock() {
                *slot = Some(message.clone());
            }
            if let Ok(mut slots) = outcomes.lock() {
                if let Some(slot) = slots.get_mut(task_index) {
                    *slot = CopyTaskOutcome::Failed(message.clone());
                }
            }
            let _ = tx.send(QueueEvent::Failed(message));
        }
    }
}

fn should_emit(last_items: u64, done: u64, last_emit: &Instant) -> bool {
    let first_item = last_items == 0 && done > 0;
    let item_gate = done.saturating_sub(last_items) >= PROGRESS_ITEM_INTERVAL;
    let time_gate = last_emit.elapsed() >= PROGRESS_INTERVAL;
    first_item || item_gate || time_gate
}

/// 执行一批文件复制任务，同时返回每个任务各自的终态（批次 87）。
///
/// 与 [`run_copy_queue`] 的区别只在于额外返回按任务下标对齐的 [`CopyTaskOutcome`]：
/// 调用方据此把并发队列的结果归因回各自的顶层条目（成功 / 失败 / 因取消未开始）。
///
/// - `copy_file`：实际执行单个文件复制的函数（由调用方传入，通常是
///   `file_operations::copy_file_resilient` 的包装）。
/// - `on_progress`：只在调用线程上被调用；按 100ms / 500 条目节流，并且在结束时
///   补发一次最终进度（`done == total` 时必然发出）。
pub fn run_copy_queue_tracked(
    tasks: &[CopyTask],
    cancel: Option<&AtomicBool>,
    copy_file: fn(&Path, &Path) -> std::io::Result<u64>,
    on_progress: &mut dyn FnMut(CopyProgress),
) -> (CopyQueueOutcome, Vec<CopyTaskOutcome>) {
    let total = tasks.len() as u64;
    if tasks.is_empty() {
        return (CopyQueueOutcome::default(), Vec::new());
    }

    let mut small_indices: Vec<usize> = Vec::new();
    let mut large_indices: Vec<usize> = Vec::new();
    for (index, task) in tasks.iter().enumerate() {
        match lane_for_size(task.size) {
            CopyLane::Small => small_indices.push(index),
            CopyLane::Large => large_indices.push(index),
        }
    }

    let has_large = !large_indices.is_empty();
    let small_workers = worker_count_for(small_indices.len(), has_large);

    let done = AtomicU64::new(0);
    let failed = AtomicU64::new(0);
    let cancelled = AtomicBool::new(false);
    let next_small = AtomicUsize::new(0);
    let last_error: Mutex<Option<String>> = Mutex::new(None);
    let outcomes: Mutex<Vec<CopyTaskOutcome>> =
        Mutex::new(vec![CopyTaskOutcome::NotStarted; tasks.len()]);

    let (tx, rx) = mpsc::channel::<QueueEvent>();

    let mut last_emit = Instant::now();
    let mut last_items: u64 = 0;
    let mut last_relative = String::new();
    let mut reported_done: u64 = 0;

    std::thread::scope(|scope| {
        let done_ref = &done;
        let failed_ref = &failed;
        let cancelled_ref = &cancelled;
        let next_small_ref = &next_small;
        let last_error_ref = &last_error;
        let outcomes_ref = &outcomes;

        if small_workers > 0 && !small_indices.is_empty() {
            let small_indices = &small_indices;
            for _ in 0..small_workers {
                let tx = tx.clone();
                scope.spawn(move || loop {
                    if cancel.map(|flag| flag.load(Ordering::Relaxed)).unwrap_or(false) {
                        cancelled_ref.store(true, Ordering::Relaxed);
                        break;
                    }
                    let slot = next_small_ref.fetch_add(1, Ordering::Relaxed);
                    let Some(&task_index) = small_indices.get(slot) else {
                        break;
                    };
                    run_one_task(
                        &tasks[task_index],
                        task_index,
                        &tx,
                        copy_file,
                        done_ref,
                        failed_ref,
                        last_error_ref,
                        outcomes_ref,
                    );
                });
            }
        }

        if has_large {
            let tx = tx.clone();
            let large_indices = &large_indices;
            scope.spawn(move || {
                for &task_index in large_indices {
                    if cancel.map(|flag| flag.load(Ordering::Relaxed)).unwrap_or(false) {
                        cancelled_ref.store(true, Ordering::Relaxed);
                        break;
                    }
                    run_one_task(
                        &tasks[task_index],
                        task_index,
                        &tx,
                        copy_file,
                        done_ref,
                        failed_ref,
                        last_error_ref,
                        outcomes_ref,
                    );
                }
            });
        }

        // 丢掉主线程的发送端，工作线程全部退出后 rx 才能收到 Disconnected。
        drop(tx);

        let emit = |done_now: u64,
                    last_relative: &str,
                    last_emit: &mut Instant,
                    last_items: &mut u64,
                    reported_done: &mut u64,
                    on_progress: &mut dyn FnMut(CopyProgress)| {
            *last_emit = Instant::now();
            *last_items = done_now;
            *reported_done = done_now;
            on_progress(CopyProgress {
                done: done_now,
                total,
                last_relative: last_relative.to_string(),
            });
        };

        loop {
            match rx.recv_timeout(PROGRESS_INTERVAL) {
                Ok(QueueEvent::Copied(relative)) => {
                    last_relative = relative;
                    let done_now = done.load(Ordering::Relaxed);
                    if should_emit(last_items, done_now, &last_emit) {
                        emit(
                            done_now,
                            &last_relative,
                            &mut last_emit,
                            &mut last_items,
                            &mut reported_done,
                            on_progress,
                        );
                    }
                }
                Ok(QueueEvent::Failed(message)) => {
                    last_relative = message;
                    let done_now = done.load(Ordering::Relaxed);
                    if should_emit(last_items, done_now, &last_emit) {
                        emit(
                            done_now,
                            &last_relative,
                            &mut last_emit,
                            &mut last_items,
                            &mut reported_done,
                            on_progress,
                        );
                    }
                }
                Err(RecvTimeoutError::Timeout) => {
                    let done_now = done.load(Ordering::Relaxed);
                    if done_now > last_items && should_emit(last_items, done_now, &last_emit) {
                        emit(
                            done_now,
                            &last_relative,
                            &mut last_emit,
                            &mut last_items,
                            &mut reported_done,
                            on_progress,
                        );
                    }
                }
                Err(RecvTimeoutError::Disconnected) => break,
            }
        }
    });

    let done_now = done.load(Ordering::Relaxed);
    if done_now != reported_done {
        on_progress(CopyProgress {
            done: done_now,
            total,
            last_relative,
        });
    }

    let failed_now = failed.load(Ordering::Relaxed);
    let last_error_now = last_error.into_inner().ok().flatten();
    let outcomes_now = outcomes
        .into_inner()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    (
        CopyQueueOutcome {
            copied: done_now,
            failed: failed_now,
            cancelled: cancelled.load(Ordering::Relaxed),
            last_error: last_error_now,
        },
        outcomes_now,
    )
}

/// 执行一批文件复制任务（不关心逐任务终态时的薄封装）。
pub fn run_copy_queue(
    tasks: &[CopyTask],
    cancel: Option<&AtomicBool>,
    copy_file: fn(&Path, &Path) -> std::io::Result<u64>,
    on_progress: &mut dyn FnMut(CopyProgress),
) -> CopyQueueOutcome {
    run_copy_queue_tracked(tasks, cancel, copy_file, on_progress).0
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::sync::atomic::AtomicUsize;
    use std::sync::Arc;

    fn plain_copy(source: &Path, destination: &Path) -> std::io::Result<u64> {
        fs::copy(source, destination)
    }

    #[test]
    fn lane_threshold_puts_large_files_on_single_stream() {
        assert_eq!(
            lane_for_size(LARGE_FILE_THRESHOLD_BYTES - 1),
            CopyLane::Small
        );
        assert_eq!(lane_for_size(LARGE_FILE_THRESHOLD_BYTES), CopyLane::Large);
        assert_eq!(lane_for_size(0), CopyLane::Small);
    }

    #[test]
    fn worker_count_is_bounded_and_gives_a_slot_to_the_large_lane() {
        assert_eq!(worker_count_for(0, false), 0);
        assert_eq!(worker_count_for(0, true), 0);
        assert_eq!(worker_count_for(1, false), 1);
        assert_eq!(worker_count_for(1, true), 1);
        assert_eq!(worker_count_for(10, false), MAX_COPY_WORKERS);
        assert_eq!(worker_count_for(10, true), MAX_COPY_WORKERS - 1);
    }

    #[test]
    fn copies_small_and_large_tasks_and_records_failures() {
        let dir = tempfile::tempdir().unwrap();
        let source_dir = dir.path().join("src");
        let dest_dir = dir.path().join("dst");
        fs::create_dir_all(&source_dir).unwrap();
        fs::create_dir_all(&dest_dir).unwrap();

        let mut tasks = Vec::new();
        let mut expected = Vec::new();
        for index in 0..24u32 {
            let name = format!("small-{:02}.txt", index);
            let source = source_dir.join(&name);
            let destination = dest_dir.join(&name);
            fs::write(&source, format!("payload-{}", index)).unwrap();
            expected.push((destination.clone(), format!("payload-{}", index)));
            tasks.push(CopyTask {
                source,
                destination,
                size: 16,
                relative: name,
            });
        }

        // 一个「大文件」任务（测试里用普通文件冒充，车道只由 size 字段决定）
        let large_source = source_dir.join("large.bin");
        let large_dest = dest_dir.join("large.bin");
        fs::write(&large_source, vec![7u8; 4096]).unwrap();
        tasks.push(CopyTask {
            source: large_source,
            destination: large_dest.clone(),
            size: LARGE_FILE_THRESHOLD_BYTES,
            relative: "large.bin".to_string(),
        });
        expected.push((large_dest, String::new()));

        // 一个必定失败的任务：目标父目录不存在
        tasks.push(CopyTask {
            source: source_dir.join("small-00.txt"),
            destination: dest_dir.join("missing-parent").join("nope.txt"),
            size: 16,
            relative: "nope.txt".to_string(),
        });

        let mut progress_events: Vec<CopyProgress> = Vec::new();
        let outcome = run_copy_queue(&tasks, None, plain_copy, &mut |progress| {
            progress_events.push(progress);
        });

        assert_eq!(outcome.copied, 25);
        assert_eq!(outcome.failed, 1);
        assert!(!outcome.cancelled);
        assert!(outcome.last_error.is_some());

        for (destination, payload) in &expected {
            let bytes = fs::read(destination).unwrap();
            if payload.is_empty() {
                assert_eq!(bytes.len(), 4096);
            } else {
                assert_eq!(String::from_utf8(bytes).unwrap(), *payload);
            }
        }

        assert_eq!(progress_events.last().map(|p| p.done), Some(25));
        assert!(progress_events.iter().all(|p| p.total == 26));
        let mut previous = 0u64;
        for event in &progress_events {
            assert!(event.done >= previous, "progress must be monotonic");
            previous = event.done;
        }
    }

    #[test]
    fn cancellation_before_start_copies_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("a.txt");
        let destination = dir.path().join("b.txt");
        fs::write(&source, "hello").unwrap();
        let tasks = vec![CopyTask {
            source,
            destination: destination.clone(),
            size: 5,
            relative: "a.txt".to_string(),
        }];
        let cancel = AtomicBool::new(true);
        let mut events = 0usize;
        let outcome = run_copy_queue(&tasks, Some(&cancel), plain_copy, &mut |_| {
            events += 1;
        });
        assert!(outcome.cancelled);
        assert_eq!(outcome.copied, 0);
        assert!(!destination.exists());
        let _ = events;
    }

    #[test]
    fn progress_is_throttled_and_final_event_reports_total() {
        let dir = tempfile::tempdir().unwrap();
        let source_dir = dir.path().join("src");
        let dest_dir = dir.path().join("dst");
        fs::create_dir_all(&source_dir).unwrap();
        fs::create_dir_all(&dest_dir).unwrap();

        let mut tasks = Vec::new();
        for index in 0..1200u32 {
            let name = format!("f{:04}", index);
            let source = source_dir.join(&name);
            fs::write(&source, "x").unwrap();
            tasks.push(CopyTask {
                source,
                destination: dest_dir.join(&name),
                size: 1,
                relative: name,
            });
        }

        let mut events: Vec<CopyProgress> = Vec::new();
        let outcome = run_copy_queue(&tasks, None, plain_copy, &mut |progress| {
            events.push(progress);
        });

        assert_eq!(outcome.copied, 1200);
        assert_eq!(outcome.failed, 0);
        assert_eq!(events.last().map(|p| p.done), Some(1200));
        // 第一条目立刻发一次 + 每 500 条目一道闸 + 收尾补发；
        // 绝不应该接近逐条目 1200 次。
        assert!(events.len() >= 2, "expected at least first + final emit");
        assert!(
            events.len() < 100,
            "progress should be throttled, got {} events",
            events.len()
        );
    }

    static SLOW_COPY_CALLS: AtomicUsize = AtomicUsize::new(0);

    fn slow_copy(source: &Path, destination: &Path) -> std::io::Result<u64> {
        SLOW_COPY_CALLS.fetch_add(1, Ordering::Relaxed);
        std::thread::sleep(Duration::from_millis(4));
        fs::copy(source, destination)
    }

    #[test]
    fn cancellation_mid_run_stops_before_all_tasks() {
        SLOW_COPY_CALLS.store(0, Ordering::Relaxed);
        let dir = tempfile::tempdir().unwrap();
        let source_dir = dir.path().join("src");
        let dest_dir = dir.path().join("dst");
        fs::create_dir_all(&source_dir).unwrap();
        fs::create_dir_all(&dest_dir).unwrap();

        let mut tasks = Vec::new();
        for index in 0..600u32 {
            let name = format!("f{:04}", index);
            let source = source_dir.join(&name);
            fs::write(&source, "x").unwrap();
            tasks.push(CopyTask {
                source,
                destination: dest_dir.join(&name),
                size: 1,
                relative: name,
            });
        }

        let cancel = Arc::new(AtomicBool::new(false));
        let cancel_setter = Arc::clone(&cancel);
        let setter = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(80));
            cancel_setter.store(true, Ordering::Relaxed);
        });

        let outcome = run_copy_queue(&tasks, Some(&cancel), slow_copy, &mut |_| {});
        let _ = setter.join();

        assert!(outcome.cancelled);
        assert!(
            outcome.copied < 600,
            "expected early stop, copied {}",
            outcome.copied
        );
        assert!(outcome.copied > 0);
    }
}
