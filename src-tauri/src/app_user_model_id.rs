// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! 显式设置进程的 AppUserModelID（AUMID）。
//!
//! FORK-MODIFICATION (2026-12-18)：修「任务栏出现两个 FluxFile 图标」。
//!
//! 故障链（用户 2026-12-18 报的现象：固定了图标，开机自动打开的那个却另出一个图标）：
//!
//!   1. NSIS 安装器给开始菜单 / 桌面快捷方式写了**显式** AUMID
//!      （`SetLnkAppUserModelId` 宏，写进去的值就是 `com.fluxfile.app`）；
//!   2. 程序本体**从不**调用 `SetCurrentProcessExplicitAppUserModelID`；
//!   3. 于是「从快捷方式启动」的进程会继承快捷方式的 AUMID，
//!      而「按路径启动」的进程（开机时被 Folder shell 处理器经启动器拉起的那一个）
//!      拿到的是按 exe 路径推导出来的**隐式** AUMID；
//!   4. 任务栏按 AUMID 分组 ⇒ 固定项与运行窗口分成两个按钮 ⇒ 重复图标。
//!
//! 证据：`%APPDATA%\...\TaskBar\FluxFile.lnk`（固定项）里的 AUMID 是
//! `com.fluxfile.app`，而开机自动打开的实例的 AUMID 不是它。
//!
//! ⇒ 这里给进程补上**同一个** AUMID，让「按路径启动」与「从快捷方式启动」
//! 落到同一组，任务栏只剩一个图标。
//!
//! 必须在**创建窗口之前**调用：任务栏在窗口创建时读取 AUMID。

/// 进程 AUMID。
///
/// **必须与 NSIS 安装器写进快捷方式的 AUMID 逐字一致**，否则分组对不上。
/// 实测安装器写的是 `com.fluxfile.app`（与 Tauri `identifier` 同值）。
pub const APP_USER_MODEL_ID: &str = "com.fluxfile.app";

/// 给当前进程设置显式 AUMID。
///
/// 调用失败（老系统 / 权限）不影响功能，只是任务栏分组退回旧行为，
/// 因此返回值一律忽略。
pub fn apply() {
    #[cfg(windows)]
    {
        use windows::core::PCWSTR;
        use windows::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID;

        let wide: Vec<u16> = APP_USER_MODEL_ID
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();

        // SAFETY: `wide` 是本地 `Vec<u16>`、以 NUL 结尾，
        // 指针在调用期间有效，函数只读取不写入。
        unsafe {
            let _ = SetCurrentProcessExplicitAppUserModelID(PCWSTR(wide.as_ptr()));
        }
    }

    #[cfg(not(windows))]
    {
        let _ = APP_USER_MODEL_ID;
    }
}

#[cfg(test)]
mod tests {
    use super::APP_USER_MODEL_ID;

    /// AUMID 必须与 `tauri.conf.json` 的 `identifier` 逐字一致。
    ///
    /// NSIS 安装器把 identifier 写进开始菜单 / 桌面快捷方式的 AUMID
    /// （实测 `FluxFile.lnk` 里的 AUMID 就是 `com.fluxfile.app`），
    /// 进程侧要跟它对齐，两个图标才会归到任务栏的同一组。
    #[test]
    fn app_user_model_id_matches_tauri_identifier() {
        let config = include_str!("../tauri.conf.json");

        assert!(
            config.contains(&format!("\"identifier\": \"{}\"", APP_USER_MODEL_ID)),
            "AUMID ({}) 与 tauri.conf.json 的 identifier 不一致：改了 identifier 会让任务栏分组对不上",
            APP_USER_MODEL_ID,
        );
    }
}
