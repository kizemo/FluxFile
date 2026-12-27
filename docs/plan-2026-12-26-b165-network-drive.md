# 批次 165 计划：网络驱动器接入原生壳（Slint native shell）

## 1. 背景

- handoff b164 §8 剩余候选 ②：原生壳「网络驱动器」入口只有占位 toast
  （`native_ui.rs` 的 `on_remote_network_clicked`），设置页远程分类也没有网络驱动器列表；
  而 Vue 版已有完整参照：
  - `src/modules/home/components/mount-dialog.vue`（Windows 仅 SMB，打开自动扫描，点结果行回填）；
  - `src/modules/settings/ui/categories/remote/network-drives-section.vue`（列出 `drive_type === "Network"` 的驱动器）。
- 后端命令早已齐备：`dir_reader::commands::{mount_network_share, scan_network_shares}`、
  `mount::disconnect_drive`，均已注册于 `lib.rs`。
- `docs/ui-parity-spec-slint-rewrite.md` §6.12.6 边界表「「网络驱动器」接入（后端命令齐备，原生壳零接线）」。

## 2. 目标与非目标

**目标**

1. 设置页「远程」分类改为上下两块卡片：上「已信任的主机」，下「网络驱动器」
   （标题 ＋ 说明 ＋「刷新」「添加网络驱动器」按钮 ＋ 列表 / 空态；每行名称 / 路径 / 容量，行尾「卸载」）。
2. 新增窗口层浮层 `src-tauri/ui/components/network-mount-dialog.slint`（560×520，scrim）：
   主机 / 共享名 / 盘符 / 用户名 / 密码 五个字段 ＋「扫描网络共享」＋ 扫描结果列表（点行回填主机与共享名）
   ＋ 错误行 ＋ 取消 / 挂载 ＋ X ＋ Esc 关闭；打开时自动聚焦主机输入框。
3. `native_ui.rs` 接线：
   - 阻塞入口 `scan_network_shares_blocking` / `mount_network_share_blocking` / `disconnect_drive_blocking`（`dir_reader.rs`）；
   - 模型 `NetworkDriveRow` / `NetworkShareRow`（`models.slint`）；
   - `refresh_drive_models` 同时刷新滑轨与设置页驱动器模型（启动、挂载 / 卸载 / 刷新时）；
   - 扫描 / 挂载 / 卸载全部丢后台线程，经 `invoke_from_event_loop` 回写 UI；
   - 左轨远程悬停面板「网络驱动器」项改为：关面板 → 切设置页 → `remote` 分类 → 刷新已信任主机与驱动器模型。
4. 校验：协议固定 SMB；主机 / 共享名必填；盘符可空（后端自动分配）；用户名 / 密码可空（匿名）。
5. 单测：扫描结果行渲染（有共享名 ⇒ `\\host\share`；仅主机 ⇒ `\\host` ＋ 提示手动填写共享名）。

**非目标**

- 不做网盘 OAuth 授权（§6.12.6 另一行，仍开放）。
- 不支持非 SMB 协议（NFS / WebDAV）—— 与 Vue 版 Windows 口径一致。
- 不改驱动器滑轨的显示名逻辑、不动 Explorer 侧的网络位置。
- 不新增设置项、不改 `user-settings.json` 结构。

## 3. 设计要点

- 挂载参数 `NetworkShareParams { protocol: "smb", host, port: None, username, password, remote_path: share, mount_name: share, drive_letter }`；
  空用户名 / 密码 / 盘符一律传 `None`。
- 挂载成功后清空错误与密码、关面板、刷新模型、弹 success toast「已挂载网络驱动器 / <share> 已映射为 <letter> 盘。」（无盘符时「<share> 已挂载。」）。
- 挂载失败：错误行留在面板里、字段保留，同时刷新模型。
- 卸载：后台调 `disconnect_drive_blocking(path, mount_point, drive_type)`，成功 / 失败分别弹 toast「已卸载网络驱动器」/「卸载失败」，随后刷新模型。
- `settings-page.slint` 两张卡片等分高度：`remote-card-height: (root.height - 101px - 12px) / 2`。

## 4. 门禁与验收

- `npm run check`（含 `verify:slint-ui`、`verify:scrim`：REQUIRED_FILES 44 → 45、scrim 基线 files 33 → 34 / touchareas 89 → 96）。
- `cargo test --lib`（新增 1 条单测）。
- 后台打包 `scripts/build-release.cmd` → 真机验收：临时 SMB 共享（`net share`，验后删除）＋ release 安装包 ＋ 真实数据备份 / 恢复：
  1) 设置页远程分类显示网络驱动器卡片；
  2) 添加面板扫描到临时共享并点行回填；
  3) 填主机 / 共享名 / 盘符挂载 → 卡片出现该驱动器；
  4) 卸载 → 卡片恢复空态；
  5) 左轨远程悬停面板「网络驱动器」项跳转到设置页远程分类；
  6) 杀进程 → restore → 核对基线（47 文件 / 6,028,041 B）。
