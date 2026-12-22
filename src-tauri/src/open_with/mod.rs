// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

mod types;
mod utils;

#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "linux")]
mod linux;

pub use types::{GetAssociatedProgramsResult, GetShellContextMenuResult, OpenWithResult};

use std::path::Path;
use std::process::Command;
#[cfg(not(windows))]
use utils::canonicalize_path;
#[cfg(windows)]
use utils::{path_for_selection, prepare_shell_path};

/// FORK-MODIFICATION 2026-12-20（批次 101）：归档协议路径在本机磁盘上不存在，
/// `Path::is_dir()` 永远为 false，归档内目录会被当成文件解析扩展名
/// （深层目录报「File has no extension」，浅层目录会得到 `zip::docs` 这类伪扩展名）。
/// 归档路径改查归档树条目的 `is_dir`，其余路径仍看本机目录。
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
fn resolve_associated_programs_is_directory(file_path: &str) -> bool {
    if crate::archive::browse::is_archive_path(file_path) {
        return crate::archive::browse::stat_archive_entry(file_path)
            .map(|entry| entry.is_dir)
            .unwrap_or(false);
    }
    Path::new(file_path).is_dir()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn build_zip_for_is_dir_test(dir: &std::path::Path) -> String {
        let zip_path = dir.join("sample.zip");
        let mut writer = zip::ZipWriter::new(std::fs::File::create(&zip_path).unwrap());
        let options = zip::write::SimpleFileOptions::default();
        writer.add_directory("docs/", options).unwrap();
        writer.start_file("docs/readme.txt", options).unwrap();
        writer.write_all(b"hello").unwrap();
        writer.finish().unwrap();
        zip_path.to_string_lossy().replace('\\', "/")
    }

    #[test]
    fn resolves_is_directory_for_archive_entries_and_local_paths() {
        let temp = tempfile::tempdir().unwrap();
        let zip_path = build_zip_for_is_dir_test(temp.path());
        let archive_dir = crate::archive::browse::build_archive_path(&zip_path, "docs");
        let archive_nested_dir =
            crate::archive::browse::build_archive_path(&zip_path, "docs/sub");
        let archive_file = crate::archive::browse::build_archive_path(&zip_path, "docs/readme.txt");
        assert!(resolve_associated_programs_is_directory(&archive_dir));
        assert!(!resolve_associated_programs_is_directory(&archive_file));

        let local_dir = temp.path().join("plain-dir");
        std::fs::create_dir_all(&local_dir).unwrap();
        assert!(resolve_associated_programs_is_directory(
            &local_dir.to_string_lossy()
        ));
        let local_file = temp.path().join("plain.txt");
        std::fs::write(&local_file, b"x").unwrap();
        assert!(!resolve_associated_programs_is_directory(
            &local_file.to_string_lossy()
        ));

        assert!(!resolve_associated_programs_is_directory(
            "C:/definitely/missing/path.txt"
        ));
        assert!(!resolve_associated_programs_is_directory(
            &archive_nested_dir
        ));
    }
}

#[tauri::command]
pub fn get_associated_programs(
    file_path: String,
    is_directory: Option<bool>,
) -> GetAssociatedProgramsResult {
    #[cfg(target_os = "windows")]
    {
        let is_directory =
            is_directory.unwrap_or_else(|| resolve_associated_programs_is_directory(&file_path));
        windows::get_associated_programs_impl(&file_path, is_directory)
    }
    #[cfg(target_os = "linux")]
    {
        let _ = is_directory;
        linux::get_associated_programs_impl(&file_path)
    }
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        let _ = (file_path, is_directory);
        GetAssociatedProgramsResult {
            success: false,
            recommended_programs: vec![],
            other_programs: vec![],
            default_program: None,
            error: Some(
                "Open With functionality is only supported on Windows and Linux currently"
                    .to_string(),
            ),
        }
    }
}

/// FORK-MODIFICATION 2026-12-20（批次 98）：把归档协议路径落到本机缓存文件，
/// 其余路径原样返回。失败时返回可直接发给前端的 `OpenWithResult`。
fn resolve_openable_file_path(
    app: &tauri::AppHandle,
    file_path: &str,
) -> Result<String, OpenWithResult> {
    if !crate::archive::browse::is_archive_path(file_path) {
        return Ok(file_path.to_string());
    }

    let cache_root = match crate::app_dirs::resolve(app, crate::app_dirs::AppDir::Cache) {
        Ok(dir) => dir.join("archive-open"),
        Err(error) => {
            return Err(OpenWithResult {
                success: false,
                error: Some(format!(
                    "Failed to resolve archive open cache directory: {}",
                    error
                )),
            });
        }
    };

    match crate::archive::browse::extract_archive_entry_for_open(file_path, &cache_root) {
        Ok(path) => Ok(path.to_string_lossy().to_string()),
        Err(error) => Err(OpenWithResult {
            success: false,
            error: Some(error),
        }),
    }
}

#[tauri::command]
pub fn open_with_program(
    app: tauri::AppHandle,
    file_path: String,
    program_path: String,
    arguments: Vec<String>,
) -> OpenWithResult {
    let file_path = match resolve_openable_file_path(&app, &file_path) {
        Ok(resolved) => resolved,
        Err(result) => return result,
    };

    #[cfg(windows)]
    let native_file_path = path_for_selection(&file_path);
    #[cfg(windows)]
    let file = Path::new(&native_file_path);
    #[cfg(not(windows))]
    let file = Path::new(&file_path);

    if !file.exists() {
        return OpenWithResult {
            success: false,
            error: Some(format!("File not found: {}", file_path)),
        };
    }

    #[cfg(windows)]
    let absolute_file_path = prepare_shell_path(&file_path);
    #[cfg(not(windows))]
    let absolute_file_path = canonicalize_path(file);

    #[cfg(target_os = "windows")]
    {
        if arguments.is_empty() {
            let handler_result =
                windows::invoke_handler_for_file(&program_path, &absolute_file_path);
            if handler_result.success {
                return handler_result;
            }
        }
    }

    #[cfg(target_os = "linux")]
    {
        if arguments.is_empty() {
            if let Some(result) = linux::open_with_desktop_id(&program_path, &absolute_file_path) {
                if result.success {
                    return result;
                }
            }
        }
    }

    let program = Path::new(&program_path);
    if !program.exists() {
        return OpenWithResult {
            success: false,
            error: Some(format!("Program not found: {}", program_path)),
        };
    }

    let mut command = Command::new(&program_path);

    if arguments.is_empty() {
        command.arg(&absolute_file_path);
    } else {
        let mut file_arg_added = false;
        for arg in &arguments {
            if arg.contains("%1") {
                command.arg(arg.replace("%1", &absolute_file_path));
                file_arg_added = true;
            } else if arg.contains("\"%1\"") {
                command.arg(arg.replace("\"%1\"", &absolute_file_path));
                file_arg_added = true;
            } else {
                command.arg(arg);
            }
        }
        if !file_arg_added {
            command.arg(&absolute_file_path);
        }
    }

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const DETACHED_PROCESS: u32 = 0x00000008;
        command.creation_flags(DETACHED_PROCESS);
    }

    if let Some(parent_directory) = Path::new(&absolute_file_path).parent() {
        if parent_directory.exists() {
            command.current_dir(parent_directory);
        }
    }

    match command.spawn() {
        Ok(_) => OpenWithResult {
            success: true,
            error: None,
        },
        Err(spawn_error) => OpenWithResult {
            success: false,
            error: Some(format!("Failed to start program: {}", spawn_error)),
        },
    }
}

pub(crate) fn open_local_path_with_default(file_path: &str) -> OpenWithResult {
    #[cfg(target_os = "windows")]
    {
        windows::open_path_default_impl(file_path)
    }
    #[cfg(target_os = "macos")]
    {
        match Command::new("open").arg(file_path).spawn() {
            Ok(_) => OpenWithResult {
                success: true,
                error: None,
            },
            Err(spawn_error) => OpenWithResult {
                success: false,
                error: Some(format!("Failed to open file: {}", spawn_error)),
            },
        }
    }
    #[cfg(target_os = "linux")]
    {
        match Command::new("xdg-open").arg(file_path).spawn() {
            Ok(_) => OpenWithResult {
                success: true,
                error: None,
            },
            Err(spawn_error) => OpenWithResult {
                success: false,
                error: Some(format!("Failed to open file: {}", spawn_error)),
            },
        }
    }
}

#[tauri::command]
pub fn open_with_default(app: tauri::AppHandle, file_path: String) -> OpenWithResult {
    // FORK-MODIFICATION 2026-12-19（批次 93）：归档协议路径不能直接交给系统默认程序，
    // 先把条目落到应用缓存目录下的本机文件，再打开该本机路径。
    let local_path = match resolve_openable_file_path(&app, &file_path) {
        Ok(resolved) => resolved,
        Err(result) => return result,
    };

    open_local_path_with_default(&local_path)
}

#[tauri::command]
pub fn open_native_open_with_dialog(app: tauri::AppHandle, file_path: String) -> OpenWithResult {
    // FORK-MODIFICATION 2026-12-20（批次 98）：归档内条目先落到本机缓存再弹系统对话框。
    let local_path = match resolve_openable_file_path(&app, &file_path) {
        Ok(resolved) => resolved,
        Err(result) => return result,
    };

    #[cfg(target_os = "windows")]
    {
        windows::open_native_open_with_dialog_impl(&local_path)
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = local_path;
        OpenWithResult {
            success: false,
            error: Some("Native Open With dialog is only supported on Windows".to_string()),
        }
    }
}

#[tauri::command]
pub fn get_shell_context_menu(file_path: String) -> GetShellContextMenuResult {
    #[cfg(target_os = "windows")]
    {
        windows::get_shell_context_menu_impl(&file_path)
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = file_path;
        GetShellContextMenuResult {
            success: false,
            items: vec![],
            error: Some("Shell context menu is only supported on Windows".to_string()),
        }
    }
}

#[tauri::command]
pub fn invoke_shell_context_menu_item(
    file_path: String,
    command_id: u32,
    command_verb: Option<String>,
) -> OpenWithResult {
    #[cfg(target_os = "windows")]
    {
        windows::invoke_shell_command(&file_path, command_id, command_verb.as_deref())
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (file_path, command_id, command_verb);
        OpenWithResult {
            success: false,
            error: Some("Shell context menu is only supported on Windows".to_string()),
        }
    }
}

#[tauri::command]
pub fn get_modern_context_menu(file_paths: Vec<String>) -> GetShellContextMenuResult {
    #[cfg(target_os = "windows")]
    {
        windows::get_modern_context_menu_impl(&file_paths)
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = file_paths;
        GetShellContextMenuResult {
            success: false,
            items: vec![],
            error: Some("Modern context menu is only supported on Windows".to_string()),
        }
    }
}

#[tauri::command]
pub fn open_native_properties(app: tauri::AppHandle, file_paths: Vec<String>) -> OpenWithResult {
    // FORK-MODIFICATION 2026-12-20（批次 98）：归档内条目先落到本机缓存再弹系统属性。
    let mut resolved_paths = Vec::with_capacity(file_paths.len());
    for file_path in &file_paths {
        match resolve_openable_file_path(&app, file_path) {
            Ok(resolved) => resolved_paths.push(resolved),
            Err(result) => return result,
        }
    }

    #[cfg(target_os = "windows")]
    {
        windows::open_native_properties_impl(&resolved_paths)
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = resolved_paths;
        OpenWithResult {
            success: false,
            error: Some("Native properties dialog is only supported on Windows".to_string()),
        }
    }
}

#[tauri::command]
pub fn invoke_modern_context_menu_item(file_paths: Vec<String>, command_id: u32) -> OpenWithResult {
    #[cfg(target_os = "windows")]
    {
        windows::invoke_modern_context_menu_item_impl(&file_paths, command_id)
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (file_paths, command_id);
        OpenWithResult {
            success: false,
            error: Some("Modern context menu is only supported on Windows".to_string()),
        }
    }
}
