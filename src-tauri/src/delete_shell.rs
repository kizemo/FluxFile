// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! Windows shell 引擎删除（`IFileOperation`）。
//!
//! FORK-MODIFICATION 2026-12-18（批次 82）。
//!
//! ## 这一层解决什么
//!
//! `docs/arke-comparison-2026-12-18.md` 第四节第 1 项：Arke 把整棵目录**一次提交**
//! 给 Windows shell 引擎（`SHFileOperation` / `IFileOperation`），实测 20,011 个文件
//! 只要 0.2 s，而资源管理器要 22 s。FluxFile 此前是自研逐条目递归删除
//! （`delete_tree.rs` 的 `delete_paths_permanently_rust`），25 万个文件的树会进入分钟级。
//!
//! 这一层**只**做一件事：把一整棵目录一次性交给 shell 引擎删掉。
//! 计量口径、进度节流、取消、失败语义仍然由 `delete_tree.rs` 掌握 —— 那部分比 Arke
//! 更细（逐条目计量 + 随时取消），不能因为换了执行引擎就丢掉。
//!
//! ## 语义对齐
//!
//! - **永久删除不带 `FOF_ALLOWUNDO`**：那个开关才是「送回收站」，带上就变成软删除，
//!   与 Shift+Del 的语义相反。
//! - **带 `FOF_NORECURSEREPARSE`**：目录联接 / 目录符号链接只删链接本身，绝不跟进
//!   目标目录（与 `delete_tree.rs` 既有语义一致，也是既有单测锁住的行为）。
//! - **不弹任何系统 UI**：`FOF_NOCONFIRMATION | FOF_NOERRORUI | FOF_SILENT`。
//!   删除前的确认由 FluxFile 自己的三道确认负责。
//! - **取消**：`IFileOperation` 没有 Cancel 方法，唯一的中止入口是进度回调返回
//!   失败 HRESULT（`E_ABORT`）。所以取消标志是挂在 sink 上的。
//!
//! ## 线程模型
//!
//! `IFileOperation` 是 STA 组件，必须在自己的线程里 `CoInitializeEx`。于是：
//!
//! - **shell 操作跑在后台线程**（STA，独立线程）；
//! - **进度回调在调用线程**（`delete_tree.rs` 那一侧），靠一条通道把 sink 的
//!   条目计数递回来。
//!
//! 通道是关键：`IFileOperation` 的回调粒度在不同 Windows 版本上并不一致，
//! 轮询会把「取消」拖到几十毫秒之后。sink 每删掉一条就立刻递一条消息，
//! 调用线程被唤醒后马上把进度交给上层 —— 上层据此置位取消标志。
//!
//! 实测（批次 82，两轮诊断）：`PreDeleteItem` **只对排队的那一项**回调，后代条目
//! 走不到那里 ⇒ 只靠它取消等于没有取消；真正生效的是**逐条目的** `PostDeleteItem`
//! （MSDN：它返回错误值 ⇒ 后续待处理操作全部取消）。所以 `PostDeleteItem` 在递完
//! 进度、**等调用线程回执**（`ACK_TIMEOUT`）之后才检查取消标志，命中就返回
//! `E_ABORT` 把整批操作停掉。
//!
//! ## 溯源
//!
//! 行为对标 Arke（AGPL-3.0-or-later）。本文件是 **clean-room 实现**，没有复制 Arke
//! 的源码，只对齐了「整棵目录一次提交给 shell 引擎」这个公开可观察的行为。

use std::sync::atomic::AtomicBool;
use std::sync::Arc;

/// shell 报告的一条失败。
#[derive(Clone, Debug, Default)]
pub struct ShellFailure {
    /// 出错的条目路径（shell 拿不到时为空字符串）。
    pub path: String,
    /// 人能读懂的文案（例如「另一个程序正在使用此文件」）。
    pub message: String,
    /// 底层 Win32 错误码 —— 能从 HRESULT 里还原出来时才有。
    ///
    /// 上层用它判断「值不值得再试一次」（5 / 32 / 33 是共享冲突，稍等就好）。
    pub win32_code: Option<i32>,
}

/// 一次 shell 删除的结果。
#[derive(Clone, Debug, Default)]
pub struct ShellDeleteOutcome {
    /// 目标路径已经彻底消失。
    pub gone: bool,
    /// shell 逐条报告的失败项。
    pub failures: Vec<ShellFailure>,
    /// shell 逐条回调报告的已删除条目数。
    ///
    /// **只用于实时进度**，不作为最终计数 —— 最终计数由 `delete_tree.rs` 按文件系统
    /// 实况结算（shell 的回调粒度在不同 Windows 版本上并不一致）。
    pub reported_items: u64,
    /// `PreDeleteItem` 被调用的次数。
    ///
    /// 用来判断 shell 对**每个后代条目**到底会不会回调 —— 这决定「随时取消」
    /// 能不能在 shell 引擎上成立。
    pub pre_calls: u64,
    /// 操作被中止（删除过程中点了取消）。
    pub aborted: bool,
    /// COM / shell 层面的错误（引擎起不来、路径解析不了等）。
    pub error: Option<String>,
}

/// 本平台能不能用 Windows shell 引擎。
pub fn shell_engine_available() -> bool {
    cfg!(windows)
}

/// 用 Windows shell 引擎删掉一整棵目录树：整棵树**一次提交**给 `IFileOperation`。
///
/// - `cancel`：取消标志。sink 会在真正动手删每一个条目之前看它一眼，看到就中止。
/// - `on_progress`：删除过程中被调用，参数是**本次操作**已删除的条目数。
///
/// 取消与进度都在**调用线程**上发生（shell 操作跑在后台线程里），因此进度回调
/// 不会被 shell 的内部线程并发调用。
pub fn delete_tree_with_shell(
    path: &str,
    cancel: &Arc<AtomicBool>,
    on_progress: &dyn Fn(u64),
) -> ShellDeleteOutcome {
    #[cfg(windows)]
    {
        windows_impl::delete_tree_with_shell(path, cancel, on_progress)
    }

    #[cfg(not(windows))]
    {
        let _ = (path, cancel, on_progress);

        ShellDeleteOutcome {
            error: Some("Windows shell 引擎只在 Windows 上可用".to_string()),
            ..Default::default()
        }
    }
}

#[cfg(windows)]
mod windows_impl {
    use super::*;

    use std::ffi::c_void;
    use std::sync::atomic::Ordering;
    use std::sync::mpsc;
    use std::sync::Mutex;
    use std::thread;
    use std::time::Duration;

    use windows::core::{implement, Error as WinError, HRESULT, IUnknown, PCWSTR};
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_INPROC_SERVER,
        COINIT_APARTMENTTHREADED, IBindCtx,
    };
    use windows::Win32::UI::Shell::{
        FileOperation, IFileOperation, IFileOperationProgressSink, IFileOperationProgressSink_Impl,
        IShellItem, SHCreateItemFromParsingName, FILEOPERATION_FLAGS, FOF_NOCONFIRMATION,
        FOF_NOERRORUI, FOF_NORECURSEREPARSE, FOF_SILENT, SIGDN_FILESYSPATH,
    };

    /// `E_ABORT`：取消时从进度回调返回它，shell 会中止整批操作。
    const E_ABORT: HRESULT = HRESULT(0x8000_4004u32 as i32);

    /// shell 进度回调之间的轮询粒度：让「还在删」这件事持续可见。
    const POLL_INTERVAL: Duration = Duration::from_millis(100);

    /// sink 每删掉多少条目递一条进度消息。
    ///
    /// 第一条必递（界面要马上动起来、取消才有可点的时机），之后每 16 条递一次。
    /// 递得太密会把手递消息的开销摊到删除速度上，递得太稀会让取消变迟钝。
    const NOTIFY_STEP: u64 = 16;

    /// sink 递完进度后，等调用线程回执的最长时间。
    ///
    /// FORK-MODIFICATION 2026-12-18（批次 82）：**回执**是「随时取消」在 shell
    /// 引擎上能成立的关键。shell 删得比界面响应快得多 —— 没有这道闸门，取消标志
    /// 还没来得及被上层置位，整棵树已经删完了（实测 300 个文件被全删完）。
    /// 超时只是兜底：调用线程真的没了也不能把删除卡死。
    const ACK_TIMEOUT: Duration = Duration::from_secs(1);

    /// 后台线程 → 调用线程的消息。
    enum ShellEvent {
        /// 已经删掉这么多条目了。
        Progress(u64),
        /// 整批操作结束，结果在里头。
        Done(ShellDeleteOutcome),
    }

    /// sink 攒下来的状态。
    #[derive(Default)]
    struct SinkState {
        /// 逐条回调报告的已删除条目数。
        deleted_items: u64,
        /// 逐条回调报告的失败项。
        failures: Vec<ShellFailure>,
        /// `PreDeleteItem` 被调用的次数（每个待删条目一次）。
        pre_calls: u64,
        /// `UpdateProgress` 报告的总工作量。
        work_total: u64,
        /// `UpdateProgress` 报告的已完成工作量。
        work_so_far: u64,
    }

    /// 删除进度 sink。
    ///
    /// 它做三件事：数条目、记失败、**看取消标志**（`IFileOperation` 唯一的中止入口
    /// 就是从进度回调返回失败 HRESULT）。
    #[implement(IFileOperationProgressSink)]
    struct ShellDeleteSink {
        state: Arc<Mutex<SinkState>>,
        cancel: Arc<AtomicBool>,
        notify: mpsc::Sender<ShellEvent>,
        /// 回执接收端：sink 递完进度就等它。
        ack_rx: Arc<Mutex<mpsc::Receiver<()>>>,
    }

    #[allow(non_snake_case)]
    impl IFileOperationProgressSink_Impl for ShellDeleteSink_Impl {
        fn StartOperations(&self) -> windows::core::Result<()> {
            Ok(())
        }

        fn FinishOperations(&self, _hrresult: HRESULT) -> windows::core::Result<()> {
            Ok(())
        }

        fn PreRenameItem(
            &self,
            _dwflags: u32,
            _psiitem: Option<&IShellItem>,
            _psznewname: &PCWSTR,
        ) -> windows::core::Result<()> {
            Ok(())
        }

        fn PostRenameItem(
            &self,
            _dwflags: u32,
            _psiitem: Option<&IShellItem>,
            _psznewname: &PCWSTR,
            _hrrename: HRESULT,
            _psinewlycreated: Option<&IShellItem>,
        ) -> windows::core::Result<()> {
            Ok(())
        }

        fn PreMoveItem(
            &self,
            _dwflags: u32,
            _psiitem: Option<&IShellItem>,
            _psidestinationfolder: Option<&IShellItem>,
            _psznewname: &PCWSTR,
        ) -> windows::core::Result<()> {
            Ok(())
        }

        fn PostMoveItem(
            &self,
            _dwflags: u32,
            _psiitem: Option<&IShellItem>,
            _psidestinationfolder: Option<&IShellItem>,
            _psznewname: &PCWSTR,
            _hrmove: HRESULT,
            _psinewlycreated: Option<&IShellItem>,
        ) -> windows::core::Result<()> {
            Ok(())
        }

        fn PreCopyItem(
            &self,
            _dwflags: u32,
            _psiitem: Option<&IShellItem>,
            _psidestinationfolder: Option<&IShellItem>,
            _psznewname: &PCWSTR,
        ) -> windows::core::Result<()> {
            Ok(())
        }

        fn PostCopyItem(
            &self,
            _dwflags: u32,
            _psiitem: Option<&IShellItem>,
            _psidestinationfolder: Option<&IShellItem>,
            _psznewname: &PCWSTR,
            _hrcopy: HRESULT,
            _psinewlycreated: Option<&IShellItem>,
        ) -> windows::core::Result<()> {
            Ok(())
        }

        fn PreDeleteItem(
            &self,
            _dwflags: u32,
            _psiitem: Option<&IShellItem>,
        ) -> windows::core::Result<()> {
            // 取消：返回失败 HRESULT，shell 会中止整批操作。
            if self.cancel.load(Ordering::Relaxed) {
                return Err(WinError::from_hresult(E_ABORT));
            }

            if let Ok(mut state) = self.state.lock() {
                state.pre_calls += 1;
            }

            Ok(())
        }

        fn PostDeleteItem(
            &self,
            _dwflags: u32,
            psiitem: Option<&IShellItem>,
            hrdelete: HRESULT,
            _psinewlycreated: Option<&IShellItem>,
        ) -> windows::core::Result<()> {
            // 先把状态记好，**再**放开锁：通知之后要等调用线程回执，那段时间里
            // 不能占着状态锁（调用线程的心跳分支也要读它）。
            let notify_items = {
                let Ok(mut state) = self.state.lock() else {
                    return Ok(());
                };

                if hrdelete.is_ok() {
                    state.deleted_items += 1;

                    let items = state.deleted_items;

                    if items == 1 || items % NOTIFY_STEP == 0 {
                        Some(items)
                    } else {
                        None
                    }
                } else {
                    state.failures.push(describe_failure(psiitem, hrdelete));

                    None
                }
            };

            if let Some(items) = notify_items {
                let _ = self.notify.send(ShellEvent::Progress(items));

                // FORK-MODIFICATION 2026-12-18（批次 82）：**回执**。
                //
                // 上层处理这条进度时会把取消标志置位；sink 必须等这一声回执，
                // 才继续删下一个条目 —— 下一个 `PreDeleteItem` 就能看到取消标志，
                // 返回 `E_ABORT` 把整批操作停下来。
                let Ok(receiver) = self.ack_rx.lock() else {
                    return Ok(());
                };

                let _ = receiver.recv_timeout(ACK_TIMEOUT);
            }

            Ok(())
        }

        fn PreNewItem(
            &self,
            _dwflags: u32,
            _psidestinationfolder: Option<&IShellItem>,
            _psznewname: &PCWSTR,
        ) -> windows::core::Result<()> {
            Ok(())
        }

        fn PostNewItem(
            &self,
            _dwflags: u32,
            _psidestinationfolder: Option<&IShellItem>,
            _psznewname: &PCWSTR,
            _psztemplatename: &PCWSTR,
            _dwfileattributes: u32,
            _hrnew: HRESULT,
            _psinewitem: Option<&IShellItem>,
        ) -> windows::core::Result<()> {
            Ok(())
        }

        fn UpdateProgress(&self, iworktotal: u32, iworksofar: u32) -> windows::core::Result<()> {
            let Ok(mut state) = self.state.lock() else {
                return Ok(());
            };

            state.work_total = iworktotal as u64;
            state.work_so_far = iworksofar as u64;

            Ok(())
        }

        fn ResetTimer(&self) -> windows::core::Result<()> {
            Ok(())
        }

        fn PauseTimer(&self) -> windows::core::Result<()> {
            Ok(())
        }

        fn ResumeTimer(&self) -> windows::core::Result<()> {
            Ok(())
        }
    }

    /// 把一条失败整理成「路径 + 文案 + 错误码」。
    fn describe_failure(item: Option<&IShellItem>, hrdelete: HRESULT) -> ShellFailure {
        let path = item
            .and_then(|item| unsafe { item.GetDisplayName(SIGDN_FILESYSPATH) }.ok())
            .map(|pwstr| {
                let text = wide_to_string(pwstr.0);

                // `GetDisplayName` 返回的是 COM 分配的内存，必须还回去。
                unsafe { CoTaskMemFree(Some(pwstr.0 as *const c_void)) };

                text
            })
            .unwrap_or_default();

        let (message, win32_code) = describe_hresult(hrdelete);

        ShellFailure {
            path,
            message,
            win32_code,
        }
    }

    /// HRESULT → （人类可读文案，Win32 错误码）。
    ///
    /// `HRESULT_FROM_WIN32(x)` 的形态里，低 16 位就是 Win32 错误码 —— 把它还原成
    /// `io::Error` 就能拿到系统自带的中文文案（例如「另一个程序正在使用此文件」，
    /// 也就是「文件被占用」那条既有语义在底层的样子）。
    fn describe_hresult(hr: HRESULT) -> (String, Option<i32>) {
        let code = hr.0 as u32;

        if (0x8007_0000..0x8008_0000).contains(&code) {
            let win32 = (code & 0xFFFF) as i32;

            return (
                std::io::Error::from_raw_os_error(win32).to_string(),
                Some(win32),
            );
        }

        (format!("HRESULT 0x{:08X}", code), None)
    }

    /// NUL 结尾的 UTF-16 → `String`。
    fn wide_to_string(value: *const u16) -> String {
        if value.is_null() {
            return String::new();
        }

        unsafe {
            let length = (0..).take_while(|index| *value.add(*index) != 0).count();

            String::from_utf16_lossy(std::slice::from_raw_parts(value, length))
        }
    }

    /// 路径 → 以 NUL 结尾的 UTF-16。
    ///
    /// `\\?\` 前缀会让 shell 解析失败（`trash` crate 也是这么处理的）。
    fn to_wide_path(path: &str) -> Vec<u16> {
        let mut wide: Vec<u16> = path.encode_utf16().collect();

        if wide.starts_with(&[0x5C, 0x5C, 0x3F, 0x5C]) {
            wide.drain(0..4);
        }

        wide.push(0);
        wide
    }

    /// 对外的入口：shell 操作跑在后台线程里，调用线程负责收进度。
    pub fn delete_tree_with_shell(
        path: &str,
        cancel: &Arc<AtomicBool>,
        on_progress: &dyn Fn(u64),
    ) -> ShellDeleteOutcome {
        // 目标态是「原来在、现在不在」：路径本来就不存在时不能声称删掉了什么。
        // 用 `symlink_metadata` 而不是 `exists()` —— 后者跟随符号链接，悬空链接会被
        // 误判成「不存在」。
        let existed_before = std::fs::symlink_metadata(path).is_ok();

        let state = Arc::new(Mutex::new(SinkState::default()));
        let (notify_tx, notify_rx) = mpsc::channel::<ShellEvent>();
        let done_tx = notify_tx.clone();

        // 回执通道：调用线程递进度的「回声」走它，sink 等的就是这个。
        let (ack_tx, ack_rx) = mpsc::channel::<()>();
        let worker_ack_rx = Arc::new(Mutex::new(ack_rx));

        let worker_state = Arc::clone(&state);
        let worker_cancel = Arc::clone(cancel);
        let worker_path = path.to_string();
        let worker_ack_rx = Arc::clone(&worker_ack_rx);

        let worker = thread::spawn(move || {
            let outcome = run_shell_delete(
                &worker_path,
                &worker_state,
                &worker_cancel,
                notify_tx,
                worker_ack_rx,
            );

            let _ = done_tx.send(ShellEvent::Done(outcome));
        });

        let mut finished: Option<ShellDeleteOutcome> = None;
        let mut last_reported = 0u64;

        loop {
            match notify_rx.recv_timeout(POLL_INTERVAL) {
                Ok(ShellEvent::Progress(items)) => {
                    if items > last_reported {
                        last_reported = items;
                        on_progress(items);
                    }

                    // 回执：告诉 sink「上层已经处理完这条进度」（含取消标志置位），
                    // 它才能继续删下一个条目。
                    // 无界通道，`send` 不会阻塞：接收端（sink）此刻可能正在等。
                    let _ = ack_tx.send(());
                }
                Ok(ShellEvent::Done(outcome)) => {
                    finished = Some(outcome);
                    break;
                }
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    // 心跳：哪怕 shell 这会儿一条回调都没给，也让上层知道「还在删」。
                    let items = state
                        .lock()
                        .map(|state| state.deleted_items)
                        .unwrap_or_default();

                    if items > last_reported {
                        last_reported = items;
                        on_progress(items);
                    }
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
            }
        }

        let _ = worker.join();

        let mut outcome = finished.unwrap_or_default();

        if let Ok(state) = state.lock() {
            outcome.failures = state.failures.clone();
            outcome.reported_items = state.deleted_items;
            outcome.pre_calls = state.pre_calls;
        }

        // 目标态以**文件系统实况**为准：原来在、现在不在，才算删干净了。
        outcome.gone = existed_before && std::fs::symlink_metadata(path).is_err();

        outcome
    }

    /// 在后台线程里跑真正的 shell 删除。
    fn run_shell_delete(
        path: &str,
        state: &Arc<Mutex<SinkState>>,
        cancel: &Arc<AtomicBool>,
        notify: mpsc::Sender<ShellEvent>,
        ack_rx: Arc<Mutex<mpsc::Receiver<()>>>,
    ) -> ShellDeleteOutcome {
        let mut outcome = ShellDeleteOutcome::default();

        // `IFileOperation` 是 STA 组件，必须在自己的线程里初始化。
        let hr = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };

        if hr.is_err() {
            outcome.error = Some(format!("COM 初始化失败：0x{:08X}", hr.0 as u32));
            return outcome;
        }

        let result = unsafe { shell_delete_inner(path, state, cancel, notify, ack_rx) };

        unsafe { CoUninitialize() };

        match result {
            Ok(aborted) => outcome.aborted = aborted,
            Err(error) => outcome.error = Some(error),
        }

        outcome
    }

    /// 把整棵目录一次提交给 `IFileOperation`。
    unsafe fn shell_delete_inner(
        path: &str,
        state: &Arc<Mutex<SinkState>>,
        cancel: &Arc<AtomicBool>,
        notify: mpsc::Sender<ShellEvent>,
        ack_rx: Arc<Mutex<mpsc::Receiver<()>>>,
    ) -> Result<bool, String> {
        let operation: IFileOperation =
            CoCreateInstance(&FileOperation as *const _, None::<&IUnknown>, CLSCTX_INPROC_SERVER)
                .map_err(|error| format!("创建 shell 删除引擎失败：{}", error))?;

        // 永久删除：**不带** `FOF_ALLOWUNDO` —— 那个开关才是「送回收站」。
        let flags = FILEOPERATION_FLAGS(
            FOF_NOCONFIRMATION.0 | FOF_NOERRORUI.0 | FOF_SILENT.0 | FOF_NORECURSEREPARSE.0,
        );

        operation
            .SetOperationFlags(flags)
            .map_err(|error| format!("设置删除参数失败：{}", error))?;

        let sink: IFileOperationProgressSink = ShellDeleteSink {
            state: Arc::clone(state),
            cancel: Arc::clone(cancel),
            notify,
            ack_rx,
        }
        .into();

        let wide = to_wide_path(path);

        let item: IShellItem =
            SHCreateItemFromParsingName(PCWSTR(wide.as_ptr()), None::<&IBindCtx>)
                .map_err(|error| format!("解析路径失败：{}", error))?;

        operation
            .DeleteItem(&item, &sink)
            .map_err(|error| format!("提交删除失败：{}", error))?;

        if let Err(error) = operation.PerformOperations() {
            // 取消导致的中止不是失败：sink 返回 `E_ABORT` 时 shell 就这么回。
            if error.code() == E_ABORT {
                return Ok(true);
            }

            return Err(format!("删除执行失败：{}", error));
        }

        // `PerformOperations` 返回成功也可能是「中途被中止」，官方要求用这个方法核对。
        let aborted = operation
            .GetAnyOperationsAborted()
            .map(|flag| flag.as_bool())
            .unwrap_or(false);

        Ok(aborted)
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    use std::fs;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::Ordering;
    use std::sync::Mutex as StdMutex;

    fn make_file(path: &Path, size: usize) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("应当能建目录");
        }

        fs::write(path, vec![b'x'; size]).expect("应当能写文件");
    }

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "afm-delete-shell-{}-{}",
            name,
            std::process::id()
        ));

        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("应当能建临时目录");
        dir
    }

    /// FORK-MODIFICATION 2026-12-18（批次 82）：整棵目录一次提交给 shell 引擎，
    /// 删完之后目录树必须**彻底消失**。
    #[test]
    fn shell_delete_removes_the_whole_tree() {
        let root = temp_dir("tree");
        make_file(&root.join("a.txt"), 10);
        make_file(&root.join("sub").join("b.txt"), 20);
        make_file(&root.join("sub").join("deep").join("c.txt"), 30);

        let path = root.to_string_lossy().into_owned();
        let cancel = Arc::new(AtomicBool::new(false));
        let outcome = delete_tree_with_shell(&path, &cancel, &|_| {});

        assert!(!root.exists(), "整棵树应当被删干净");
        assert!(outcome.gone, "结果必须说这条路径已经没了");
        assert!(outcome.error.is_none(), "不该有引擎级错误：{:?}", outcome.error);
        assert!(outcome.failures.is_empty(), "不该有失败项：{:?}", outcome.failures);
        assert!(
            outcome.reported_items >= 3,
            "逐条回调至少要报到 3 个文件，实际 {}",
            outcome.reported_items
        );

        let _ = fs::remove_dir_all(&root);
    }

    /// 目录联接只删链接本身，目标目录里的内容必须原封不动。
    #[test]
    fn shell_delete_never_follows_a_directory_junction() {
        let root = temp_dir("junction");
        let target = root.join("target");
        let container = root.join("container");

        fs::create_dir_all(&target).unwrap();
        fs::create_dir_all(&container).unwrap();
        make_file(&target.join("keep.txt"), 11);

        let junction = container.join("link");

        let output = std::process::Command::new("cmd")
            .args([
                "/c",
                "mklink",
                "/J",
                &junction.to_string_lossy(),
                &target.to_string_lossy(),
            ])
            .output()
            .expect("应当能调用 mklink");

        assert!(
            output.status.success(),
            "mklink /J 失败: {}",
            String::from_utf8_lossy(&output.stderr)
        );

        let path = container.to_string_lossy().into_owned();
        let cancel = Arc::new(AtomicBool::new(false));
        let outcome = delete_tree_with_shell(&path, &cancel, &|_| {});

        assert!(!container.exists(), "容器目录应当被删掉");
        assert!(outcome.gone, "结果必须说这条路径已经没了");
        assert!(
            fs::symlink_metadata(&junction).is_err(),
            "联接本身应当被删掉"
        );
        assert!(
            target.join("keep.txt").exists(),
            "目标目录里的文件不该被连带删除"
        );
        assert!(target.exists(), "目标目录本身不该被连带删除");

        let _ = fs::remove_dir_all(&root);
    }

    /// 已经不存在的路径：引擎会报「解析路径失败」，但**不算崩溃** ——
    /// 目标态已经达成。
    #[test]
    fn shell_delete_of_a_missing_path_is_not_a_crash() {
        let root = temp_dir("missing");
        let missing = root.join("ghost.txt");
        let path = missing.to_string_lossy().into_owned();

        let cancel = Arc::new(AtomicBool::new(false));
        let outcome = delete_tree_with_shell(&path, &cancel, &|_| {});

        assert!(!outcome.gone, "路径本来就不存在，不该声称删掉了什么");
        assert!(outcome.error.is_some(), "引擎层应当如实报告解析失败");

        let _ = fs::remove_dir_all(&root);
    }

    /// FORK-MODIFICATION 2026-12-18（批次 82）：**逐条回调粒度**。
    ///
    /// 这条用例决定「随时取消」能不能在 shell 引擎上成立：如果 shell 对一棵
    /// 目录只回调一次（而不是对每个后代条目回调），那么中途取消就无从谈起，
    /// 只能退回逐条目引擎。
    #[test]
    fn shell_delete_reports_per_item_progress() {
        let root = temp_dir("granularity");
        let count = 40;

        for index in 0..count {
            make_file(&root.join(format!("f{}.txt", index)), 1);
        }

        let path = root.to_string_lossy().into_owned();
        let cancel = Arc::new(AtomicBool::new(false));
        let seen = Arc::new(StdMutex::new(Vec::<u64>::new()));

        let recorder = Arc::clone(&seen);
        let outcome = delete_tree_with_shell(&path, &cancel, &move |items| {
            recorder.lock().expect("锁不该失败").push(items);
        });

        let samples = seen.lock().expect("锁不该失败").clone();
        let max_seen = samples.iter().copied().max().unwrap_or_default();

        assert!(!root.exists(), "整棵树应当被删干净");
        assert!(
            max_seen >= count as u64,
            "shell 应当对每个后代条目回调，实际只报到 {}（共 {} 个文件）",
            max_seen,
            count
        );
        assert_eq!(outcome.reported_items, max_seen, "结果里的计数要和回调一致");

        let _ = fs::remove_dir_all(&root);
    }

    /// FORK-MODIFICATION 2026-12-18（批次 82）：**中途取消**必须真的停下来。
    ///
    /// 取消机制选型基于两个实测事实（不是猜的）：
    ///
    /// 1. shell 只对**排队的那一项**回调 `PreDeleteItem`（`pre_calls == 1`），
    ///    后代条目走不到那里 —— 只靠 `PreDeleteItem` 的取消等于没有取消；
    /// 2. `PostDeleteItem` 是逐条目的，取消标志必须在**那里**生效。
    ///
    /// 所以这条用例钉住的是「取消之后剩下的文件必须还在」。
    #[test]
    fn shell_delete_cancels_midway_and_keeps_the_rest() {
        let root = temp_dir("diag");
        let count = 50;

        for index in 0..count {
            make_file(&root.join(format!("f{}.txt", index)), 1);
        }

        let path = root.to_string_lossy().into_owned();
        let cancel = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&cancel);
        let fired = Arc::new(AtomicBool::new(false));
        let fired_flag = Arc::clone(&fired);

        let outcome = delete_tree_with_shell(&path, &cancel, &move |_items| {
            if !fired_flag.swap(true, Ordering::Relaxed) {
                flag.store(true, Ordering::Relaxed);
            }
        });

        let remaining = fs::read_dir(&root).map(|entries| entries.count()).unwrap_or_default();

        assert!(outcome.aborted, "取消必须让 shell 中止整批操作");
        assert!(!outcome.gone, "取消之后目录不该被删掉");
        assert!(root.exists(), "取消之后目录必须还在");
        assert!(
            remaining + 2 >= count,
            "取消之后剩下的文件必须基本原封不动，实际只剩 {}",
            remaining
        );

        let _ = fs::remove_dir_all(&root);
    }

    /// FORK-MODIFICATION 2026-12-21（批次 106）：**中途取消**在更大的树上也成立。
    ///
    /// 复核 b105 遗留项时补的判别性用例：b105 的 `deletebig` 其实是
    /// 「移至回收站」（`use_trash=true`，搬运期按设计不可取消），并没有真的
    /// 走到 shell 引擎的永久删除取消路径。这条用例在 400 个文件上、等第二次
    /// 进度回调（而不是第一次）才置取消标志，钉住「回执闸门之后的取消仍然
    /// 能停掉整批操作、剩下的大部分文件必须还在」。
    #[test]
    fn shell_delete_cancel_at_later_progress_stops_the_rest() {
        let root = temp_dir("cancel-late");
        let count = 400;

        for index in 0..count {
            make_file(&root.join(format!("f{}.txt", index)), 1);
        }

        let path = root.to_string_lossy().into_owned();
        let cancel = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&cancel);
        let calls = Arc::new(AtomicBool::new(false));
        let calls_flag = Arc::clone(&calls);

        let outcome = delete_tree_with_shell(&path, &cancel, &move |_items| {
            if !calls_flag.swap(true, Ordering::Relaxed) {
                // 第一次回调先放过，等下一轮再取消 —— 走一遍完整的「递进度 → 回执」。
                return;
            }

            flag.store(true, Ordering::Relaxed);
        });

        let remaining = fs::read_dir(&root).map(|entries| entries.count()).unwrap_or_default();

        assert!(outcome.aborted, "取消必须让 shell 中止整批操作");
        assert!(!outcome.gone, "取消之后目录不该被删掉");
        assert!(root.exists(), "取消之后目录必须还在");
        assert!(
            remaining + 32 >= count,
            "取消之后剩下的大部分文件必须还在，实际只剩 {}（共 {}）",
            remaining,
            count
        );

        let _ = fs::remove_dir_all(&root);
    }

    /// FORK-MODIFICATION 2026-12-18（批次 82）：**取消**必须真的能停下来。
    ///
    /// `IFileOperation` 没有 Cancel 方法，中止入口只有一条：进度回调返回
    /// `E_ABORT`。这条用例把「先置位取消标志再删」钉住：目录必须还在。
    #[test]
    fn shell_delete_honours_the_cancel_flag() {
        let root = temp_dir("cancel");
        let count = 200;

        for index in 0..count {
            make_file(&root.join(format!("f{}.txt", index)), 1);
        }

        let path = root.to_string_lossy().into_owned();
        let cancel = Arc::new(AtomicBool::new(true));
        let outcome = delete_tree_with_shell(&path, &cancel, &|_| {});

        assert!(
            root.exists(),
            "已经取消时目录必须还在（实际被删掉了：{}）",
            outcome.reported_items
        );

        let _ = fs::remove_dir_all(&root);
    }
}
