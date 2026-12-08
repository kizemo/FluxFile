# Rebrand baseline (pre-FluxFile)

- captured: 2026-12-08
- HEAD: bd9d7de102aadb0e1fc61afa140e32e8686c8c8f

## remotes
```
origin	https://github.com/kizemo/alpha-file-manager.git (fetch)
origin	https://github.com/kizemo/alpha-file-manager.git (push)
upstream	https://github.com/aleksey-hoffman/sigma-file-manager.git (fetch)
upstream	https://github.com/aleksey-hoffman/sigma-file-manager.git (push)
```

## branches
```
  archive/pre-rewrite-history-2026-11-26    c2bd66fd Archive snapshot of the pre-rewrite history (2026-11-26): parents are the pre-rewrite branch tips, tag targets, remote-tracking tips and worktree tips, so every pre-rewrite commit stays reachable after the commit-message rewrite.
  chore/packaging-config                    56d869ea chore(packaging): check the fork packaging config into the repo to close the "hook present but not wired" gap
  docs/kizemo-fork-readme                   ddface5e docs(readme): document kizemo fork additions (tree sidebar)
  docs/navigator-behavior-parity-spec       61374055 docs: 3.1.0 release handoff + hard evidence of the reader.rs read-back defect
  feat/baidu-embedded-login                 195d3628 feat(remote): add the Baidu drive embedded login window
  feat/baidu-remote-provider                39805df7 chore(release): 3.13.0 - version number, changelog and README
  feat/batch2-thumbnail-sizes               542e88ae docs: fix a typo in the grid column count formula comment
  feat/batch3-tree-scroll-and-nav           21f0e68f chore(release): 3.1.2
  feat/dialog-focus-sync                    5b676dcc [upstream/main: ahead 1393, behind 1456] fix(tauri): remove app-level ACL TOML that broke all non-picker commands
  feat/plugin-source-in                     b0377e47 feat(plugin): merge the plugin source into this repo to remove cross-repo build dependencies
  feat/remote-phase-0-vfs-skeleton          0b9e4ddd docs(plan): stage 0 gate measurement results
  feat/remote-phase-1-connections-transport 87e3f53a chore(release): 3.2.11 official release - merge seven rounds of beta changelogs, add the README comparison table
  feat/tree-sidebar-v6-1                    87b7d7fe fix(navigator): tree v6.4.1 — drop duplicate "(C:)" suffix on drive labels
  feat/tree-view                            342ed7f9 fix(navigator): tree sync v6 — Pinia folder-tree store (issue #499)
  fix/grid-small-size-truncation            9bd3566b fix: move all four grid sizes up one step so the smallest size no longer truncates card content
  fix/v3.1.1-hardening-and-reader-path      841bd0c0 docs(changelog): add the 3.1.1 entry to clear the verify-changelog gate
* main                                      bd9d7de1 [origin/main: ahead 52] docs: record W-24 slider aria-label fix and UIA verification
  rollback/3.1.1-baseline                   394313ac docs(handoff): 3.1.1 is released and the Focus Sync path-following root cause (two gate families) is fixed
  rollback/batch1-merged                    962f5f3f chore(lint): restore the trailing newline in the toolbar test file
  rollback/batch3-baseline                  9bd3566b fix: move all four grid sizes up one step so the smallest size no longer truncates card content
```

## status (porcelain -uall)
```
 M docs/AGENT-RELAY.md
 M docs/RELAY-ADAPTATION.md
 M docs/RELAY-SOP.md
 M docs/relay.json
 M docs/relay/ACTIVATION-PROMPT.txt
 M docs/relay/adaptation-answers.template.json
 M docs/relay/adaptation-questions.json
 M docs/relay/adaptation-questions.md
 D docs/relay/b91-resume-note.patch.json
 M docs/relay/chain-context.md
 M docs/relay/install-dryrun.txt
 M docs/relay/install-report.md
 M docs/relay/next-relay-prompt.txt
 M docs/relay/relay-ledger.ps1
 M docs/relay/relay-lock.ps1
 M docs/relay/relay-runtime.json
 M docs/relay/relay-spawn.ps1
 M docs/relay/stage-1-inventory.md
 D docs/relay/stage-1-ledger-a.json
 D docs/relay/stage-1-ledger-b.json
 D docs/relay/stage-1-ledger-c.json
 D docs/relay/stage-2-implementation.md
 M docs/relay/stage-2-inventory.md
 D docs/relay/stage-2-ledger-a.json
 D docs/relay/stage-2-ledger-b.json
 M docs/relay/stage-3-inventory.md
 D docs/relay/stage-3-patch-b.json
 D docs/relay/stage-3-patch.json
 D docs/relay/stage-3-verification.md
 M docs/relay/stage-4-inventory.md
 D docs/relay/stage-4-patch-b.json
 D docs/relay/stage-4-patch-c.json
 D docs/relay/stage-4-patch-d.json
 D docs/relay/stage-4-patch.json
 M docs/relay/stage-5-inventory.md
 D docs/relay/stage-6-inventory.md
 D docs/relay/stage-7-inventory.md
 D docs/relay/stage-7-nextsession-patch.json
 D docs/relay/stage-7-patch.json
 D docs/relay/stage-8-blocked-patch.json
 D docs/relay/stage-8-inventory.md
 D docs/relay/stage-9-inventory.md
 D docs/relay/stage-9-patch.json
 D docs/relay/stage8-close-patch.json
 D docs/relay/stage8-next-patch.json
 M docs/relay/start-relay.ps1
?? docs/plan-relay.md
?? docs/relay/.jobs.json
?? docs/relay/.spawn-permit.json
?? docs/relay/archive/batch84-92/MANIFEST.txt
?? docs/relay/archive/batch84-92/b91-resume-note.patch.json
?? docs/relay/archive/batch84-92/stage-1-inventory.md
?? docs/relay/archive/batch84-92/stage-1-ledger-a.json
?? docs/relay/archive/batch84-92/stage-1-ledger-b.json
?? docs/relay/archive/batch84-92/stage-1-ledger-c.json
?? docs/relay/archive/batch84-92/stage-2-implementation.md
?? docs/relay/archive/batch84-92/stage-2-inventory.md
?? docs/relay/archive/batch84-92/stage-2-ledger-a.json
?? docs/relay/archive/batch84-92/stage-2-ledger-b.json
?? docs/relay/archive/batch84-92/stage-3-inventory.md
?? docs/relay/archive/batch84-92/stage-3-patch-b.json
?? docs/relay/archive/batch84-92/stage-3-patch.json
?? docs/relay/archive/batch84-92/stage-3-verification.md
?? docs/relay/archive/batch84-92/stage-4-inventory.md
?? docs/relay/archive/batch84-92/stage-4-patch-b.json
?? docs/relay/archive/batch84-92/stage-4-patch-c.json
?? docs/relay/archive/batch84-92/stage-4-patch-d.json
?? docs/relay/archive/batch84-92/stage-4-patch.json
?? docs/relay/archive/batch84-92/stage-5-inventory.md
?? docs/relay/archive/batch84-92/stage-6-inventory.md
?? docs/relay/archive/batch84-92/stage-7-inventory.md
?? docs/relay/archive/batch84-92/stage-7-nextsession-patch.json
?? docs/relay/archive/batch84-92/stage-7-patch.json
?? docs/relay/archive/batch84-92/stage-8-blocked-patch.json
?? docs/relay/archive/batch84-92/stage-8-inventory.md
?? docs/relay/archive/batch84-92/stage-9-inventory.md
?? docs/relay/archive/batch84-92/stage-9-patch.json
?? docs/relay/archive/batch84-92/stage8-close-patch.json
?? docs/relay/archive/batch84-92/stage8-next-patch.json
?? docs/relay/archive/relay-2026-12-01-batch84-92-done.json
?? docs/relay/b95-adjudication.md
?? docs/relay/chain-start-2026-12-01-batch93-97.md
?? docs/relay/host-project.txt
?? docs/relay/patch-stage1-append.json
?? docs/relay/patch-stage1-close.json
?? docs/relay/patch-stage1-next-session.json
?? docs/relay/patch-stage2-append.json
?? docs/relay/patch-stage2-close.json
?? docs/relay/patch-stage2-handover-note.json
?? docs/relay/patch-stage2-next-session.json
?? docs/relay/patch-stage3-append.json
?? docs/relay/patch-stage3-close.json
?? docs/relay/patch-stage4-append.json
?? docs/relay/patch-stage4-close.json
?? docs/relay/patch-stage5-append.json
?? docs/relay/patch-stage5-close.json
?? docs/relay/patch-stage5-status.json
?? reports/_bundle-snippet.txt
?? reports/_dev-dom.html
?? reports/_dev-shot.png
?? reports/_extensions-merged-page.png
?? reports/_final-extensions-page.png
?? reports/_final-extensions-top.png
?? reports/_final-rail-bottom.png
?? reports/_final-rail-column.png
?? reports/_final-rail-top.png
?? reports/_final-settings-page.png
?? reports/_final-window-physical.png
?? reports/_footer-dom.txt
?? reports/_probe-uia.ps1
?? reports/_rail-bottom-physical.png
?? reports/_rail-lower-zoom.png
?? reports/_serve.err
?? reports/_serve.out
?? reports/_v2-extensions-merged-crop.png
?? reports/_v2-extensions-merged-pw.png
?? reports/_v2-max.png
?? reports/_v2-max2.png
?? reports/_v2-printwindow.png
?? reports/_v2-rail-bottom-screen.png
?? reports/_v2-rail-column.png
?? reports/_v2-rail-gear-zoom.png
?? reports/_v2-rail-gear-zoom2.png
?? reports/_v2-rail-gear-zoom3.png
?? reports/_v2-rail-top-pw.png
?? reports/_v2-rail-top-screen.png
?? reports/_v2-screen.png
?? reports/_v2-settings-extensions-pw.png
?? reports/_v2-settings-page-pw.png
?? reports/_window-after-alt5.png
?? reports/_window-full-physical.png
?? reports/acc-1203/01-main.png
?? reports/acc-1203/02-hover-personal.png
?? reports/acc-1203/03-hover-drives.png
?? reports/acc-1203/04-hover-personal-A.png
?? reports/acc-1203/05-hover-personal-B.png
?? reports/acc-1203/06-hover-personal.png
?? reports/acc-1203/07-hover-drives.png
?? reports/acc-1203/08-click-personal.png
?? reports/acc-1203/09-click-drives.png
?? reports/acc-1203/10-full.png
?? reports/acc-1203/11-hover-personal.png
?? reports/acc-1203/12-hover-drives.png
?? reports/acc-1203/13-click-size.png
?? reports/acc-1203/14-drives-click.png
?? reports/acc-1203/15-personal-click.png
?? reports/acc-1203/16-hover-personal.png
?? reports/acc-1203/17-hover-drives.png
?? reports/acc-1203/18-personal-click.png
?? reports/acc-1203/19-invoke-personal.png
?? reports/acc-1203/20-invoke-personal.png
?? reports/acc-1203/24-fresh-launch.png
?? reports/acc-1203/25-focus.png
?? reports/acc-1203/25b-focus.png
?? reports/acc-1203/26-personal-hover.png
?? reports/acc-1203/27-dashboard.png
?? reports/acc-1203/28-hover-nav1.png
?? reports/acc-1203/29-hover-nav2.png
?? reports/acc-1203/30-dashboard-page.png
?? reports/acc-1203/31-after-drag.png
?? reports/acc-1203/32-after-restart.png
?? reports/acc-1203/33-restored.png
?? reports/acc-1203/34-restored2.png
?? reports/acc-1203/ui-d3.json
?? reports/acc-1203/ui-dash1.json
?? reports/acc-1203/ui-dash2.json
?? reports/acc-1203/ui-dash3.json
?? reports/acc-1203/ui-dash4.json
?? reports/acc-1203/ui-dash5.json
?? reports/acc-1203/ui-dash6.json
?? reports/acc-1203/ui-drives.json
?? reports/acc-1203/ui-drives2.json
?? reports/acc-1203/ui-focus.json
?? reports/acc-1203/ui-focus2.json
?? reports/acc-1203/ui-fresh.json
?? reports/acc-1203/ui-main.json
?? reports/acc-1203/ui-p3.json
?? reports/acc-1203/ui-p4.json
?? reports/acc-1203/ui-p5.json
?? reports/acc-1203/ui-p6.json
?? reports/acc-1203/ui-personal-hover.json
?? reports/acc-1203/ui-personal.json
?? reports/acc-1203/ui-personal2.json
?? reports/acc-1203/ui2.json
?? reports/acc-1203/ui3.json
?? reports/acc-1203/uia-dash1-summary.json
?? reports/acc-1203/uia-dash2-summary.json
?? reports/acc-1203/uia-dash3-summary.json
?? reports/acc-1203/uia-dash4-summary.json
?? reports/acc-1203/uia-dash5-summary.json
?? reports/acc-1203/uia-dash6-summary.json
?? reports/acc-1203/uia-focus2-summary.json
?? reports/acc-1204-location/bad-after-nav.png
?? reports/acc-1204-location/bad-all-nodes.json
?? reports/acc-1204-location/bad-context-menu.png
?? reports/acc-1204-location/bad-editor-dialog.png
?? reports/acc-1204-location/bad-icon-pictures.png
?? reports/acc-1204-location/bad-icon-videos.png
?? reports/acc-1204-location/bad-personal-section.png
?? reports/acc-1204-location/bad-report.json
?? reports/acc-1204-location/bad-visible-nodes.json
?? reports/acc-1204-location/good-after-nav.png
?? reports/acc-1204-location/good-all-nodes.json
?? reports/acc-1204-location/good-context-menu.png
?? reports/acc-1204-location/good-editor-dialog.png
?? reports/acc-1204-location/good-icon-pictures.png
?? reports/acc-1204-location/good-icon-videos.png
?? reports/acc-1204-location/good-personal-section.png
?? reports/acc-1204-location/good-report.json
?? reports/acc-1204/bad-after-click.png
?? reports/acc-1204/bad-after-move-full.png
?? reports/acc-1204/bad-after-move.png
?? reports/acc-1204/bad-menu-open.png
?? reports/acc-1204/bad-report.json
?? reports/acc-1204/dump-bad.json
?? reports/acc-1204/good-after-click.png
?? reports/acc-1204/good-after-move-full.png
?? reports/acc-1204/good-after-move.png
?? reports/acc-1204/good-menu-open.png
?? reports/acc-1204/good-report.json
?? reports/acc-1204/good-visible-nodes.json
?? reports/acc-405/cjk-probe.json
?? reports/acc-405/report.json
?? reports/acc-406/cjk-probe.json
?? reports/acc-406/report.json
?? reports/commit-404.txt
?? reports/commit-405.txt
?? reports/crop-now-rail-bottom.png
?? reports/crop-now-rail-full.png
?? reports/crop-rail-bottom.png
?? reports/crop-rail-full.png
?? reports/crop-rail-top.png
?? reports/crop-rail-verybottom.png
?? reports/git-status-404.txt
?? reports/invalid-blank-rail-bottom-pw.png
?? reports/probe-dnd/inspect-wry-dnd.cjs
?? reports/probe-dnd/patch-dashboard-pointer-drag.cjs
?? reports/sidebar-accept-2026-12-02.png
?? reports/sidebar-now-2026-12-02.png
?? reports/sidebar3-2026-12-02-screen.png
?? reports/sidebar3-2026-12-02.png
?? reports/tauri-driver-fetchprobe.log.err
?? reports/tauri-driver-manual.log.err
?? reports/updater-diff-3.23.0-to-HEAD.txt
?? reports/wd-session-body.json
?? "src/assets/icons/FluxFile\345\233\276\346\240\207.png"
?? "src/assets/icons/FluxFile\345\233\276\346\240\207.psd"
?? test-results/.last-run.json
```

## last 5 commits
```
bd9d7de1 docs: record W-24 slider aria-label fix and UIA verification
ce920300 fix(a11y): label settings sliders for assistive technology
9bf1217f docs(brand): align commit counts with manifest and correct W-25 R2 scope
2a83684d docs(brand): register axe slider naming violation and correct doc facts
9ed23d0f docs(brand): close out UI token unification with handoff
```

## baseline npm run check exit code: 0
