# 批次 163 计划：传输类操作超时口径改为「无进展（空闲）超时」

## 1. 背景

批次 161 的评估（`docs/ui-parity-spec-slint-rewrite.md` §6.12.5 批次 161 证据段的
「`SFTP_OPERATION_TIMEOUT` 口径评估」）指出：`SFTP_OPERATION_TIMEOUT = 30 s` 被
`with_timeout` 包在**整次操作**外层（建连 + 握手 + 整份读 / 写），`ftp_provider.rs` /
`ftps_provider.rs` 共用同一常量；于是传输类操作受「整次 30 秒」上限约束，与文件大小无关 ——
48 MB 走 1.5 MB/s 的链路需要约 32 秒，旧口径会在 30 秒处整体掐断，与是否有进展无关。
批次 161 给出的建议口径：

- 元数据类（列目录 / 属性 / 建目录 / 改名 / 删除 / 权限）保留整次 30 秒；
- 传输类（`read_file` / `write_file*`）改「无进展（空闲）超时」（每收到 / 写完一块重置计时）；
- 取消令牌优先于超时。

## 2. 目标与非目标

**目标**

1. 新增 `src-tauri/src/remote/timeout.rs`：`IdleClock`（「无进展」计时器）、
   `with_idle_timeout`（在无进展超时下运行一个 future）、`prefer_cancelled`（取消优先于超时）。
2. SFTP / FTP / FTPS 三个 provider 的**传输类**操作改为无进展超时：
   - SFTP：`read_file`（由 `sftp.read` 改为 `open` + 分块 `read` 循环，每块 `touch`）、
     `write_file` / `write_file_with_progress` / `write_file_with_progress_cancellable`
     （逐块 `touch`；可取消版外加 `prefer_cancelled`）；
   - FTP：`read_file`（`read_listing` 分块读，每块 `touch`）、三个上传入口（进度回调里 `touch`；
     可取消版外加 `prefer_cancelled`）；
   - FTPS：`read_file` / 三个上传入口（此前传输路径**完全没有**超时包裹，这次一并加上无进展超时）。
3. 元数据类操作**不动**：SFTP 的 `with_timeout`（列目录 / 属性 / 建目录 / 改名 / 删除 / 权限）
   与 FTP 的 `tokio::time::timeout`（list / make_dir / remove / rename）保持整次 30 秒。
4. 单元测试：`timeout.rs` 模块内用 `#[tokio::test(start_paused = true)]` 精确验证
   「无进展即放弃」「`touch` 重置截止时间」「取消优先于超时」「成功结果不被过期令牌改写」。

**非目标（本批不做）**

- 不动网盘 provider 的超时（百度 / 夸克 / 阿里 / OneDrive 各自的口径在各自文件里，本批不碰）。
- 不做「上传失败也清理半截远端文件」（批次 161 记录为待评估，仍是现状：只有**取消**分支删除半截文件）。
- 不动任何 `.slint` / 前端 / 原生壳代码；不改 UI。
- `SFTP_OPERATION_TIMEOUT` / `FTP_OPERATION_TIMEOUT` / `FTPS_OPERATION_TIMEOUT` 的数值不变（30 秒）。

## 3. 设计

### 3.1 `remote/timeout.rs`

```rust
pub struct IdleClock { timeout: Duration, started: tokio::time::Instant, last_touch_ms: AtomicU64 }

impl IdleClock {
    pub fn new(timeout: Duration) -> Self;
    pub fn touch(&self);              // 记一次进展：把「多久没有动」的计时归零
    pub fn remaining(&self) -> Duration; // 距「无进展满 timeout」还剩多久（已超时为零）
    pub fn idle_error(&self, what: &'static str) -> RemoteError;
}

pub async fn with_idle_timeout<T>(clock: &IdleClock, what: &'static str,
    work: impl Future<Output = Result<T, RemoteError>>) -> Result<T, RemoteError>;
pub fn prefer_cancelled<T>(outcome: Result<T, RemoteError>,
    is_cancelled: &(dyn Fn() -> bool + Send + Sync)) -> Result<T, RemoteError>;
```

- `with_idle_timeout` 循环 `select!{ biased; result = &mut work => return result, _ = sleep(clock.remaining()) => {} }`；
  `sleep` 醒来后重读 `remaining()`：被 `touch` 过就继续睡；剩余为零则返回
  `RemoteError::disconnected("{what}超过 N 秒没有任何进展，已放弃这次操作")`（与既有超时错误同属 `Disconnected`）。
- `IdleClock` 用 `tokio::time::Instant`（不是 `std::time::Instant`）记录时间：测试里 `time::pause` 能冻结它，
  超时逻辑才能用不睡真时间的方式精确断言。
- `prefer_cancelled`：仅在 `outcome.is_err()` 且 `is_cancelled()` 为真时改写成
  `RemoteError::protocol("传输已取消")`（与各 provider 块间取消的文案一致）。

### 3.2 接线点

| 文件 | 函数 | 改法 |
| --- | --- | --- |
| `sftp_provider.rs` | `read_file` | `sftp.read` → `open` + 分块 `read(64 KiB)`，每块 `clock.touch()`；`open_sftp_session` 之后 `touch()` 一次 |
| `sftp_provider.rs` | `write_file` | 整份 `write_all` → 按 `REMOTE_WRITE_CHUNK_BYTES` 分块，每块 `touch()` |
| `sftp_provider.rs` | `write_file_with_progress` / `_cancellable` | 每块 `touch()`；可取消版返回前 `prefer_cancelled` |
| `ftp_provider.rs` | `read_file` / `retrieve_via_control` / `read_listing` | `retrieve_via_control` 多一个 `clock: &IdleClock` 参数；`read_listing(data, Option<&IdleClock>)` 分块读并 `touch`；列表走 `None` |
| `ftp_provider.rs` | `write_file` / `_with_progress` / `_cancellable` | 进度回调里 `clock.touch()`；可取消版 `prefer_cancelled` |
| `ftps_provider.rs` | `read_file` / `write_file` / `_with_progress` / `_cancellable` | 同 FTP，外加原本没有的超时包裹（`with_idle_timeout`） |

元数据类（`list` / `stat` / `make_dir` / `set_permissions` / `get_permissions` / `remove_path` /
`rename_path`）的包裹一律保持原样。

## 4. 验收判据

1. **单元测试**：`scripts\build-release.cmd cargo-test reports\b163-cargo-test.log` 全绿
   （`timeout.rs` 新增 ≥ 4 条；既有 2150+ 条全过）。
2. **门禁**：`npm run check` 全绿（`CHECK_EXIT=0`）。
3. **打包**：`scripts\build-release.cmd`（后台、内部重定向到 `reports/build-guarded.log`、不挂管道）
   `BUILD_EXIT=0`；安装包落到 `release\local-builds\FluxFile_5.1.3_x64-setup.exe`。
4. **真机两轮**（release 产物，靶子只绑 `127.0.0.1` 的 SFTP 夹具，用户真实远端零写操作）：
   - **s1（慢链路大文件上传成功）**：SFTP 夹具 `--write-bps 1200000`（1.2 MB/s），上传 48 MB
     `big-upload.bin` —— 总量约 42 秒 **> 30 秒**。旧口径（整次 30 秒）会在 30 秒处掐断；新口径
     应传完：服务端 `CMD CLOSE ... written=50331648`、远端文件大小与 SHA 与本地一致、`remove=0`。
   - **s2（停摆上传被空闲超时放弃）**：SFTP 夹具 `--write-bps 300`（每 32 KB 写包阻塞约 109 秒，
     远超 30 秒）→ 上传开始后约 30 秒无进展即放弃：服务端有 `CMD WRITE_BEGIN` 但无
     `CMD CLOSE written=50331648`，远端文件小于 48 MB（半截），`APP_ERR bytes=0 panics=0`，
     应用仍存活（`WINSTATE visible=True`）。
5. **文档**：规格 §6.12.5 新增批次 163 证据段、§6.12.6 超时口径那一行改写为「批次 163 已改」；
   `docs/open-items-2026-11-24.md` 追加批次 163 条目与取证指针；handoff 落盘。
6. **用户数据**：每轮「先杀进程 → 再 restore」，收尾回读 `RESTORE manifest=47 ... live_bytes=6028041`。

## 5. 风险与回退

- 改动全在 `src-tauri/src/remote/`，不动 `.slint`，前端与原生壳零影响；
  回退只需还原 `timeout.rs` 与三个 provider 的传输函数。
- 空闲超时可能让「慢而不断」的传输不再被 30 秒掐断 —— 这正是本批目标；
  真停摆仍会在 30 秒内放弃，不会无限挂起。
- 可取消上传的「取消优先」：`prefer_cancelled` 只改错误种类与文案，
  调用方 `remote::transfer` 的取消分支原本就按令牌判断、会删半截远端文件。
