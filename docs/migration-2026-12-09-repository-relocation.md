# 仓库迁移记录：sigma-file-manager → F:\soft\00selfmade\FluxFile

> 记录时间：2026-12-09（本次会话）
> 对应计划：`docs/plan-2026-12-08-fluxfile-rebrand.md` §3 Task 2
> 基线锚点：标签 `pre-fluxfile-rebrand` = `25cbc0fedb2a03fe709e1c004dc34af5bfd121d1`

## 1. 结果概览

| 项 | 结果 |
|---|---|
| 旧仓库根（迁移前） | `F:\soft\00selfmade\filemanager\sigma-file-manager` |
| 新仓库根（迁移后） | `F:\soft\00selfmade\FluxFile` |
| 旧目录处置 | **改名保留**为 `F:\soft\00selfmade\filemanager\sigma-file-manager.pre-fluxfile`（**未删除**，等 Task 12 真机验收全绿 + 用户确认） |
| 搬运方式 | `robocopy /E /COPY:DAT /DCOPY:DAT /R:1 /W:1 /MT:8`，退出码 **3**（< 8 视为成功） |
| 新仓 HEAD | `25cbc0fedb2a03fe709e1c004dc34af5bfd121d1`（与旧仓一致） |
| 标签 | `pre-fluxfile-rebrand` 在位 |
| `npm run check` | **exit 0**（382 个测试文件 / 4112 个用例全过） |
| `cargo test --lib` | **exit 0**（1901 passed / 0 failed / 6 ignored） |

## 2. 搬运排除表（与计划原文的偏离，必须记录）

计划 Task 2 Step 2 的原文是 `robocopy … /XD node_modules target release dist .cache`。
**本次没有照抄**，原因：`dist` 在本仓**不是**纯构建产物目录——有 3 个**被 Git 跟踪**的文件落在 `dist` 路径下，照抄会被静默删掉：

- `extensions/kizemo.focus-sync/dist/index.js`
- `extensions/kizemo.focus-sync/dist/index.js.map`
- `src-tauri/installer/_acceptance/test-single-instance-guard.ps1`

实际使用的排除表（见 `.superpowers/sdd/migrate-to-fluxfile.cmd`）：

| 排除项 | 理由 |
|---|---|
| `src-tauri\target` | 77.6 GB，可重建；F: 盘仅剩约 67 GB，全搬必失败 |
| `release` | 5.0 GB 打包产物，可重建 |
| `dist`（**仅仓库根**） | 根 `dist` 是 vite 构建产物；`extensions/kizemo.focus-sync\dist` 被 Git 跟踪，**保留** |
| `node_modules` | 392 MB，可重建 |
| `.superpowers\sdd` | 13.97 GB 本地脚本/日志区，被该目录内 `.gitignore`（内容 `*`）全忽略；只单独搬运 `build-fb4.cmd` / `upload-one.py` / `upload-alpha-one.py` |
| `_acceptance`、`fixtures-archive` | 夹具区，被 `eslint.config.ts` 与 `vitest.config.ts` 的 `globalIgnores` 排除，不搬不影响门禁 |
| `extensions\kizemo.focus-sync\sidecar\target` | 892 MB，可重建 |
| `extensions\kizemo.focus-sync\node_modules`、`e2e-webdriver\node_modules`、`e2e-webdriver\.drivers` | 可重建 |

**注意**：`.superpowers\sdd` 整目录被排除 ⇒ 其中的 `.gitignore`（内容就是 `*`）没有跟着搬过来。
搬完后 `.superpowers\sdd\*.cmd` 会以 untracked 身份出现在 `git status` 里。**已手动补回** `.superpowers/sdd/.gitignore`（内容 `*`），恢复「本地脚本不入版本库」的原有语义。

## 3. 迁移过程中踩到的两个坑（均为真实故障，已定位根因）

### 3.1 `cargo test --lib` 报 `failed to read plugin permissions`

- 现象：`tauri-build` 读 `\\?\F:\soft\00selfmade\filemanager\sigma-file-manager\src-tauri\target\debug\build\tauri-8377b6cedae8675e\out\permissions\…`，`os error 3`。
- 根因：为了让 Rust 依赖免重编，`CARGO_TARGET_DIR` 指向了**改名后的旧 target 目录**。cargo 复用了旧缓存的构建元数据，其中烙着**改名前的绝对路径**，于是 app 的 `build.rs` 去读一个已经不存在的位置。
- 处置：`cargo clean -p tauri`（清掉 `tauri` crate 的缓存产物与构建元数据，移除 862 个文件 / 448.7 MiB）⇒ 重建时元数据按新路径重新生成 ⇒ 通过。
- 附带确认：`cargo test --lib` 在**新路径**独立可跑，**1901 passed / 0 failed / 6 ignored**。

### 3.2 `npm ci` 卡死在 `skia-canvas` 的预编译下载

- 现象：`npm ci` 停在 `skia-canvas@3.0.8 install node_modules/skia-canvas node lib/prebuild.mjs download --or-compile`，进程与 `185.199.111.133:443`（GitHub）保持连接，但 `node_modules/skia-canvas/lib/skia.node` **4 分钟仍是 0 字节**。
- 处置：终止 `npm ci`，改为从**同一份 `package-lock.json`** 装好的旧仓回退副本复制 `node_modules`（`robocopy /E`，375 MB，`skia.node` 复制后为 24,231,424 B）。
- 影响：门禁跑的依赖树与基线完全一致（同一 lockfile），门禁结果可与 Task 1 基线对比。

## 4. 环境对齐（必须做，否则后续打包会踩工具链坑）

- `cargo` / `rustc` **不在 PATH**；工具链实体在
  `C:\Users\Duanyi\.rustup\toolchains\1.90.0-x86_64-pc-windows-msvc\bin`。
- **rustup override 已在两个新路径上重设**（旧 override 随目录改名失效了）：
  - `F:\soft\00selfmade\FluxFile` → `1.90.0-x86_64-pc-windows-msvc`
  - `F:\soft\00selfmade\FluxFile\src-tauri` → `1.90.0-x86_64-pc-windows-msvc`
- 打包入口 `.superpowers/sdd/build-fb4.cmd` 里的 `cd /d` 旧路径已改成 `F:\soft\00selfmade\FluxFile`。
  ⚠️ 脚本里还有一处 `F:\soft\00selfmade\filemanager\sigma-file-manager.pre-fluxfile\src-tauri\target`
  出现在 `.superpowers/sdd/cargo-test-lib.cmd`（**仅用于复用 Rust 依赖缓存**，不是打包路径）。

## 5. AGENTS.md 路径引用更新（只改路径，不改品牌）

| 位置 | 旧 | 新 |
|---|---|---|
| L11 | 工作目录必须是 `...\sigma-file-manager`；上一层 `...\filemanager` | `F:\soft\00selfmade\FluxFile`；上一层 `F:\soft\00selfmade` |
| L43 | 文件只落在 `sigma-file-manager\` 内；外层 `F:\soft\00selfmade\filemanager` | 文件只落在 `F:\soft\00selfmade\FluxFile\` 内；外层 `F:\soft\00selfmade` |
| L911 | rustup override 在 `F:\...\sigma-file-manager` | `F:\soft\00selfmade\FluxFile` |

`docs/` 下历史文档里的旧绝对路径**保持原样**（历史记录不改写，白名单）。

## 6. 旧品牌「盘上真值」（Task 3 的 `legacy_paths.rs` 必须用这组值，不得臆造）

| 项 | 盘上实测值 |
|---|---|
| 旧卸载注册表键 | `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Alpha File Manager`（DisplayName `Alpha File Manager`，DisplayVersion `4.0.6`，InstallLocation `D:\Program Files\Alpha File Manager`） |
| 旧 MANU 键 | `Software\kizemo\Alpha File Manager` —— **HKCU 与 HKLM 两份都在** |
| 旧安装目录名 | `Alpha File Manager` |
| 旧主二进制 | `alpha-file-manager.exe`（旧 `target\release\alpha-file-manager.exe`，88,775,168 B） |
| 旧 MSIX 执行别名 | `sigma-file-manager.exe`（**按裁决 C3 保持不变**） |
| mDNS 服务 | `MDNS_SERVICE_TYPE = "_http._tcp.local."`、`MDNS_HOSTNAME = "sfm.local."`、`MDNS_DOMAIN = "sfm.local"`、`MDNS_INSTANCE_NAME = "Sigma File Manager"` —— **受保护常量，改名保持不变** |

## 7. 提交

- Task 2 提交：`chore: relocate repository to F:/soft/00selfmade/FluxFile`
