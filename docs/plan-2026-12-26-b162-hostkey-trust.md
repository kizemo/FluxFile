# 批次 162 实施计划：宿主机密钥信任（known_hosts）原生壳接线

> 状态：**计划已定、后端契约已核对，产品代码尚未改动**（本轮调研到工具预算上限即收口，按 AGENTS.md「中间产物落盘」要求成文）。
> 方向来源：`docs/handoff-2026-12-26-fluxfile-b160-sftp-cancel-fixture-defect.md` §16.9 第 1 项推荐方案。
> 关联：`docs/ui-parity-spec-slint-rewrite.md` §6.12.6 边界表「宿主机密钥信任」行。

## 1. 目标

让原生外壳（Slint 界面）真正用起已经做好的宿主机密钥信任后端：

1. 连接 SFTP（SSH 公钥）或 FTPS（X.509 证书）时，遇到「首次见到的指纹」弹出确认框，展示 host / port / 指纹 / 密钥类型，用户确认后调用信任命令并自动重试；
2. 遇到「指纹与已记录的不一致」弹出警告框，**并排展示旧指纹与新指纹，默认动作是拒绝**；要接受必须显式删除旧记录再重新信任（与 `RemoteError::host_key_changed` 文案一致）；
3. 设置页提供「已信任的主机」列表，可逐条查看与删除（`kind` 不同的两条记录视为两行）。

## 2. 已核对的后端契约（全部盘上回读）

### 2.1 数据与判定（`src-tauri/src/remote/known_hosts.rs`）

| 项 | 行号 | 要点 |
| --- | --- | --- |
| 文件名 | L37 | `REMOTE_KNOWN_HOSTS_FILE = "remote-known-hosts.json"`，存放在 app-data 根（与 `remote-credentials.json` 并列），不是 `user-data/` |
| 版本 | L41 | `KNOWN_HOSTS_VERSION = 1`；读到时版本不认识会报错，**不是**当空处理 |
| `TrustKind` | L58–63 | `Ssh` / `X509`，serde `rename_all = "lowercase"` ⇒ 序列化为 `"ssh"` / `"x509"`；`as_str()` 同值（L65–72） |
| `KnownHostEntry` | L75–96 | camelCase：`host`、`port`、`fingerprint`、`keyType`、`addedAt`（Unix 秒）、`kind`（缺省按 `Ssh` 迁移，L94–95） |
| `HostKeyDecision` | L118–129 | `Trusted` / `Unknown` / `Changed { expected }` |
| `decide()` | L182–199 | 唯一键 `(host, port, kind)`；SSH 信任不放行 X.509，反之亦然 |
| `trust()` | L213–232 | 同名同 kind 覆盖旧记录；`added_at == 0` 时自动填当前时间 |
| `forget()` | L240–260 | 返回 `bool`（区分「删掉了」与「本来就没有」） |
| `fingerprint_matches_kind()` | L328–351 | SSH：`SHA256:` + Base64 字符集；X.509：`SHA256:` + 成对十六进制冒号串 |
| `fingerprint_shape_hint()` | L354–360 | 形状不对时的中文提示（按 kind 各一句） |

模块注释 L237–239、L148–150 明确写明：**列表属于「设置页」**，同一主机的 SSH 与 X.509 是两行、删除必须带 `kind`。

### 2.2 错误类型（`src-tauri/src/remote/error.rs`）

- `RemoteErrorKind` 11 种，含 `HostKeyUnknown`（L23，as_str `host_key_unknown`）与 `HostKeyChanged`（L28，as_str `host_key_changed`）。
- `RemoteError` 字段：`kind`、`message`、`fingerprint`（本次实际收到）、`expected_fingerprint`（仅 `HostKeyChanged` 有值）、`key_type`；camelCase，None 不写键（L91/L94）。
- 构造器：`RemoteError::host_key_unknown(host, HostKeyIdentity)`（L115）、`host_key_changed(host, identity, expected)`（L128）。
- 文案：未知时「首次连接到 {host}…请核对下面的指纹后再决定是否信任」；变更时「…可能是服务器重装了密钥，也可能是有人在中途。要继续请先删除旧记录再重新信任」。

### 2.3 已注册的命令（`src-tauri/src/remote/commands.rs` + `src-tauri/src/lib.rs`）

- `remote_list_known_hosts(app) -> Result<Vec<KnownHostEntry>, RemoteError>`（约 L808）
- `remote_trust_host(app, host: String, port: u16, fingerprint: String, key_type: String, kind: TrustKind) -> Result<(), RemoteError>`（约 L825；空 host 报「不能信任一个没有地址的主机」；指纹形状由 `fingerprint_matches_kind` / `fingerprint_shape_hint` 校验）
- `remote_forget_host(app, host, port, kind: TrustKind) -> Result<bool, RemoteError>`（约 L862）
- 注册位置：`commands.rs` L1386–1388（`lib.rs` 里另有一处 remote 命令注册块）。

### 2.4 错误从哪来（两种协议同构）

- FTPS：`remote/ftps_provider.rs` L104–111 `certificate_rejection()` 把观测槽的 `HostKeyDecision` 翻成 `host_key_unknown` / `host_key_changed`；L154–158 走 `known_hosts::decide(self.host, self.port, TrustKind::X509, &fingerprint)`。注释 L15 明确「握手失败后必须先看观测槽再报错误」。
- SFTP：`remote/sftp_provider.rs` 同构（`ftps_provider.rs` L15 注明「与 sftp_provider.rs 完全同构」；本轮未逐行核对）。

## 3. 现状缺口（为什么界面今天用不上）

1. **错误被压平成字符串**：`src-tauri/src/native_ui.rs` 里 `run_remote_listing` → `finish_remote_listing`（约 L2912）以及 `open_remote_directory`（L2679）、`open_remote_entry`、`refresh_remote_connection_models`（L3787）在用 `map_err(|error| error.message)`，只把 `message` 塞进 `remote_error` 字符串属性，`kind` / `fingerprint` / `expected_fingerprint` / `key_type` **全部丢失**。已 grep 确认：`native_ui.rs` 对 `HostKey|fingerprint|known_host|RemoteErrorKind` 除 `set_remote_error` / `rewrite_remote_error_message`（约 L2924）及单测外**零命中**。
2. **没有界面**：`src-tauri/ui/components/` 现有 `remote-*.slint` 对话框（`remote-name-dialog` / `remote-delete-confirm` / `remote-conflict-dialog` 等）里没有宿主机指纹确认框；`settings-page.slint`（回调 L52–189）与 `remote-page.slint`（回调见文件头）都**没有**任何已知主机相关属性/回调。
3. **没有接线**：`native_ui.rs` 里没有任何 `remote_list_known_hosts` / `remote_trust_host` / `remote_forget_host` 的调用点。

## 4. 实施步骤（建议按序，每步可独立编译）

### 步骤 1：后端结构化错误通道（`native_ui.rs`）

- 在 `native_ui.rs` 的远端状态结构里新增一组属性（`remote_hostkey_open`、`remote_hostkey_changed`(bool)、`remote_hostkey_host`、`remote_hostkey_port`、`remote_hostkey_fingerprint`、`remote_hostkey_expected`、`remote_hostkey_key_type`、`remote_hostkey_kind`、`remote_hostkey_message`）。
- 把 `finish_remote_listing` 与 `open_remote_directory` / `open_remote_entry` / `refresh_remote_connection_models` 的错误处理从「`map_err(|e| e.message)`」改为保留 `RemoteError`（或最小改动：新增一个辅助函数 `handle_remote_error(error: RemoteError)`，`kind` 为 `HostKeyUnknown` / `HostKeyChanged` 时填上述属性并打开弹窗，其余情况仍走 `set_remote_error(message)`）。
- `kind` 的取值：根据连接协议（`remote_connection_protocol`，约 L3006）决定 `TrustKind`：SFTP ⇒ `Ssh`，FTPS ⇒ `X509`。若协议无法判断，用 `key_type == "X509"` 兜底。
- 需要确认的地方：传输 / 写操作（上传、下载、新建、重命名、删除）是否也走同一个错误出口；若各自单独 `map_err`，一并收拢到 `handle_remote_error`，避免只有列表页能弹框。

### 步骤 2：新增确认框组件

- 新建 `src-tauri/ui/components/remote-hostkey-dialog.slint`，参照 `remote-name-dialog.slint`（6166 B）的结构与样式。
- 展示：标题（两种：信任新主机 / 主机密钥已变更）、host:port、密钥类型（`Ed25519` / `X509` 等）、指纹（长串需可换行/等宽）、`HostKeyChanged` 时并排「已记录的指纹」与「本次收到的指纹」；`HostKeyChanged` 时正文用警告语气，**主按钮是「拒绝」/「取消」**。
- 回调：`confirm()` / `cancel()`；`HostKeyChanged` 时不提供「直接信任」——按后端文案，用户应先到设置页删除旧记录，再重新连接触发「首次见到」的确认框（可只给「知道了」按钮，或在弹窗里放「删除旧记录并信任新指纹」的显式二次步骤，二选一，实现时取更简单且不误导的一种）。
- 在 `app-shell.slint` 实例化该对话框（位置与 `remote-name-dialog` / `remote-delete-confirm` 同层），并补对应 `if` 块属性与回调转发。

### 步骤 3：设置页「已信任的主机」列表

- `settings-page.slint` 新增区块：属性 `known-hosts: [KnownHostRow]`（宿主 host、port、fingerprint、keyType、addedAt、kind 字符串）、回调 `known-host-forget(host, port, kind)`、`known-hosts-refresh()`。
- `app-shell.slint` 补转发属性与回调。
- `native_ui.rs`：
  - 打开设置页（或切换到相关分页）时调 `remote::remote_list_known_hosts` 填表；
  - `on_known_host_forget` 调 `remote::remote_forget_host(app, host, port, kind)`：返回 `true` ⇒ 刷新列表 + toast「已删除」；`false` ⇒ toast「那条记录本来就不存在」；`Err` ⇒ toast 错误文案。
  - 注意 `TrustKind` 反序列化：Slint 侧传字符串，Rust 侧用 `match "ssh" / "x509"` 转回枚举，非法值直接报错不静默。

### 步骤 4：信任动作与自动重试

- 弹窗 `confirm()` → `native_ui.rs` 取当前 host / port / fingerprint / key_type / kind，调 `remote::remote_trust_host`；成功则关闭弹窗并重试刚才失败的操作（列表刷新即可；若失败发生在打开目录/条目，重试对应函数），失败则 toast `error.message`。
- 弹窗 `cancel()` → 只关闭弹窗，保留原有错误提示（或清空，与现有对话框行为一致）。

## 5. 关键设计决定（已定，不再询问）

- **列表放设置页**：`known_hosts.rs` 模块注释三处均指向「设置页」，与既有约定一致。
- **确认框放全局层**（`app-shell.slint`）：连接入口分散在远程页与导航器，放全局层才不会漏。
- **`HostKeyChanged` 默认拒绝**：后端错误文案已写明「要继续请先删除旧记录再重新信任」，界面不得提供一键覆盖旧信任的默认按钮。
- **`TrustKind` 由协议决定**：SFTP 管 SSH 公钥，FTPS 管 X.509 证书，不能用 `key_type` 文本反推（`keyType` 存的是算法名 `Ed25519` 或固定 `X509`，与 `kind` 的 `ssh`/`x509` 不是一回事）。

## 6. 门禁与真机验收清单

1. `npm run check` 必须全绿；其中新增 slint 文件会改变 `verify:scrim` 的计数（当前基线 `SCRIM_OK files=32 touchareas=85 shell=13 inventory=32 rail=54 rightEdge=138`）与 §6.12 机器台账表，需同步更新：
   - `scripts/verify-slint-ui.mjs` 的 REQUIRED_FILES；
   - `scripts/__tests__/scrim-coverage.test.mjs` 的期望值；
   - `docs/ui-parity-spec-slint-rewrite.md` 中 scrim 清单表（新增对话框的遮罩 `TouchArea` 必须登记）。
2. `node scripts/build-release.cmd` 或 `npm run tauri:build` 打包（纯 ASCII `.cmd`、内部重定向日志，不挂 stdout 管道）；真机验收只用打包产物。
3. 真机验收设计（保护真实数据：先杀进程 → 备份 → 灌夹具 → 验收 → 杀进程 → restore，基线 47 件 / 6,028,041 B）：
   - 案例 A：连一台**没信任过**的 SFTP（自起只绑 127.0.0.1 的夹具服务端）→ 弹指纹确认框 → 确认后列表出现、`remote-known-hosts.json` 多一条 `kind: "ssh"`；
   - 案例 B：把该夹具服务端的主机密钥换掉再连 → 弹「主机密钥已变更」框、两个指纹都显示、默认按钮是拒绝；
   - 案例 C：设置页列表能看到记录，删除后文件里该条消失、再连又弹首次确认框；
   - 案例 D：FTPS 同样走一遍（`kind: "x509"` 一条），确认 SSH 与 X.509 互不放行。
   - 输探针：`KEYEVENTF_UNICODE` 逐字符键入；`SetProcessDPIAware()` 开头必调；桌面用 Default 桌面检查守卫（.superpowers/sdd/b161-accept.ps1 已有 `Test-InputDesktop`）。

## 7. 风险与尚未核对点

- `sftp_provider.rs` 触发主机密钥错误的具体行号未逐个核对（触发逻辑与 FTPS 同构，断言在 `ftps_provider.rs` 已有单测）。
- 传输 / 写操作是否共用 `handle_remote_error` 的出口需要现场 grep（本轮未做，避免继续试探）。
- 已有未提交改动（`native_ui.rs`、`remote/*.rs`、多个 `src-tauri/ui/**/*.slint`）与本批同文件：改前先看 `git diff` 现状，只做增量修改，不要回退别人的改动。
- 不得 `git add -A` / 未点名不提交；本批预计涉及文件：`src-tauri/src/native_ui.rs`、`src-tauri/ui/app-shell.slint`、`src-tauri/ui/components/settings-page.slint`、新建 `src-tauri/ui/components/remote-hostkey-dialog.slint`、`scripts/verify-slint-ui.mjs`、`scripts/__tests__/scrim-coverage.test.mjs`、文档两份。

## 8. 接力 prompt（一句话）

`读 F:\soft\00selfmade\FluxFile\docs\plan-2026-12-26-b162-hostkey-trust.md 全文与 F:\soft\00selfmade\FluxFile\AGENTS.md，按第 4 节步骤实现宿主机密钥信任原生壳接线，完成 npm run check、打包与真机验收，更新规格 §6.12.5/§6.12.6、一条 open-items 条目和接力 handoff。`
