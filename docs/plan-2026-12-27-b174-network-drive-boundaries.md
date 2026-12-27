# 批次 174 计划：网络驱动器挂载对话框剩余边界真机补验（隔离桌面沙箱）

- 日期：2026-12-27
- 版本：5.1.3（不升版、不提交、不推送）
- 前置：`docs/handoff-2026-12-27-fluxfile-b173-dialog-esc-focus.md` §8（未验证边界）与 §9 第 1 项
- 约束：用户「软件调试不得占用前台鼠标键盘」继续生效 ⇒ 真机验收跑 `CreateDesktop` 隔离沙箱（AGENTS.md §2.8 / §2.11）。

## 1. 目标

批次 165 把「网络驱动器」接入原生壳，但规格 §6.12.6 与 b165 handoff §57 仍列出未验边界。本批按 b173 §9 第 1 项补验可脚本化的 4 项：

1. **盘符留空自动分配**：主机 / 共享名填好后盘符留空 → 点「挂载」→ `net use *` 自动分配盘符（Windows 惯例从 Z 往下），成功 toast 报出盘符，设置页网络驱动器卡片出现该行，`net use` 与盘内文件可核对。
2. **卸载该行**：设置页卡片点「卸载」→ 行消失、`net use` 里映射消失（顺带回补 b165 t4 的同一路径）。
3. **挂载失败错误行 ＋ 字段内容不丢**：共享名不存在 → `net use` 失败（System error 67）→ 错误行留在面板里、面板不关、主机 / 共享名 / 盘符字段内容保持不变；点取消后关框。
4. **X 关闭与点遮罩关闭**：打开「添加网络驱动器」后分别点右上角 X、点遮罩空白 → 面板关闭且页面回到开框前（帧与基线一致）。

不做：

- **带凭据（用户名 / 密码）挂载**：本机没有可用的独立 SMB 测试账号，创建 OS 本地用户属于改系统账号且需用户批准 ⇒ 记未验边界，不擅自建户。
- **左轨远程悬停面板「网络驱动器」项点击**：纯 `PostMessage` 的 `WM_MOUSEMOVE` 不触发 Slint 悬停（b172 结论），沙箱内不可驱动；不做交互桌面操作（违反不占前台约束）⇒ 记未验边界。
- 非 SMB 协议、网盘 OAuth、其它 DPI、b170 遗留边界。

## 2. 技术前提（本轮盘上实测）

- 沙箱探针 `b172-probe.ps1` 的点位已含 `net-card-add`、`net-field-host|share|drive|user|password`、`net-mount-confirm|cancel|close|scrim`、`net-card-unmount-0`、`net-scan`、`net-scan-row-0`。
- **沙箱 `PostMessage(WM_CHAR)` 键入的限制（b156 已知）**：标点被丢弃、大写转小写（`reports/b174-probe1.log` 实测 `127.0.0.1` 在主机框里变成 `127001`、`FluxFileProbe174` 变成 `fluxfileprobe174`，截图 `_acceptance/b174-network-drive/probe1/b174p1-filled.png`）。⇒ 本批用全小写主机名 `localhost`（解析到 127.0.0.1）与全小写共享名 `fluxfileprobe174`；失败轮共享名用 `nosuchshare174`、盘符填 `q`（单字母）。
- 手工验证（脚本 `.superpowers/sdd/b174-net-probe.ps1`、`b174-net-probe2.ps1`）：`net use * \\localhost\FluxFileProbe174 /persistent:no` 成功自动分配 Z:；`net use * \\localhost\nosuchshare174` 3.4 秒失败并返回 `System error 67 has occurred. The network name cannot be found.`；共享名大小写不敏感；测试创建的映射已用 `b174-net-clean.ps1` 清空（`net use` 列表为空）。
- 后端实现：`native_ui.rs::save_network_mount`（L2329）→ `dir_reader::mount_network_share_blocking` → `network_shares::mount_network_share`：盘符空 ⇒ `net use * <unc>` 成功后 `find_mapped_drive_letter(unc)` 取实际盘符，返回 Ok(letter)；失败 ⇒ `net use failed (exit code N): <stderr>` 写入 `network-mount-error`，**字段不清空**（只 set error + busy=false + refresh_drive_models）。X / 取消 / 点遮罩都走 `form-cancel()` → 关面板 + `network-mount-cancel`。

## 3. 用例矩阵（5 轮 s1–s5，沙箱，共用同一临时共享 `FluxFileProbe174`→`_acceptance\b174-network-drive\share`）

| 轮 | 场景 | 动作 | 判据（帧 diff + `net use` + 磁盘真值） |
| --- | --- | --- | --- |
| s1 | 盘符留空自动分配 | 设置→远程 → `net-card-add` → 等 5s → 点主机框 `type:localhost` → 点共享名框 `type:fluxfileprobe174` → **盘符留空** → `net-mount-confirm` → 等 12s | `page->filled>=300`（开框）；`filled->mounted>=300`（关框）；驱动终态：`net use` 有映射到 `localhost\fluxfileprobe174` 的盘符（期待 Z:）、该盘 `hello174.txt` 可读；截图 `mounted` 肉眼核对卡片行与 toast；**映射保留给 s2** |
| s2 | 卸载该行 | 设置→远程 → `net-card-unmount-0` → 等 7s | `before->unmounted>=20`（卡片区变化）；驱动终态：`net use` 无该映射、原盘符根不存在 |
| s3 | 挂载失败错误行 + 字段保留 | 设置→远程 → `net-card-add` → 等 5s → 主机 `localhost`、共享名 `nosuchshare174`、盘符 `q` → 截 `filled`/`filled2` → `net-mount-confirm` → 等 8s → 截 `failed`/`failed2` → 点 `net-mount-cancel` → 等 2s 截 `closed` | 错误行矩形 `380,138,900,172` 的 `filled vs failed` ≥5；字段区矩形 `380,332,900,530` 的 `filled2 vs failed2` ≤50（字段内容不丢）；`failed vs closed` ≥300（关框前仍开）；`net use` 无新映射（无 localhost 与 Q:）；截图 `failed` 肉眼核对错误行与字段 |
| s4 | X 关闭 | 设置→远程 → `net-card-add` → 等 5s → 截 `x-open` → 点 `net-mount-close`(890,126) → 等 1.6s 截 `x-closed` | `page vs x-closed` ≤40（回到开框前）；`x-open vs x-closed` ≥300 |
| s5 | 点遮罩关闭 | 设置→远程 → `net-card-add` → 等 5s → 截 `m-open` → 点遮罩 `net-mount-scrim`(150,150) → 等 1.6s 截 `m-closed` | `page vs m-closed` ≤40；`m-open vs m-closed` ≥300 |

每轮统一：探针日志含 `WINSTATE`、`DONE`、`APP_ERR_BYTES`，无 panic；驱动每轮前 restore + 种子（空连接 / 空已知主机）；收尾 runner 清映射 + 删共享 + 杀进程 + restore。

## 4. 装置设计（`.superpowers/sdd/`，纯 ASCII）

- `b174-accept.ps1`：5 轮驱动（复用 `b172-probe.ps1`；判据统一 `MinPairs` / `MaxPairs` 字符串规格；s3 用 `filled/filled2`、`failed/failed2` 避免同一对名字两次 diff 覆盖）。
- `b174-run-accept.ps1`：校验已装 exe 与 `target\release\fluxfile.exe` 同 sha ⇒ `INSTALL_SKIP`（产品代码未改，不重打包）；建临时 SMB 共享（`net share "FluxFileProbe174=<share>" /grant:everyone,read`）；跑驱动；清理映射与共享、杀进程、restore。
- 辅助脚本：`b174-net-probe.ps1`、`b174-net-probe2.ps1`、`b174-net-clean.ps1`（本轮手工前提验证与映射清理）。

## 5. 判定口径

- 页面 / 卡片 diff 帧：逻辑像素 rect，探针自动步长采样；阈值见 §3。
- `net use` 列表逐行正则 `^\s*(?:OK\s+)?([A-Za-z]):\s+` + 行内含 `localhost\<share>`。
- 磁盘真值：`Test-Path <letter>:\hello174.txt`。
- 若发现产品缺陷：按「明显 bug 直接按推荐方案修」修复，再 `npm run check` + `scripts/build-release.cmd` + 复验并更新本计划 §7。

## 6. 验收门禁

1. 若改产品代码：`npm run check` 全绿 + 打包成功 + 记录新 exe / 安装包字节数与 SHA256；若未改：`INSTALL_SKIP` 且已装 exe sha 与 `target\release\fluxfile.exe` 一致。
2. 5 轮 `VERDICT ok=True`。
3. 收尾 `ALIVE=0`、`ACCEPT_DONE`、`ACCEPT_RUNNER_DONE`、`SHARE_REMOVED=True MAPPINGS_GONE=True`、`RESTORE manifest=47 mismatches=0 live_bytes=6028041`、`fluxfile=0`。

## 7. 实施结论

- **结果**：5 轮 s1–s5 全过（`reports/b174-run.log`，10,263 B）。逐轮 `VERDICT`：
  - s1 盘符留空自动分配：`ok=True pairs=page->filled>=300(759),filled->mounted>=300(687) frames=True extra=True panics=0 err_bytes=44 detail=letter=Z mapped=True file=True`
  - s2 卸载行 0：`ok=True pairs=before->unmounted>=20(38) frames=True extra=True panics=0 err_bytes=0 detail=leftover= gone=True`
  - s3 挂载失败错误行 + 字段保留：`ok=True pairs=filled->failed>=5(67),failed->closed>=300(763),filled2->failed2<=50(0) frames=True extra=True panics=0 err_bytes=0 detail=mapped=False`
  - s4 X 关闭：`ok=True pairs=x-open->x-closed>=300(758),page->x-closed<=40(0) frames=True extra=True panics=0 err_bytes=0 detail=n/a`
  - s5 点遮罩关闭：`ok=True pairs=m-open->m-closed>=300(758),page->m-closed<=40(0) frames=True extra=True panics=0 err_bytes=0 detail=n/a`
- **产品改动**：无（复用 b173 exe：`INSTALL_SKIP installed exe matches the built exe sha=6AA17A5E30D3ECCCF08B329B69A5EB7DF5842160C4296D47FEE598F3803867C3`）；无需重跑门禁 / 打包。
- **技术前提与装置**：沙箱 `PostMessage(WM_CHAR)` 丢标点、大写变小写（`reports/b174-probe1.log`：`127.0.0.1` → `127001`；`FluxFileProbe174` → `fluxfileprobe174`），改用 `localhost` 全小写主机 + `fluxfileprobe174` / `nosuchshare174` 共享名；手工前提 `b174-net-probe.ps1` / `b174-net-probe2.ps1`，清理 `b174-net-clean.ps1`；驱动 `b174-accept.ps1`（10,162 B）、runner `b174-run-accept.ps1`（5,165 B）复用 `b172-probe.ps1`，runner 临时共享 `FluxFileProbe174`（`net share … /grant:everyone,read`）。
- **观察项**：s1 `APP_ERR_BYTES=44` 为 `[native-ui] drive-connected: Z:\ focus=true` 诊断行（无 panic）；runner 进程退出码 2 来自收尾 `net share FluxFileProbe174` 探测共享已删返回 2 留在 `$LASTEXITCODE`（脚本正常打印 `ACCEPT_RUNNER_DONE`，所有收尾断言通过）。
- **收尾**：每轮与最终 `RESTORE manifest=47 mismatches=0 extra_moved=0 live_files=47 live_bytes=6028041 root_restored=3 root_mismatch=0 root_extra_moved=0 proc_final=0`；`ALIVE=0 ACCEPT_DONE ACCEPT_RUNNER_DONE`；`SHARE_REMOVED=True MAPPINGS_GONE=True`；`fluxfile=0`、`net use` 无残留映射、共享已不存在。
- **截图肉眼核对**：`out-s1/b174s1-mounted.png`（网络驱动器卡片行「数据 / Z:/ / NTFS · 可用 41.6 GB / 共 431.0 GB / 卸载」）；`out-s3/b174s3-failed.png`（错误行「net use failed (exit code 2): 发生系统错误 67。」+ 主机 `localhost` / 共享名 `nosuchshare174` / 盘符 `q` 保留）。
- **证据**：`_acceptance/b174-network-drive/` 共 78 文件 / 8,893,088 B（`out-s1..s5`、`probe1`、`share`、`fixture`）；日志 `reports/b174-run.log`、`b174s1..s5.log`、`b174-probe1.log`。
- **文档回写**：规格 §6.12.5 批次 174 证据段 + §6.12.6 网络驱动器行；`docs/open-items-2026-11-24.md` 末尾三行；新 handoff `docs/handoff-2026-12-27-fluxfile-b174-network-drive-boundaries.md`。
