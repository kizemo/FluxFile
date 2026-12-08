# 起链记录：batch93–97 上游路线图接力链（2026-12-01）

本文件自包含：背景、用户裁决、链参数、启动器/闸门裁决、第一环事实、脏改动登记、诚实边界。
新会话读本文件 + `docs\relay.json` 即可掌握起链现场，无需回翻发起会话。

## 1. 背景与用户裁决

- 上一链（batch 84–92，9 环）已 done 收口。发起会话（mvs_6981f4ce58ec432d907906e82a764f70，标题「89」）
  完成合成 v34 + startupPage='home' A/B 真机取证后，经问卷获用户两项裁决（2026-12-01）：
  1. 上游导航面板（bd28f69f + 5a374462）**只吸收两能力**：面板内键盘导航、切换面板保留选中行/滚动位置；
     嫁接 AFM 自有 nav-sidebar，不引入第二套面板组件树；排 batch 97。#661 保持条件观察位。
  2. **重起自动接力链**推进 batch 93+。
- 裁决已落计划文档 §11（目标确认 B33）：
  `F:\soft\00selfmade\filemanager\sigma-file-manager\docs\plan-2026-12-03-batch93-upstream-roadmap.md`
  （起链时盘上 34,673 B，启动器 OK plan_doc source=argument）。

## 2. 链参数（启动器实参，盘上可复核）

- Target：`batch93-97 upstream roadmap`
- PlanDoc：`docs\plan-2026-12-03-batch93-upstream-roadmap.md`
- MaxStages：5；StageTitles（source=argument，单行文本）：
  1. batch93 guardrails: view-filter tests, flatpak tray icon, #580/#660 read-only re-review
  2. batch94 drag-cursor defect: reproduce on packaged exe, port 7f7b6e01 only if reproduced
  3. batch95 #656/#655 itemized re-review: fix only genuinely missing items
  4. batch96 real-machine and release-side closeout: one tauri:build, publishing needs user approval (blocked by design)
  5. batch97 nav-sidebar capability absorption: in-panel keyboard navigation + keep selected row on panel switch
- ExpectedHostProject：`F:\soft\00selfmade\filemanager`（parent hosting，-AllowHostMismatch 显式声明）
- InitiatorSession：`mvs_6981f4ce58ec432d907906e82a764f70`
- 模型策略：首选 `minimax/MiniMax-M3`（RELAY-ADAPTATION.md §5；日间回退 custom_provider:provider-aa5659/auto，
  夜间回退 custom_provider:provider-aa5659/deepseek-v4.1-flash-1017）。第一环实际用 M3 创建成功，未触回退。

## 3. 台账重置姿势：归档留证 + 启动器自举（不裸改 relay.json）

- 旧台账归档副本（逐字节一致，COPY_HASH_EQUAL=True）：
  `docs\relay\archive\relay-2026-12-01-batch84-92-done.json`
  101,119 B，sha256 `C02045CBF3EB535B1E5EB3345F98AF950786E07D076D33AAF603C870C6B52D6C`
- 旧链 29 件阶段产物归档：`docs\relay\archive\batch84-92\`（逐件 sha256 见该目录 `MANIFEST.txt`，2,820 B；
  拷贝时 HASH_MISMATCH=0）。
- 归档验证后，原件（旧 relay.json + 29 件产物，共 30 件）经一条顶层 `rm --` **可恢复删除**（mavis-trash 全部
  moved to trash，2026-12-01 15:1x 本地）。git 现场因此出现 29 条 D（产物）+ relay.json 的 M（自举重写）。
- 计划 §8.3「先提交脏工作树」前置**不执行**：沿用上一链带脏跑完 9 环的先例，脏改动登记（§6）不提交、不丢弃。
- 第一环有责任经闸门 notes_append 把本归档事实登记进新台账（chain-context.md 已写明）。

## 4. 启动器与闸门裁决（2026-12-01 15:15 本地，全部盘上输出摘录）

- 启动器 `docs\relay\start-relay.ps1` exit 0：
  - `OK workspace=F:/soft/00selfmade/filemanager/sigma-file-manager`
  - `OK head=bbfb53d6 dirty_files=84`（启动时点计数；最终枚举见 §6）
  - `OK runtime=mcode source=descriptor`；`TLAUNCH ttl_s=1800 ttl_source=descriptor`
  - `OK link_mode=session_tool chain_session_id=none`
  - `WARN host_project_mismatch`（repo 根 ≠ 注册项目行）→ `-AllowHostMismatch` 显式 parent hosting →
    `OK host_project_value value=F:\soft\00selfmade\filemanager source=expectation mode=parent`
  - `OK ledger_absent (will bootstrap)` → `OK chain_id=relay-chain-20261201-151519 chain_tag=1201-1515`
  - `OK ledger_bootstrapped bytes=2815`；`OK prompt_written bytes=7746`
- prespawn：`SPAWN_PERMIT ok nonce=0b66cf90dac547f4 owner=start-relay:515752 stage=1 expires_in_s=300`
- CONTEXT 手工追加（启动器不自动嵌入 chain-context.md）：prompt 7,746 B → 12,364 B；随后再注入
  FIRST-ACTION SPAWN PERMIT 段（nonce 与首动作指引）。`docs\relay\chain-context.md` 已重写为本链版本（4,614 B）。
- session_create 后立即交锁：
  `SPAWN_VERIFIED ok nonce=0b66cf90dac547f4 from=start-relay:515752 to=mvs_2c8cf2e8b17d4b46aeda10641edb9d35 driver_adopted=false stage=1`（exit 0）
  `LOCK_STATE state=LIVE holder=mvs_2c8cf2e8b17d4b46aeda10641edb9d35 prev_holder=start-relay:515752 stage=1 ttl_s=1800`

## 5. 第一环事实（两证据齐）

证据一：台账回读（verify 之后当场盘上回读）：
- `docs\relay.json`：status=running，current_stage=1/5，chain_id=relay-chain-20261201-151519，
  sessions=0，notes=0（自举初始态；登记由第一环经闸门追加）
- 2,815 B，sha256 `CA95CE4DC6AA31835AD1FE62AB0AE814F6866E7AFDF56CCD2405F524CF6AEE10`

证据二：session 链（session_list 回读）：
- session_id：`mvs_2c8cf2e8b17d4b46aeda10641edb9d35`
- title：`relay-01of05-batch93 [1201-1515]`
- workspaceDir：`F:\soft\00selfmade\filemanager`（parent，既有项目行，未新建项目行）
- effective_model：`minimax/MiniMax-M3`；status=started；createdBySessionId=发起会话；
  createdAt=1796109385713（约 2026-12-01 15:16:25 本地）
- 首条消息 = next-relay-prompt.txt 全文（含 CONTEXT + nonce 段），turn mode=activated。

## 6. 脏改动最终登记（起链完成后 git status --porcelain -uall 当场枚举）

HEAD=`bbfb53d66a416c2329b60b1ca684c5ccdace4184`。共 **87 条 = 19 M + 29 D + 39 ??**。
全部**不提交、不丢弃**（git 写操作属人工验收点）。chain-context.md 里「22 条（16 M + 6 ??）」是归档前基线快照，
以本节最终枚举为准。

分类：
- **19 M**：
  - 接力 kit 升级/运行痕迹（12）：docs/relay.json（新链自举）、docs/relay/{ACTIVATION-PROMPT.txt,
    adaptation-answers.template.json, adaptation-questions.json, adaptation-questions.md, chain-context.md,
    install-dryrun.txt, install-report.md, next-relay-prompt.txt, relay-ledger.ps1, relay-lock.ps1,
    relay-runtime.json, relay-spawn.ps1, start-relay.ps1} 中除 relay.json 外的 12 件 + relay.json 本身
  - 协议/家规文档（4）：AGENTS.md、docs/AGENT-RELAY.md、docs/RELAY-ADAPTATION.md、docs/RELAY-SOP.md
  - 上一阶段收口文档（1）：docs/handoff-2026-12-03-nohome-default-navigator.md
  （注：以上 12+1+4+1=18，另 docs/relay.json 已计入 kit 类；逐条以盘上 porcelain 为准，共 19。）
- **29 D**：旧链阶段产物原件（b91-resume-note.patch.json、stage-1…stage-9 各 inventory/patch/ledger、
  stage8-close/next-patch），已归档留证后可恢复删除（§3）。
- **39 ??**：
  - 归档留证（31）：docs/relay/archive/relay-2026-12-01-batch84-92-done.json +
    docs/relay/archive/batch84-92/（MANIFEST.txt + 29 件产物）
  - 链运行态（2）：docs/relay/.relay.lock、docs/relay/.spawn-permit.json（已消费）
  - 新链准备/裁决文档（2）：docs/plan-2026-12-03-batch93-upstream-roadmap.md、
    docs/relay/host-project.txt
  - 历史遗留未跟踪（4）：_notes-4.0.1.md、_releases-4.0.1.json、
    docs/handoff-2026-12-01-personal-files-locations-section.md、docs/plan-relay.md

## 7. 诚实边界

- 链**刚点火**：stage 1（batch 93）进行中，尚无任何 batch 93–97 产物或验收结论。
- 本发起轮未改任何产品代码、未做任何 git 写操作；docs 改动按惯例留盘未提交。
- 旧链产物删除是可恢复删除（回收站），且归档副本已验哈希；如需回滚，从 archive 目录 Copy-Item 回原位即可。
- RELAY-ADAPTATION.md §1/§2 存在安装器生成的旧漂移文本（plan-relay.md / 6 阶段等），不改写；
  操作真源 = 启动器实参 + chain-context.md + 本文件。
- 监控纪律：链若已自转，只核对「台账 + session 链」两证据，不代起链、不抢锁；
  判活两证据齐才算活。跨项目交接卡 LATEST.md 属别的项目，禁读。

## 8. 证据与指针（全路径）

- 仓库根：`F:\soft\00selfmade\filemanager\sigma-file-manager`
- 计划真源：`F:\soft\00selfmade\filemanager\sigma-file-manager\docs\plan-2026-12-03-batch93-upstream-roadmap.md`（§5 排期 / §7 复裁 / §9 边界 / §11 目标确认）
- 台账：`F:\soft\00selfmade\filemanager\sigma-file-manager\docs\relay.json`
- 本链 prompt：`F:\soft\00selfmade\filemanager\sigma-file-manager\docs\relay\next-relay-prompt.txt`
- CONTEXT：`F:\soft\00selfmade\filemanager\sigma-file-manager\docs\relay\chain-context.md`
- 重新起链口令：`F:\soft\00selfmade\filemanager\sigma-file-manager\docs\relay\ACTIVATION-PROMPT.txt`（已修为本链参数）
- 归档：`F:\soft\00selfmade\filemanager\sigma-file-manager\docs\relay\archive\`
- 上一链起链记录（先例）：`F:\soft\00selfmade\filemanager\sigma-file-manager\docs\relay\chain-start-2026-11-28-batch84-92.md`
- 协议：`F:\soft\00selfmade\filemanager\sigma-file-manager\docs\AGENT-RELAY.md`、`docs\RELAY-SOP.md`、`docs\RELAY-ADAPTATION.md`
