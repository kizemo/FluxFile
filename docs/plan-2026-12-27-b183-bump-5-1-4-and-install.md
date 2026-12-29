# 批次 183 计划：升版 5.1.4 + 重新打包 + 本机安装（用户检查测试用）

> 批次编号 183 ｜ 日期 2026-12-27 ｜ 版本 5.1.4（**已升版、未发版、未推送**）
> 上一棒：批次 182（`docs/handoff-2026-12-27-fluxfile-b182-local-app-update.md`）
> 触发：用户指令「本机运行的还是 5.1.3，请检查」

## 1. 背景与根因

- b182 按「请现在本机应用更新」重新打包并静默安装了 5.1.3 构建，但**未升版**（package.json / Cargo.toml / CHANGELOG / README 全是 5.1.3）⇒ 用户装完后应用里显示的仍是 5.1.3，用户反馈「本机运行的还是 5.1.3」。
- 5.1.3 之后到 HEAD（`c276f0e6`）累计 141 个提交（归档浏览、Slint 原生界面、原生壳远程管理、外观/强调色/图标、性能、扩展与本地化、对话框焦点修复），这些内容此前从未有过版本号与更新日志 ⇒ 本次升版 5.1.4 把这些已入库改动正式归到 5.1.4 名下。
- 授权边界：本轮只做到「本机装好 5.1.4 供用户检查测试」；**不发版、不推送、不提交**（用户说「通过后再考虑打包发版」）。

## 2. 执行项

1. 升版机械改动（按上次升版 `dd2dd4de` 的 10 文件口径）：
   - `package.json` 5.1.4；`src-tauri/Cargo.toml`、`src-tauri/default-file-manager-common/Cargo.toml`、`src-tauri/default-file-manager-launcher/Cargo.toml` 5.1.4；`src-tauri/Cargo.lock` 三处包版本 5.1.4；`src-tauri/tauri.conf.json` 的 `version` 取自 `../package.json`，无需改；
   - `CHANGELOG.md` 新增 `## [5.1.4] - December 2026`（全英文，7 条）；`docs/release-notes-5.1.4.md` 同正文；`public/changelog/ch/changelog.md` 新增中文对应条目；
   - `README.md` 新增 `### What changed in 5.1.4` 表格并改 3 处版本引用；`README.zh-CN.md` 新增 `### 5.1.4 改了什么` 表格并改 3 处版本引用。
2. 门禁：`npm run verify-changelog`、`npm run verify:readme`、`npm run verify:changelog-language`。
3. 重新打包：`scripts\build-release.cmd` 后台跑（日志 `reports\build-guarded.log` + 包装层 `reports\b183-build-wrapper.log`）。
4. 静默安装 `/S`（先杀 `fluxfile` 进程）→ 核对已装 exe 版本号 5.1.4 与字节数/SHA256 → 启动应用。
5. 落盘 b183 计划、交接、规格 §6.12.5/§6.12.6、台账末尾三行；不提交不推送。

## 3. 通过判据

- 三条门禁全绿；
- 打包日志 `Finished 1 bundle`、退出码 0，新安装包 `release\local-builds\FluxFile_5.1.4_x64-setup.exe` 落地；
- 静默安装退出码 0，已装 `D:\Program Files\FluxFile\fluxfile.exe` 的 FileVersion / ProductVersion = 5.1.4；
- 应用进程启动后存活；
- 未发版、未推送、未提交。

## 4. 执行结果（盘上回读）

- 门禁：`verify-changelog` OK（CHANGELOG.md 覆盖当前版本，条目顺序正确；locale changelog 停在旧版本的提示不禁）；`verify:readme` OK（语言切换条之外没有中文）；`verify:changelog-language` OK（CHANGELOG.md 全文没有中文）。
- 打包：`scripts\build-release.cmd` 后台任务 `bg_7317a816-c9a4-41d0-8684-821694757afe` 状态 succeeded（包装日志 `reports\b183-build-wrapper.log`，内层日志 `reports\build-guarded.log`：`rustc 1.90.0` preflight ok → `Compiling fluxfile v5.1.4` → `Finished \`release\` profile [optimized] target(s) in 7m 02s` → `Info Patching ...\fluxfile.exe with bundle type information: nsis` → `Running makensis to produce ...\FluxFile_5.1.4_x64-setup.exe` → `Finished 1 bundle at ... FluxFile_5.1.4_x64-setup.exe (49.56 MiB)` → `[publish-bundle] 已发布到 release/`）。
- 新安装包：`release\FluxFile_5.1.4_x64-setup.exe` **51,969,092 B** / mtime 2026-12-27 18:40:08 / SHA256 `63648A81283A48BDB00063E8B503103FD5EF7288EC8739EC9823A443907C234D`（`src-tauri\target\release\bundle\nsis\FluxFile_5.1.4_x64-setup.exe` 同尺寸同哈希；5.1.4 尚未发布 ⇒ publish-bundle 直接写到 `release\` 根，5.1.2 / 5.1.3 的旧副本则被挪进 `release\local-builds\`）。
- 构建 exe：`src-tauri\target\release\fluxfile.exe` **105,984,512 B** / mtime 18:40:10 / SHA256 `B036154684525CE66BAA1B75CEC6DA856B8F75CD4FB4A44B596679F9F5455F1A`。
- 静默安装：先杀进程（无残留），`FluxFile_5.1.4_x64-setup.exe /S` → `INSTALL_EXIT=0`；已装 `D:\Program Files\FluxFile\fluxfile.exe` **105,984,512 B** / mtime 18:39:20 / SHA256 `18C9FE2FE4573080C7C4A2B243B5E53CE26170CA288BC10875D4A7CA8AB172CE`；**FileVersion=5.1.4、ProductVersion=5.1.4**（与 target exe 的差异仍只是 tauri 装包后写入的 bundle type 元数据补丁）。
- 启动：`Start-Process` → `LAUNCH_PID=34620`，6 s 后 `PROCS=1 ALIVE=True`，窗口标题 `FluxFile`；开始菜单 `FluxFile.lnk` 与 `FluxFile 原生界面.lnk` 重写（mtime 18:41:27）。
- 状态：工作区改动未提交未推送（`package.json`、3 个 `Cargo.toml`、`Cargo.lock`、`CHANGELOG.md`、`README.md`、`README.zh-CN.md`、`public/changelog/ch/changelog.md`、`docs/release-notes-5.1.4.md` 新增，加上 b182 遗留的规格 / 台账 / b182 计划）；未发版。
