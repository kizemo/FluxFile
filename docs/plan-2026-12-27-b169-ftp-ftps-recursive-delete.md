# 批次 169 计划：FTP 与 FTPS 递归删除真机点验（产品代码零改动）

- 日期：2026-12-27
- 版本：5.1.3（不升版、不改产品代码、不重新打包）
- 前置：`docs/handoff-2026-12-27-fluxfile-b168-recursive-remote-delete.md` §4 与 §6 第 2 项（候选 A）；§6.12.6「目录内容的写操作与传输」行保留的「FTPS 递归未真机点验」边界
- 结论（已回填）：**三轮全过**——`VERDICT f1 / e1 / i1 ok=True`（每轮 `dele=2 rmd=2 ordered=True reload=True tree_gone=True keep_there=True left_files=1 left_dirs=0`，`APP_ERR bytes=0 panics=0`；f1 `tls_ok=0 auth_tls=0`、e1 `tls_ok=9 auth_tls=9`、i1 `tls_ok=9 auth_tls=0`）；收尾 `ALIVE=0 ACCEPT_DONE ACCEPT_RUNNER_DONE`、三轮及收尾 `RESTORE manifest=47 mismatches=0 extra_moved=0 live_files=47 live_bytes=6028041 root_restored=3 root_mismatch=0 root_extra_moved=0 proc_final=0`。首轮 f1 误判 `ok=False` 属驱动 `$tlsOk` 运算符优先级 bug（已修并全量重跑，首轮日志 `reports/b169-run-first.log`）。交接：`docs/handoff-2026-12-27-fluxfile-b169-ftp-ftps-recursive-delete.md`。

## 1. 目标

批次 168 把原生远程页的目录删除改为 `remote::remove_tree` 后序递归，但真机验收只跑了 SFTP（t1 递归删除 / t2 部分失败 / t3 取消）。本批在不改产品代码、不重新打包的前提下，复用已装的 b168 release 产物（`D:\Program Files\FluxFile\fluxfile.exe`，105,651,200 B / SHA256 `4ADA862545D5E06B57E1AF20A9118B6F78F238CD46A7C9E0DB4E65B35CB17CB0`），在另外三种 FTP 系协议上点验「删除非空目录」：

| 轮次 | 协议 | 协议字符串 | 端口 | 夹具 |
| --- | --- | --- | --- | --- |
| f1 | 纯 FTP（无 TLS） | `ftp` | 2121 | `b159-ftps-server.py` 不带 `--tls-cert` |
| e1 | FTPS 显式 | `ftps_explicit` | 2122 | `b159-ftps-server.py --tls-cert --tls-key` |
| i1 | FTPS 隐式 | `ftps_implicit` | 2123 | `b159-ftps-server.py --tls-cert --tls-key --implicit` |

## 2. 方案

1. 夹具服务根（`_acceptance/b169-ftp-recursive-delete/serveroot`）每轮重建为：`tree/a.txt`、`tree/sub/b.txt`、`keep.txt`。
2. 连接种子：沿用批次 161 的做法直接写入应用数据目录三份文件（`user-remote-connections.json` / `remote-credentials.json` / `remote-known-hosts.json`，密文与 X.509 指纹取自 `_acceptance/b159-remote-protocols/certs/prep-info.json`）。
3. 探针：复用 `.superpowers/sdd/b158-probe.ps1`，动作序列＝批次 161 的 `$Open`（悬停左轨远程 → 远程面板设置 → 点连接行两次进入列表）＋ 选中 `remote-page-entry-0`（目录 `tree` 排在文件前）→ `remote-page-delentry` → 截图确认框 → `confirm-delete` → 截图 toast → 等 4 秒截图终态 → `winstate`。
4. 判据（每轮 `VERDICT ok=True`）：
   - 服务器日志出现 **2 条 `CMD DELE`**（`a.txt`、`b.txt`）与 **2 条 `CMD RMD`**（`sub`、`tree`），且后序成立（与兄弟遍历顺序无关）：`DELE b.txt` 早于 `RMD sub`、`RMD sub` 早于 `RMD tree`、`DELE a.txt` 早于 `RMD tree`；
   - `RMD tree` 之后还有至少一条列目录命令（`MLSD` / `LIST`，删完重载列表）；
   - 服务根磁盘只剩 `keep.txt`（`tree_gone=True keep_there=True left_files=1 left_dirs=0`）；
   - TLS 轮次 `tls_ok>=1`（显式另有 `auth_tls>=1`），纯 FTP 轮 `tls_ok=0`；
   - `APP_ERR bytes=0 panics=0`（部分失败日志为空）。
5. 确认框截图 `*-confirm.png` 与终态截图 `*-done.png` 肉眼核对；不验收取消 / 部分失败（SFTP 已在 b168 覆盖，编排与协议无关）。

## 3. 不做

- 不改产品代码、不改单测、不重新打包（`npm run check` 与 `cargo test` 不需要重跑，b168 已全过）。
- 不做网盘 provider 递归删除（§6.12.6 对应未做项保留）。
- 不重复 SFTP 轮次（b168 已验）。

## 4. 验收与收尾

- 装置：`.superpowers/sdd/b169-accept.ps1`（三轮驱动）、`.superpowers/sdd/b169-run-accept.ps1`（停进程 → 核对已装 exe 与 built exe 哈希一致 → 跑三轮 → 停进程 → restore），均纯 ASCII。
- 日志：`reports/b169-run.log`、`reports/b169f1.log` / `b169e1.log` / `b169i1.log`；服务端日志与截图：`_acceptance/b169-ftp-recursive-delete/srv-f1.log` 等与 `out-f1` / `out-e1` / `out-i1`。
- 收尾必须：先杀进程再 restore，核对 `RESTORE manifest=47 mismatches=0 extra_moved=0 live_files=47 live_bytes=6028041 root_restored=3 root_mismatch=0 root_extra_moved=0 proc_final=0`、`ALIVE=0`、`ACCEPT_DONE`、`ACCEPT_RUNNER_DONE`。
- 回写：本计划「结论」、新交接 `docs/handoff-2026-12-27-fluxfile-b169-ftp-ftps-recursive-delete.md`、`docs/ui-parity-spec-slint-rewrite.md` §6.12.5 批次 169 证据段与 §6.12.6 对应行、`docs/open-items-2026-11-24.md` 末尾三行。
