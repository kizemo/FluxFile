# FluxFile rebrand - leftover brand string classification

Generated: 2026-12-09 (Task 3, Step 8)

Scan input: `reports/rebrand-leftover-scan.txt` (996 matching lines).

Command used (git grep, tracked files, docs/ and CHANGELOG.md excluded):

```
git grep -n -I -e 'alpha-file-manager' -e 'Alpha File Manager' -e 'AlphaFileManager' \
  -e 'com\.sigma-file-manager\.app' -e 'sigma-file-manager' -e 'Sigma File Manager' \
  -- . ':(exclude)docs' ':(exclude)CHANGELOG.md' ':(exclude)src-tauri/src/legacy_paths.rs'
```

Acceptance rule (plan section 15, row 5): outside the section 2.3 whitelist no
`alpha-file-manager` / `Alpha File Manager` may remain. Every hit below is
either whitelisted with a reason, or owned by a named later task.

## A. Upstream attribution and upstream issue links - 87 line(s) - KEEP

Text credits the upstream project (Sigma File Manager / aleksey-hoffman/sigma-file-manager) or links upstream issues. The attribution stays true after the rename.

Files (49): `src-shared/aliyun-rust-test-anchors.md`, `src/composables/__tests__/use-init.test.ts`, `src/data/external-links.ts`, `src/localization/messages/ch.json`, `src/localization/messages/de.json`, `src/localization/messages/en.json`, `src/localization/messages/es.json`, `src/localization/messages/fa.json`, `src/localization/messages/fr.json`, `src/localization/messages/he.json`, `src/localization/messages/hi.json`, `src/localization/messages/hy.json`, `src/localization/messages/it.json`, `src/localization/messages/ja.json`, `src/localization/messages/pt.json`, `src/localization/messages/ru.json`, `src/localization/messages/sl.json`, `src/localization/messages/tr.json`, `src/localization/messages/ur.json`, `src/localization/messages/vi.json`, `src/modules/app-updater/composables/__tests__/use-app-updater.test.ts`, `src/modules/extensions/api/clipboard-read.ts`, `src/modules/extensions/api/clipboard-source.ts`, `src/modules/extensions/api/create-extension-api.ts`, `src/modules/extensions/api/create-view-api.ts`, `src/modules/extensions/api/index.ts`, `src/modules/extensions/runtime/__tests__/loader.test.ts`, `src/modules/extensions/utils/extension-view-settings.ts`, `src/modules/extensions/utils/list-detail-state.ts`, `src/modules/extensions/utils/resolve-manifest-media.ts`, `src/modules/icon-theme/extension-icon-themes.ts`, `src/modules/navigator/components/file-browser/__tests__/address-bar-editor-utils.test.ts`, `src/modules/navigator/components/file-browser/__tests__/file-browser-tree-view.test.ts`, `src/modules/navigator/components/file-browser/composables/__tests__/use-file-browser-dir-sizes.test.ts`, `src/modules/navigator/components/file-browser/composables/use-file-browser-dir-sizes.ts`, `src/modules/navigator/components/file-browser/file-browser-tree-view.vue`, `src/modules/navigator/composables/__tests__/use-file-tree.test.ts`, `src/modules/navigator/composables/use-file-tree.ts`, `src/modules/navigator/types/file-tree.ts`, `src/modules/settings/ui/__tests__/header.test.ts`, `src/modules/settings/ui/header.vue`, `src/stores/runtime/__tests__/folder-tree.test.ts`, `src/stores/runtime/folder-tree.ts`, `src/types/extension.ts`, `src/utils/__tests__/app-dirs.test.ts`, `src/utils/__tests__/launch-directories.test.ts`, `src/utils/__tests__/readme-markdown-table.test.ts`, `src/utils/__tests__/view-filter.test.ts`, `src/utils/module-load-recovery.constants.ts`

## B. Protected constants - 3 line(s) - KEEP

mDNS instance name, MSIX app execution alias, legacy registry/product names kept for compatibility (AGENTS.md C3/C9).

Files (2): `src-tauri/gen/windows/bundle.config.json`, `src-tauri/src/lan_share/types.rs`

## C. Historical release notes and archived documents - 199 line(s) - KEEP

Records the product name as it was at the time; rewriting history is forbidden.

Files (22): `_notes-3.12.1.md`, `_notes-3.12.2.md`, `_notes-3.13.5.md`, `_notes-3.14.0.md`, `_notes-3.14.1.md`, `_notes-4.0.6.md`, `_notes.md`, `_releases-4.0.1.json`, `public/changelog/ch/changelog.md`, `public/changelog/de/changelog.md`, `public/changelog/es/changelog.md`, `public/changelog/fa/changelog.md`, `public/changelog/fr/changelog.md`, `public/changelog/hi/changelog.md`, `public/changelog/it/changelog.md`, `public/changelog/ja/changelog.md`, `public/changelog/pt/changelog.md`, `public/changelog/ru/changelog.md`, `public/changelog/sl/changelog.md`, `public/changelog/tr/changelog.md`, `public/changelog/ur/changelog.md`, `public/changelog/vi/changelog.md`

## D. Acceptance evidence snapshots - 143 line(s) - KEEP

Frozen evidence of past acceptance runs; not part of the shipped product.

Files (47): `reports/_dev-dom.html`, `reports/_probe-uia.ps1`, `reports/acc-1203/ui-d3.json`, `reports/acc-1203/ui-dash1.json`, `reports/acc-1203/ui-dash2.json`, `reports/acc-1203/ui-dash3.json`, `reports/acc-1203/ui-dash4.json`, `reports/acc-1203/ui-dash5.json`, `reports/acc-1203/ui-dash6.json`, `reports/acc-1203/ui-drives.json`, `reports/acc-1203/ui-drives2.json`, `reports/acc-1203/ui-focus.json`, `reports/acc-1203/ui-focus2.json`, `reports/acc-1203/ui-fresh.json`, `reports/acc-1203/ui-main.json`, `reports/acc-1203/ui-p3.json`, `reports/acc-1203/ui-p4.json`, `reports/acc-1203/ui-p5.json`, `reports/acc-1203/ui-p6.json`, `reports/acc-1203/ui-personal-hover.json`, `reports/acc-1203/ui-personal.json`, `reports/acc-1203/ui-personal2.json`, `reports/acc-1203/ui2.json`, `reports/acc-1203/ui3.json`, `reports/acc-1203/uia-dash1-summary.json`, `reports/acc-1203/uia-dash2-summary.json`, `reports/acc-1203/uia-dash3-summary.json`, `reports/acc-1203/uia-dash4-summary.json`, `reports/acc-1203/uia-dash5-summary.json`, `reports/acc-1203/uia-dash6-summary.json`, `reports/acc-1203/uia-focus2-summary.json`, `reports/acc-1204-location/bad-all-nodes.json`, `reports/acc-1204-location/bad-report.json`, `reports/acc-1204-location/bad-visible-nodes.json`, `reports/acc-1204-location/good-all-nodes.json`, `reports/acc-1204-location/good-report.json`, `reports/acc-1204/bad-report.json`, `reports/acc-1204/dump-bad.json`, `reports/acc-1204/good-report.json`, `reports/acc-1204/good-visible-nodes.json`, `reports/acc-405/cjk-probe.json`, `reports/acc-405/report.json`, `reports/acc-406/cjk-probe.json`, `reports/acc-406/report.json`, `reports/afm-lan-hostname-state.json`, `reports/git-status-404.txt`, `reports/wd-session-body.json`

## E. Installer scripts (NSIS hooks, PowerShell guards) - 105 line(s) - TASK 6

Cross-brand upgrade patch rewrites these; the old-name detection code must survive to find the 4.0.6 installation.

Files (10): `src-tauri/installer/__tests__/early-guard.test.ts`, `src-tauri/installer/__tests__/focus-sync-standalone-installer.test.ts`, `src-tauri/installer/__tests__/install-log.test.ts`, `src-tauri/installer/__tests__/kill-app-tree-embed.test.ts`, `src-tauri/installer/__tests__/nsis-template-patch.test.ts`, `src-tauri/installer/check-single-instance.ps1`, `src-tauri/installer/early-guard.ps1`, `src-tauri/installer/hooks.nsh`, `src-tauri/installer/kill-app-tree.ps1`, `src-tauri/installer/write-install-log.ps1`

## F. Executable names, default file manager naming - 61 line(s) - TASK 4

Launcher exe name, default file manager data dir, MCP client registration key and the orphan-webview process name.

Files (13): `src-tauri/build.rs`, `src-tauri/default-file-manager-common/Cargo.toml`, `src-tauri/default-file-manager-common/src/lib.rs`, `src-tauri/default-file-manager-launcher/Cargo.toml`, `src-tauri/default-file-manager-launcher/src/main.rs`, `src-tauri/src/default_file_manager.rs`, `src-tauri/src/default_file_manager/launcher.rs`, `src-tauri/src/device_events.rs`, `src-tauri/src/lib.rs`, `src-tauri/src/mcp/auth.rs`, `src-tauri/src/mcp/clients.rs`, `src-tauri/src/orphan_webview.rs`, `src-tauri/src/windows_installation.rs`

## G. Release and site automation - 66 line(s) - TASK 7 / 10

Site paths, release scripts, winget manifests and CI workflows move with the GitHub rename.

Files (22): `.github/workflows/ci.yml`, `.github/workflows/msix.yml`, `.github/workflows/release.yml`, `.github/workflows/sign-windows.yml`, `.github/workflows/winget.yml`, `flatpak/build-flatpak.sh`, `flatpak/com.sigma-file-manager.app.metainfo.xml`, `flatpak/com.sigma-file-manager.app.yml`, `scripts/archive-focus-sync/README-monitor.md`, `scripts/archive-focus-sync/sync-upstream.sh`, `scripts/archive-focus-sync/verify-ui.ps1`, `scripts/check-extension-gates.cjs`, `scripts/ext-market/registry.json`, `scripts/ext-market/registry.schema.json`, `scripts/ext-market/serve.mjs`, `scripts/read-focus-trace.ps1`, `scripts/release-publish.mjs`, `scripts/release/upload-one.py`, `scripts/verify-deploy-sha.ps1`, `scripts/verify-msix-store-compatibility.ps1`, `scripts/verify-publish-bundle-quarantine.mjs`, `snap/snapcraft.yaml`

## H. Focus Sync sidecar and extension packages - 187 line(s) - TASK 11

The sidecar installer and the extension packages carry their own product names.

Files (24): `extensions/kizemo.focus-sync/dist/index.js`, `extensions/kizemo.focus-sync/installer/README.md`, `extensions/kizemo.focus-sync/installer/installer.nsi`, `extensions/kizemo.focus-sync/installer/kill-sigma.ps1`, `extensions/kizemo.focus-sync/installer/manual-install.ps1`, `extensions/kizemo.focus-sync/installer/register-scheduled-task.ps1`, `extensions/kizemo.focus-sync/installer/register.ps1`, `extensions/kizemo.focus-sync/installer/remove-legacy-focus-task.ps1`, `extensions/kizemo.focus-sync/installer/reopen-sigma.ps1`, `extensions/kizemo.focus-sync/installer/stop-sidecar-processes.ps1`, `extensions/kizemo.focus-sync/installer/unregister-scheduled-task.ps1`, `extensions/kizemo.focus-sync/installer/unregister.ps1`, `extensions/kizemo.focus-sync/package.json`, `extensions/kizemo.focus-sync/sidecar/src/reader.rs`, `extensions/kizemo.focus-sync/sidecar/src/state.rs`, `extensions/kizemo.focus-sync/sidecar/src/uia_event.rs`, `extensions/kizemo.focus-sync/sidecar/src/uia_inject.rs`, `extensions/kizemo.focus-sync/sidecar/src/writer.rs`, `extensions/kizemo.git/README.md`, `extensions/kizemo.git/locales/en.json`, `extensions/kizemo.git/locales/zh-CN.json`, `extensions/kizemo.git/package.json`, `extensions/kizemo.git/src/generated-fallbacks.js`, `extensions/kizemo.git/src/index.js`

## I. E2E harness configuration - 6 line(s) - TASK 11

WebDriver harness points at the executable name produced by Task 4.

Files (4): `e2e-webdriver/package-lock.json`, `e2e-webdriver/package.json`, `e2e-webdriver/test/helpers/print-window.ps1`, `e2e-webdriver/wdio.conf.js`

## J. Internal package scope and storage keys - 14 line(s) - KEEP

@sigma-file-manager/api and the module-load-recovery storage key are internal contracts; renaming them breaks extension compatibility and loses user state.

Files (3): `packages/api/README.md`, `packages/api/manifest.schema.json`, `packages/api/package.json`

## K. Project documentation - 106 line(s) - TASK 11

README (both languages), AGENTS.md, NOTICE.md and CONTRIBUTING.md carry the old product name on purpose until the documentation task.

Files (5): `AGENTS.md`, `CONTRIBUTING.md`, `NOTICE.md`, `README.md`, `README.zh-CN.md`

## L. Git ignore rules for build artefacts - 3 line(s) - TASK 4

Ignore entries follow the executable and bundle names.

Files (1): `.gitignore`

## M. Needs a manual look - 16 line(s)

```public/startup-recovery.js:2:  const recoveryStorageKey = 'sigma-file-manager:module-load-recovery-at';
```src-tauri/Cargo.lock:6530:name = "sigma-file-manager-launcher"
```src-tauri/src/app_updater.rs:976:            "https://www.aiec.fun/alpha-file-manager/Alpha_File_Manager_4.0.1_x64-setup.exe",
```src-tauri/src/app_updater.rs:1120:                "release_url": "https://www.aiec.fun/alpha-file-manager/",
```src-tauri/src/app_updater.rs:1123:                        "url": "https://www.aiec.fun/alpha-file-manager/Alpha_File_Manager_{}_x64-setup.exe",
```src-tauri/src/app_updater.rs:1140:        assert_eq!(result.release_url, "https://www.aiec.fun/alpha-file-manager/");
```src-tauri/src/global_search/index_watcher.rs:693:            "C:/Users/Duanyi/AppData/Roaming/com.sigma-file-manager.app".to_string(),
```src-tauri/src/global_search/index_watcher.rs:697:            "C:/Users/Duanyi/AppData/Roaming/com.sigma-file-manager.app/user-data/index/0",
```src-tauri/src/global_search/index_watcher.rs:701:            "C:/Users/Duanyi/AppData/Roaming/com.sigma-file-manager.appx/file",
```src-tauri/src/startup_probe.rs:9://! 2026-10-10 的启动崩溃 `0xc0000005`（故障模块 = `alpha-file-manager.exe` 自身，
```src-tauri/src/version_json.rs:147:        "release_url": "https://www.aiec.fun/alpha-file-manager/",
```src-tauri/src/version_json.rs:150:                "url": "https://www.aiec.fun/alpha-file-manager/Alpha_File_Manager_2.2.0_x64-setup.exe",
```src-tauri/src/version_json.rs:156:              "url": "https://www.aiec.fun/alpha-file-manager/old.exe",
```src-tauri/src/version_json.rs:170:            Some("https://www.aiec.fun/alpha-file-manager/")
```src-tauri/src/webview_guard.rs:211:        // 生产环境宿主是 alpha-file-manager.exe，名字对不上本来也进不来，
```tsconfig.app.json:11:      "@sigma-file-manager/api": ["./packages/api/index.d.ts"]

Total classified: 996 / 996
