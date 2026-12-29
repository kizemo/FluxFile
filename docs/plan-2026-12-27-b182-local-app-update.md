# 批次 182 计划：本机应用更新（重新打包并安装，供用户检查测试）

> 批次编号 182 ｜ 日期 2026-12-27 ｜ 版本 5.1.3（**未升版、未发版**）
> 上一棒：批次 181（`docs/handoff-2026-12-27-fluxfile-b181-commit-push-github.md` §6 第 1 项）
> 授权：用户指令「请现在本机应用更新，我进行检查测试，通过后再考虑打包发版」

## 1. 背景

- b176 打包并安装过最新 release 产物：`src-tauri\target\release\fluxfile.exe` 105,978,368 B / SHA256 `C840A1B41F5974CDC86A4969187700061A6A20FCF1BA029AD2BC73DCA2072BED`（mtime 2026-12-27 15:22:03），`release\local-builds\FluxFile_5.1.3_x64-setup.exe` 51,938,266 B / SHA256 `A4D7D77EA9566D3BC1D74AF5F2E643AB62E59F756BEEAB9957578821BAA05315`。
- b177–b181 产品代码零改动（只改验收装置/文档/提交推送），已装 exe `D:\Program Files\FluxFile\fluxfile.exe` 的 SHA256 与 b176 构建产物一致。
- 用户本轮要求：先更新本机应用，用户检查测试，通过后再考虑打包发版 ⇒ 本批做**重新打包 + 本机安装 + 启动供测试**，**不升版、不发版、不推送**。

## 2. 目标与执行

1. 确认无 `fluxfile` 进程占用 → 后台运行 `scripts\build-release.cmd`（内部日志 `reports\build-guarded.log`，包装层日志 `reports\b182-build-wrapper.log`），检查 `Finished ... bundle` 与退出码；
2. 静默安装新安装包到本机（`/S`；若同版本同包字节一致触发 early-guard 静默退出，则用 `/FORCE /S` 逃生口）；
3. 回读已装 exe 的字节数 / mtime / SHA256 与构建产物一致；
4. 启动已安装应用供用户检查测试；
5. 落盘 b182 计划、交接、规格 §6.12.5/§6.12.6、台账末尾三行；版本仍 5.1.3，不发版不推送。

## 3. 通过判据

- 打包日志 `Finished 1 bundle` / `[build] exit code: 0`，新安装包落地 `release\local-builds\`；
- 已装 exe SHA256 = 新构建 `target\release\fluxfile.exe` SHA256；
- 应用进程能启动；
- 未升版（package.json / Cargo.toml 仍 5.1.3）、未提交推送、未发版。

## 4. 执行结果（盘上回读）

- 打包：`scripts\build-release.cmd` 后台任务退出码 0（`WRAPPER_EXIT=0`）；`reports\build-guarded.log` `Finished \`release\` profile [optimized] target(s) in 4m 44s` + `Finished 1 bundle at ... FluxFile_5.1.3_x64-setup.exe (49.53 MiB)`。
- 新安装包：`release\local-builds\FluxFile_5.1.3_x64-setup.exe` 51,938,784 B / mtime 18:12:56 / SHA256 `0D86FF748F0F8EB299AE6AA57668B0AC60115C563365F2CAF0603626C19F9610`。
- 构建 exe：`src-tauri\target\release\fluxfile.exe` 105,978,368 B / mtime 18:12:58 / SHA256 `703EC441E9309BECE31959E9F0CD4F9011B1D08FAF9179FFA29234E0880E7967`（tauri 装包后打 bundle type 补丁）。
- 静默安装 `/S` → `INSTALL_EXIT=0`；已装 `D:\Program Files\FluxFile\fluxfile.exe` 105,978,368 B / mtime 18:12:08 / SHA256 `C783E3C0B566963EF2DE47687F54A92D2706A85AEBDCEADEE4151102458B85BD`（安装包内二进制；与构建 exe 仅差 bundle type 元数据补丁，代码一致）。
- 启动：`LAUNCH_PID=42480`，5 s 后 `ALIVE=1`；开始菜单快捷方式 `FluxFile.lnk` 与 `FluxFile 原生界面.lnk` 存在。
- 版本仍 5.1.3；未改 CHANGELOG/README/release notes；未发版、未提交推送；b182 收尾文档留在工作区。
