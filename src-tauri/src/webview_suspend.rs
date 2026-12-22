// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! 托盘隐藏时挂起主窗口 WebView2，降低后台常驻内存。
//!
//! FORK-MODIFICATION 2026-12-22（B117）：主窗口隐藏到托盘后，WebView2 的渲染进程
//! 仍会常驻并占用数百 MB。WebView2 提供 `ICoreWebView2_3::TrySuspend` / `Resume`：
//! 挂起后渲染进程与 JS 堆会被释放，只在显示前恢复。
//!
//! 关键约束：`TrySuspend` 要求 webview **不可见**。而 Tauri 的 `window.hide()`
//! 只隐藏宿主窗口，不会把 `ICoreWebView2Controller::IsVisible` 置 false
//! （tauri-runtime-wry 的 `WindowMessage::Show/Hide` 只调 tao 的 `set_visible`）⇒
//! 这里必须显式 `SetIsVisible(false)`；恢复时先 `Resume()` 再 `SetIsVisible(true)`。

use tauri::{AppHandle, Manager, Runtime};

use crate::webview_guard_runtime;

/// 挂起主窗口的 WebView2（托盘隐藏时调用）。
pub fn suspend_main_webview<R: Runtime>(app: &AppHandle<R>) {
    // 先让看门狗进入「跳过判定」状态，避免挂起期间进程/心跳变化被误判成崩溃。
    if !webview_guard_runtime::set_main_suspended(app, true) {
        return;
    }

    let Some(window) = app.get_webview_window("main") else {
        log::warn!("webview suspend: main window not found, skip suspend");
        return;
    };

    let result = window.with_webview(|platform_webview| {
        #[cfg(windows)]
        unsafe {
            use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_3;
            use webview2_com::TrySuspendCompletedHandler;
            use webview_com_bindings_core::Interface;

            let controller = platform_webview.controller();
            if let Err(error) = controller.SetIsVisible(false) {
                log::warn!("webview suspend: SetIsVisible(false) failed: {error}");
            }
            let Ok(core) = controller.CoreWebView2() else {
                log::warn!("webview suspend: CoreWebView2 unavailable");
                return;
            };
            let Ok(core3) = core.cast::<ICoreWebView2_3>() else {
                log::warn!("webview suspend: ICoreWebView2_3 unavailable");
                return;
            };
            let handler = TrySuspendCompletedHandler::create(Box::new(move |result, suspended| {
                match result {
                    Ok(()) => {
                        log::info!("webview suspend: TrySuspend completed, suspended={suspended}")
                    }
                    Err(error) => {
                        log::warn!("webview suspend: TrySuspend failed: {error}")
                    }
                }
                Ok(())
            }));
            if let Err(error) = core3.TrySuspend(&handler) {
                log::warn!("webview suspend: TrySuspend call failed: {error}");
            }
        }
        #[cfg(not(windows))]
        let _ = &platform_webview;
    });

    if let Err(error) = result {
        log::warn!("webview suspend: with_webview failed: {error}");
    }
}

/// 恢复主窗口的 WebView2（托盘唤起 / 窗口显示前调用）。
pub fn resume_main_webview<R: Runtime>(app: &AppHandle<R>) {
    // 未处于挂起状态时直接返回：既保证状态机幂等，也避免每次唤起都做无用 COM 调用。
    if !webview_guard_runtime::set_main_suspended(app, false) {
        return;
    }

    let Some(window) = app.get_webview_window("main") else {
        log::warn!("webview resume: main window not found, skip resume");
        return;
    };

    let result = window.with_webview(|platform_webview| {
        #[cfg(windows)]
        unsafe {
            use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_3;
            use webview_com_bindings_core::Interface;

            let controller = platform_webview.controller();
            let Ok(core) = controller.CoreWebView2() else {
                log::warn!("webview resume: CoreWebView2 unavailable");
                return;
            };
            let Ok(core3) = core.cast::<ICoreWebView2_3>() else {
                log::warn!("webview resume: ICoreWebView2_3 unavailable");
                return;
            };
            if let Err(error) = core3.Resume() {
                log::warn!("webview resume: Resume failed: {error}");
            }
            if let Err(error) = controller.SetIsVisible(true) {
                log::warn!("webview resume: SetIsVisible(true) failed: {error}");
            }
            log::info!("webview resume: main webview resumed");
        }
        #[cfg(not(windows))]
        let _ = &platform_webview;
    });

    if let Err(error) = result {
        log::warn!("webview resume: with_webview failed: {error}");
    }
}
