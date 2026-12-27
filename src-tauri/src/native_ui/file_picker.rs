// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
//
// The file picker of the native shell (batch 157).
//
// Slint 1.16 has no built-in file dialog, and the native shell has no
// webview, so the Tauri dialog plugin cannot be used either. The shell
// therefore drives the Windows shell picker (`IFileOpenDialog`) through
// COM directly.
//
// Two rules of this file:
//
// 1. **The dialog runs on its own thread.** `Show` blocks until the user
//    closes the dialog and it owns a modal message loop of its own. The
//    Slint event loop must keep running while it is open, so the picker
//    is called from a worker thread and its result is handed back with
//    `slint::invoke_from_event_loop`.
// 2. **This is the only place that talks to COM for picking.** Everything
//    else in the native shell talks to the filesystem through `std::fs`.
//
// The `windows` crate is a Windows-only dependency of the crate, so the
// platform part of this file is behind `cfg(target_os = "windows")` and
// the other platforms get an explicit "not available" answer instead of
// a silent no-op.

use std::path::PathBuf;

/// What the picker returned.
#[derive(Debug, Clone)]
pub enum PickResult {
    /// The user picked one or more paths.
    Picked(Vec<PathBuf>),
    /// The user closed the dialog without picking anything.
    Cancelled,
}

/// Opens the picker for **files** (the user may pick more than one).
///
/// `owner` is the handle of the window the dialog belongs to, or `0` for
/// no owner at all.
#[cfg(target_os = "windows")]
pub fn pick_files(owner: isize) -> Result<PickResult, String> {
    platform::pick(owner, false)
}

/// Opens the picker for a **directory** (the target of a download).
#[cfg(target_os = "windows")]
pub fn pick_folder(owner: isize) -> Result<PickResult, String> {
    platform::pick(owner, true)
}

/// The other platforms have no picker yet (batch 157 is Windows only).
#[cfg(not(target_os = "windows"))]
pub fn pick_files(_owner: isize) -> Result<PickResult, String> {
    Err("当前平台还没有接入文件选择器。".to_string())
}

/// The other platforms have no picker yet (batch 157 is Windows only).
#[cfg(not(target_os = "windows"))]
pub fn pick_folder(_owner: isize) -> Result<PickResult, String> {
    Err("当前平台还没有接入文件选择器。".to_string())
}

#[cfg(target_os = "windows")]
mod platform {
    use super::PickResult;
    use std::path::PathBuf;
    use windows::core::{GUID, HRESULT, IUnknown, Interface};
    use windows::Win32::Foundation::HWND;
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER,
        COINIT_APARTMENTTHREADED,
    };
    use windows::Win32::UI::Shell::{
        IFileDialog, IFileOpenDialog, FOS_ALLOWMULTISELECT, FOS_FILEMUSTEXIST, FOS_NOCHANGEDIR,
        FOS_PATHMUSTEXIST, FOS_PICKFOLDERS, SIGDN_FILESYSPATH,
    };

    /// `CLSID_FileOpenDialog` — the shell picker.
    ///
    /// The `windows` crate does not export this constant, so the GUID is
    /// written down here: `{DC1C5A9C-E88A-4DDE-A5A1-60F82A20AEF7}`.
    const CLSID_FILE_OPEN_DIALOG: GUID = GUID {
        data1: 0xdc1c5a9c,
        data2: 0xe88a,
        data3: 0x4dde,
        data4: [0xa5, 0xa1, 0x60, 0xf8, 0x2a, 0x20, 0xae, 0xf7],
    };

    /// `ERROR_CANCELLED` as an `HRESULT` — the user closed the dialog.
    const HRESULT_CANCELLED: HRESULT = HRESULT(0x8007_04c7u32 as i32);

    /// `RPC_E_CHANGED_MODE` — COM was already initialized on this thread
    /// with another apartment. The picker still works, but this thread
    /// does not own the apartment and must not uninitialize it.
    const RPC_E_CHANGED_MODE: HRESULT = HRESULT(0x8001_0106u32 as i32);

    pub(super) fn pick(owner: isize, folders: bool) -> Result<PickResult, String> {
        unsafe { pick_inner(owner, folders) }
    }

    /// Initializes COM, opens the dialog and reads the result.
    ///
    /// The apartment is initialized **on the thread that owns the dialog**
    /// — the dialog is a COM object with a message loop of its own.
    unsafe fn pick_inner(owner: isize, folders: bool) -> Result<PickResult, String> {
        let init = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let owns_apartment = if init.is_ok() {
            // S_OK and S_FALSE both mean "COM is up here"; S_FALSE still
            // counts as one reference that has to be released.
            true
        } else if init == RPC_E_CHANGED_MODE {
            false
        } else {
            return Err(format!("无法初始化 COM：{}", init.message()));
        };

        let result = run_picker(owner, folders);

        if owns_apartment {
            CoUninitialize();
        }

        result
    }

    unsafe fn run_picker(owner: isize, folders: bool) -> Result<PickResult, String> {
        let dialog: IFileOpenDialog = CoCreateInstance(
            &CLSID_FILE_OPEN_DIALOG,
            None::<&IUnknown>,
            CLSCTX_INPROC_SERVER,
        )
        .map_err(|error| format!("无法创建文件选择器：{error}"))?;

        // The options of the dialog. A file that does not exist is refused
        // by the shell itself, so the shell never hands back a path that
        // the transfer would have to fail on later.
        let mut options = FOS_PATHMUSTEXIST | FOS_NOCHANGEDIR;
        if folders {
            options |= FOS_PICKFOLDERS;
        } else {
            options |= FOS_ALLOWMULTISELECT | FOS_FILEMUSTEXIST;
        }

        // `Show` and `SetOptions` live on the base interface, so the picker
        // is asked for it explicitly.
        let base: IFileDialog = dialog
            .cast()
            .map_err(|error| format!("无法初始化文件选择器：{error}"))?;
        base.SetOptions(options)
            .map_err(|error| format!("无法设置文件选择器：{error}"))?;

        // The owner of the dialog. A zero handle means "no owner", which
        // makes the shell put the dialog on its own.
        let hwnd = HWND(owner as *mut core::ffi::c_void);

        match base.Show(hwnd) {
            Ok(()) => {}
            Err(error) => {
                if error.code() == HRESULT_CANCELLED {
                    return Ok(PickResult::Cancelled);
                }
                return Err(format!("文件选择器出错：{error}"));
            }
        }

        let items = dialog
            .GetResults()
            .map_err(|error| format!("无法读取所选文件：{error}"))?;
        let count = items
            .GetCount()
            .map_err(|error| format!("无法读取所选文件：{error}"))?;

        let mut paths: Vec<PathBuf> = Vec::new();
        for index in 0..count {
            let item = items
                .GetItemAt(index)
                .map_err(|error| format!("无法读取所选文件：{error}"))?;
            let name = item
                .GetDisplayName(SIGDN_FILESYSPATH)
                .map_err(|error| format!("无法读取所选文件：{error}"))?;
            let text = name
                .to_string()
                .map_err(|error| format!("无法读取所选文件：{error}"))?;
            paths.push(PathBuf::from(text));
        }

        if paths.is_empty() {
            Ok(PickResult::Cancelled)
        } else {
            Ok(PickResult::Picked(paths))
        }
    }
}
