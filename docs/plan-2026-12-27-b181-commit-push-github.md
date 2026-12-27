# 批次 181 计划：提交 b179 之后的文档改动并推送到 GitHub

> 批次编号 181 ｜ 日期 2026-12-27 ｜ 版本 5.1.3（**未升版、未发布**）
> 上一棒：批次 180（`docs/handoff-2026-12-27-fluxfile-b180-remove-failures-thousand.md` §9 第 1 项）
> 授权：用户指令「授权提交推送到GitHub」

## 1. 背景

- b179 把 b162–b178 提交为 `505d6d4d` 并打快照 tag `b178-snapshot`，但只做了本地提交与本地 tag，未推送。
- b179 收尾与 b180 收尾产生的文档改动挂在工作区（`git status --porcelain=v1 -uall` 共 6 条：3 修改 + 2 未跟踪的 b179/b180 plan + 1 个无关文件 `.workbuddy-ai/memory/2026-12-21.md`）。
- 用户本轮明确授权「提交推送到GitHub」。

## 2. 目标

1. 排除无关文件 `.workbuddy-ai/memory/2026-12-21.md`，按显式路径提交 5 个文档改动文件（禁止 `git add -A` / `git add .`）；
2. 提交标题必须英文，提交前后跑 `npm run verify:commit-subject-language`；
3. 推送到远端 `origin`（`https://github.com/kizemo/FluxFile.git`）的 `main`，并补推远端缺失的快照 tag `b178-snapshot`；
4. 回读远端 `ls-remote` 与工作区状态；
5. 落盘 b181 计划、交接、规格 §6.12.5/§6.12.6、AGENTS 代理坑 §2.29、台账末尾三行，并把本批文档改动提交推送。

## 3. 执行与结果

### 3.1 第一次提交（工作区 5 个文档文件）

- `git add -- AGENTS.md docs/open-items-2026-11-24.md docs/ui-parity-spec-slint-rewrite.md docs/plan-2026-12-27-b179-commit-tag-b162-b178.md docs/plan-2026-12-27-b180-remove-failures-thousand.md` → `STAGED=5`。
- `npm run verify:commit-subject-language` → `OK    HEAD 全历史 + 待提交标题都没有中文。`（退出码 0）。
- `git commit -m "docs: record batch 180 thousand-row removal stress round and refresh ledger"` → `ca326378a5457cbca9217103f6bc29b72c0ab3d3`，5 files changed / 103 insertions(+) / 2 deletions(-)，父提交 `505d6d4d`。

### 3.2 推送（代理故障 → 直连绕过）

- `git ls-remote` / `git push` 首次报 `schannel: failed to receive handshake, SSL/TLS connection failed`（exit 128）；`-c http.version=HTTP/1.1` 无效。
- 诊断：`~/.gitconfig` 配代理 `http://127.0.0.1:7897`（`verge-mihomo` 在监听）；`curl -x proxy http://example.com` 得 `502 Bad Gateway`，HTTPS CONNECT 返回 200 后同样握手失败 ⇒ 代理上游故障。直连 `curl.exe https://api.github.com` / `https://github.com` 返回 `200 OK`。
- 绕过代理：`git -C <repo> -c http.proxy= -c https.proxy= -c http.version=HTTP/1.1 …`（空值覆盖 config，不改用户全局配置）。
- `ls-remote --heads origin main` 原值 `bb3b2d53fd7b1b57d24ec8f0f74cc2ed52512dfd`；`fetch origin main` 后 `git status -sb` 为 `ahead 38`、`HEAD..origin/main` 为空（无分叉）。
- `git push origin main` → `bb3b2d53..ca326378  main -> main`（退出码 0）。
- tag 对比：本地 87 个、远端 86 个（`ls-remote --tags` 去掉 `^{}` peel 与 `refs/tags/` 前缀），仅缺 `b178-snapshot` ⇒ `git push origin refs/tags/b178-snapshot` → `* [new tag] b178-snapshot -> b178-snapshot`（退出码 0）。
- 回读：`ls-remote --heads origin main` = `ca326378a5457cbca9217103f6bc29b72c0ab3d3`；`ls-remote --tags origin b178-snapshot` = `33a1e160667fabcc3b785388864d670810dc8e9f`（annotated tag 对象，解引用 → `505d6d4d`）；工作区仅剩 `?? .workbuddy-ai/memory/2026-12-21.md`。

### 3.3 第二次提交（b181 收尾文档）

- 本批计划 / 规格 / AGENTS §2.29 / 台账三行共 4 个文件另以英文标题提交并推送（结果见交接与最终回读）。

## 4. 通过判据

- 两次提交均只含显式路径、提交标题英文且过 `verify:commit-subject-language`；
- 远端 `refs/heads/main` 与本地 `HEAD` 同值；`refs/tags/b178-snapshot` 存在且指向 `505d6d4d`；
- 未升版（仍 5.1.3）、未发版、未改受保护常量、未动 `.workbuddy-ai/`。
