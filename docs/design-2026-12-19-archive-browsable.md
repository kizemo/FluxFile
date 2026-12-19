# 设计：归档作为可浏览文件夹（批次 90）

日期：2026-12-19
状态：已实现（本批不发布、不升版本号）
关联：`docs/handoff-2026-12-19-fluxfile-b89-release-5.1.3.md` §5 第 1 项；`docs/open-items-2026-11-24.md`

## 1. 目标

把压缩包（首期仅 **zip**）当成只读文件夹浏览：在文件浏览器里双击 `.zip` 进入归档内部，
能看到归档里的目录与文件（名称 / 大小 / 修改时间 / 类型 / 目录直接子项数），
支持面包屑导航、地址栏输入、向上/后退前进与标签页，不破坏原有右键「解压到」链路。

非目标（明确不做）：
- 不浏览 rar / 7z / tar / gz 等格式（后端返回明确错误）。
- 不做「临时解压到目录再浏览」的预览机制；读取完全走内存索引。
- 不向归档内写入 / 粘贴 / 新建 / 删除 / 重命名（只读，前后端双重闸门）。
- 不在归档内直接打开/预览条目内容（沿用现有 `opensAsFile` 行为，归档内文件不触发再次进入）。
- 不新增 UI 文案 / 不改 17 个语言包。

## 2. 路径协议

```
sfm://archive/<归档本机绝对路径（正斜杠）>::<归档内相对路径（正斜杠，无首尾斜杠，根为空）>
```

- 根规范形：`sfm://archive/C:/Users/demo/a.zip::`
- 子目录：`sfm://archive/C:/Users/demo/a.zip::docs/readme`
- 分隔符选 `::`：Windows 文件名不允许 `:`（盘符单个冒号除外），归档本机路径里不会出现 `::`。
- UNC 归档路径保留 `//server/share/a.zip`。
- 内部段拒绝空段、`.`、`..`、含 `:` 或 NUL 的段；`\` 归一到 `/`。
- scheme 大小写敏感（与 `sfm://remote` 契约一致；`path_site` 只在 Remote 之后判定）。

## 3. 后端

### 3.1 `path_site.rs`
`PathSite` 增加 `Archive` 变体（第五态）。`site_of` 在 `Remote` 之后、`ShellNamespace` 之前判定
`has_archive_scheme`（整段等于 `sfm://archive` 或前缀后紧跟 `/`）。所有既有 `!= Local` /
`== ShellNamespace` 调用方（file_lock、clipboard_source 等）自动拒绝归档路径。

### 3.2 `archive/browse.rs`
- `is_archive_path` / `parse_archive_path` / `build_archive_path`。
- `read_archive_dir(path, include_hidden, include_item_counts) -> Result<DirContents, String>`：
  - 仅 `ArchiveFormat::Zip`；其它返回明确错误。
  - 一次遍历 `ZipArchive` 收集条目（原始名字节、size、is_dir、修改时间）。
  - 条目名解码：合法 UTF-8 直接用；否则 `detect_zip_entry_encoding` 探测后
    `decode_zip_entry_path_str` 解码，失败退回 lossy。
  - 构建内存目录树（隐式父目录补齐）；跳过含 `..`/非法段的危险条目。
  - 列目标内部路径的直接子项：目录 `size=0`、`item_count=Some(直接子项数)`（仅请求时）、
    `mime=None`；文件 `size`、`mime` 复用 `get_mime_type`、时间来自 `last_modified()`。
  - `DirEntry.path` 为规范化归档路径；排序 `(!is_dir, name.to_lowercase())`；
    `DirContents.path` 为规范化归档路径；`opened_directory_times` 取归档文件元数据时间。
- `stat_archive_entry(path) -> Result<DirEntry, String>`：根合成归档本身的目录条目；
  内部节点查树；不存在返回明确错误。
- IPC 契约不变：仍由 `read_dir` / `get_dir_entry_with_timeout` 承载（`dir_reader/read.rs`
  按 `site_of == Archive` 路由），前端无需新命令、新权限。

## 4. 前端

- 新增 `src/utils/archive-paths.ts`：解析/构造/父级/显示名。零依赖，避免与 `normalize-path` 循环。
- `normalize-path.ts`：`getPathLeafName` / `getPathDisplayName` / `getParentPath` /
  `isSameOrDescendantPath` 接入归档分支（根父级 = 归档本机父目录）。
- `archive-formats.ts`：新增 `isBrowsableArchiveExtension`（当前仅 `zip`）。
- `resolve-navigable-item-target.ts`：本地 `.zip` 文件双击 → `{ targetPath: 根归档路径, opensAsFile: false }`。
- `address-bar-parts.ts`：新增归档分支：本机目录段（递归复用既有逻辑，全部禁用拖放）+
  归档文件名段 + 内部各级段；解析失败返回 `[]`。
- `virtual-locations.ts`：`getNavigableParentPath` 归档早分支；`resolveDirectoryContents` /
  `resolveDirEntry` 走默认 IPC（后端已路由）。
- 只读闸门：`use-file-browser-selection.ts`（pasteItems / handleExternalDrop / createNewItem）、
  `use-file-browser-drag-session.ts`、`use-file-browser-dir-sizes.ts`、
  `use-file-browser-navigation.ts`（本地目录监听/子目录统计排除，读取失败不兜底跳默认目录）。

## 5. 测试与验收

- Rust：`archive/browse.rs` 单测（根/子目录/隐式目录/item_count/mime/中文名/危险路径跳过/
  非 zip 报错/路径往返/stat/不存在）；`path_site.rs` 归档用例。
- 前端：`archive-paths` 单测、`resolve-navigable-item-target` zip 用例、address-bar-parts 归档面包屑用例。
- 门禁：`npm run check` + `cargo test --lib`。
- 真机验收：release 打包产物 + 夹具 zip，备份用户数据 → 灌夹具 → 截图取证 → 杀进程 → 恢复并核对。
