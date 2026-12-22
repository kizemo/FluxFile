// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
//
// Native GUI rewrite (batch 117): standalone Slint shell launched with
// `--native-ui`. Normal Tauri launches never enter this module.
//
// Flags:
//   --native-ui                     enable the native shell
//   --native-ui-theme=<id>          one of THEME_IDS (default afm-soft-light)
//   --native-ui-renderer=software   software (default) or femtovg (OpenGL)
//   --native-ui-expanded            start with the sidebar expanded
//   --native-ui-active=<page>       navigator | dashboard | personal | remote | drives | settings

// The `slint!` proc-macro compiles the `.slint` files in-process (it pulls in
// `i-slint-compiler` via `slint-macros`), so no `slint-build` build-dependency
// is needed. Paths are relative to this `.rs` file on Rust >= 1.88.
slint::slint! {
    import { Theme } from "../ui/theme.slint";
    import { AppShell } from "../ui/app-shell.slint";
    export { AppShell, Theme }
}

pub const THEME_IDS: &[&str] = &[
    "base-light",
    "base-dark",
    "afm-warm-light",
    "afm-warm-dark",
    "afm-vivid-light",
    "afm-cool-light",
    "afm-soft-light",
];
pub const DEFAULT_THEME_ID: &str = "afm-soft-light";
const ACTIVE_PAGES: &[&str] = &[
    "navigator",
    "dashboard",
    "personal",
    "remote",
    "drives",
    "settings",
];

pub fn try_run_from_args() -> bool {
    let mut enabled = false;
    let mut theme_id = DEFAULT_THEME_ID.to_string();
    let mut renderer = "software".to_string();
    let mut expanded = false;
    let mut active_page = "navigator".to_string();

    for arg in std::env::args().skip(1) {
        if arg == "--native-ui" {
            enabled = true;
        }
        else if let Some(value) = arg.strip_prefix("--native-ui-theme=") {
            if THEME_IDS.contains(&value) {
                theme_id = value.to_string();
            }
            else {
                eprintln!("[native-ui] unknown theme '{value}', falling back to {DEFAULT_THEME_ID}");
            }
        }
        else if let Some(value) = arg.strip_prefix("--native-ui-renderer=") {
            if value == "femtovg" || value == "opengl" || value == "gpu" {
                renderer = "femtovg".to_string();
            }
            else {
                renderer = "software".to_string();
            }
        }
        else if arg == "--native-ui-expanded" {
            expanded = true;
        }
        else if let Some(value) = arg.strip_prefix("--native-ui-active=") {
            if ACTIVE_PAGES.contains(&value) {
                active_page = value.to_string();
            }
            else {
                eprintln!("[native-ui] unknown active page '{value}', falling back to navigator");
            }
        }
    }

    if !enabled {
        return false;
    }

    run_native_ui(&theme_id, &renderer, expanded, &active_page);
    true
}

fn run_native_ui(theme_id: &str, renderer: &str, expanded: bool, active_page: &str) {
    crate::app_user_model_id::apply();

    if let Err(error) = slint::BackendSelector::new()
        .renderer_name(renderer.to_string())
        .select()
    {
        eprintln!("[native-ui] failed to select renderer '{renderer}': {error}");
    }

    let ui = match AppShell::new() {
        Ok(ui) => ui,
        Err(error) => {
            eprintln!("[native-ui] failed to create window: {error}");
            return;
        }
    };

    let _ = ui
        .window()
        .set_size(slint::LogicalSize::new(1280.0, 720.0));

    ui.global::<Theme>().set_theme_id(theme_id.into());
    ui.set_sidebar_expanded(expanded);
    ui.set_active_page(active_page.into());

    ui.on_drag_window(|| {
        begin_window_drag();
    });

    {
        let weak = ui.as_weak();
        ui.on_minimize(move || {
            if let Some(app) = weak.upgrade() {
                let _ = app.window().set_minimized(true);
            }
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_toggle_maximize(move || {
            if let Some(app) = weak.upgrade() {
                let window = app.window();
                let maximized = window.is_maximized();
                let _ = window.set_maximized(!maximized);
            }
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_close(move || {
            if let Some(app) = weak.upgrade() {
                let _ = app.window().hide();
            }
            let _ = slint::quit_event_loop();
        });
    }

    if let Err(error) = ui.run() {
        eprintln!("[native-ui] event loop error: {error}");
    }
}

#[cfg(target_os = "windows")]
fn begin_window_drag() {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::ReleaseCapture;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        FindWindowW, GetForegroundWindow, SendMessageW, HTCAPTION, WM_NCLBUTTONDOWN,
    };

    unsafe {
        let title: Vec<u16> = "FluxFile\0".encode_utf16().collect();
        let mut hwnd = FindWindowW(std::ptr::null(), title.as_ptr());
        if hwnd.is_null() {
            hwnd = GetForegroundWindow();
        }
        if !hwnd.is_null() {
            ReleaseCapture();
            SendMessageW(hwnd, WM_NCLBUTTONDOWN, HTCAPTION as usize, 0);
        }
    }
}

#[cfg(not(target_os = "windows"))]
fn begin_window_drag() {
    // Window dragging on non-Windows targets is not wired up in this batch.
}
