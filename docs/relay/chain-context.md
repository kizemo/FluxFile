NOTE (2026-12-11, FluxFile rename): the repository root is now F:\soft\00selfmade\FluxFile.
Every absolute path below has been repointed to that root (the previous repository
location no longer exists). Start a new chain with docs\relay\start-relay.ps1, which
regenerates docs\relay\next-relay-prompt.txt; this file belongs to the chain that
closed on 2026-12-01 and is kept as its record.
CONTEXT (added by the chain initiator on 2026-12-01; keep it when you regenerate next-relay-prompt.txt):

- YOUR STAGE NUMBER: read docs\relay.json FIRST. Your stage number = current_stage. The sentence
  "You are relay stage 1" in the prompt is a template default; ignore it. Take your stage title from
  the STAGE PLAN list by your stage number. The ledger, not the prompt text, is the state machine truth.
- LEDGER HISTORY: the previous chain (batch 84-92) ended done (9/9 stages) and was archived
  byte-identically at docs\relay\archive\relay-2026-12-01-batch84-92-done.json
  (sha256 C02045CBF3EB535B1E5EB3345F98AF950786E07D076D33AAF603C870C6B52D6C, 101119 bytes).
  Its 29 stage artifacts are archived under docs\relay\archive\batch84-92\ (per-file sha256 in
  MANIFEST.txt there). The live docs\relay.json is a NEW chain bootstrapped for batches 93-97
  (max_stages=5). Record this archive fact in the ledger notes through the gate (notes_append)
  so later links see it.
- THE WORK: batches 93-97 are the upstream roadmap in
  docs\plan-2026-12-03-batch93-upstream-roadmap.md (section 5 = batch table and acceptance;
  section 7 = the four sub-threshold re-review items; section 9 = honest boundaries; read the
  whole plan, plus AGENTS.md house rules, before touching code). User ruling 2026-12-01
  (plan doc section 11): absorb ONLY two navigation-panel capabilities - in-panel keyboard
  navigation and keeping the selected row / scroll position when switching panels - into AFM's
  own nav-sidebar in batch 97; never import the upstream panel component tree; #661 stays a
  conditional observation slot. Judge ported work ONLY with node scripts\audit-upstream-port.mjs
  (>=90% landed / 60-90% manual review / <60% behind, code-only as the second metric).
  Do not use git cherry and do not use GitHub compare file counts.
- BUILD AND ACCEPTANCE: real-machine acceptance must use a packaged exe (npm run tauri:build);
  tauri dev UI conclusions are void. Pin the Rust toolchain to 1.90.0-x86_64-pc-windows-msvc (cargo
  is not on PATH; .superpowers\sdd\b63-build.cmd has the vcvars64 + rustup injection recipe). Put
  build logs and evidence under .superpowers\sdd\<batchN>\; keep chat to pointers and conclusions.
  Destructive acceptance targets must be self-made fixtures (never %TEMP%, which the ignore rules
  prune); a judgment criterion needs discriminating power: run it once on a good sample and once on
  a bad sample, and 0 hits is never proof that it works. Any acceptance touching the real
  user-settings.json must back it up first, kill every alpha-file-manager process before restore,
  and prove the restore by hash equality. Screenshots: PS 5.1 + PrintWindow flag 2 on the Default
  desktop, never the Yingdao virtual desktop. Batch 96 release/publishing actions require explicit
  user approval: hit that checkpoint and write blocked by design, do not publish.
- SPAWN RECIPE FOR THE NEXT LINK (MCode runtime): use the built-in session_create tool, NOT
  sessions_spawn. Pass only agent_name ("me"), title ("relay-<NN>of05-<short stage title> [<chain_tag>]"),
  workspace_dir ("F:\soft\00selfmade" - PARENT hosting: the launcher reports mode=parent;
  copy its OK host_project_value byte for byte), model (RELAY-ADAPTATION.md section 5 preferred
  model), content (the full text of docs\relay\next-relay-prompt.txt). Never pass project / effort /
  defer_first_turn / parent_session_id. This session runs in the parent project directory, so every
  path must be absolute and every git call must use git -C F:\soft\00selfmade\FluxFile.
  Before session_create run docs\relay\relay-lock.ps1 -Action prespawn -Stage <n>; only a SPAWN_PERMIT
  line authorises a spawn. Then hand the lock over with relay-lock.ps1 -Action verify -SessionId
  <new session id> -Nonce <the nonce from SPAWN_PERMIT>. Never adopt the lock without a permit.
- HUMAN CHECKPOINTS (stop the chain with status=blocked through the gate and do not continue):
  git commit / push / tag / stash / checkout, releasing or distributing artifacts, deleting or
  overwriting user data, changing user-level hooks or provider config, paid / quota / account
  decisions, ambiguous or contradictory acceptance criteria, write-set conflicts.
  The working tree carries 22 uncommitted entries (16 M + 6 ??, HEAD bbfb53d6), enumerated and
  classified in docs\relay\chain-start-2026-12-01-batch93-97.md: do not commit or discard them.
- CHAIN START RECORD: docs\relay\chain-start-2026-12-01-batch93-97.md (dirty-change registry,
  archive manifest pointer, launcher verdicts, first-link facts).