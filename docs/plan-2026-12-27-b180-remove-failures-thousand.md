# 批次 180 计划：部分删除失败清单千级压力轮（1000 条）

> 批次编号 180 ｜ 日期 2026-12-27 ｜ 版本 5.1.3（**未升版、未提交、未推送、未发布**）
> 上一棒：批次 179（`docs/handoff-2026-12-27-fluxfile-b179-commit-tag-b162-b178.md` §8 第 3 项）

## 1. 背景

- 批次 177 做了上百条失败清单的规模压力轮（120 / 140 条），在规格 §6.12.6 写下重评触发条件：**失败清单进入千级，或大清单滚动出现卡顿 / 内存异常时，再评估虚拟列表**。
- 批次 179 把 b162–b178 提交入库并打快照 tag `b178-snapshot`（commit `505d6d4d`），未推送、未升版。其 §8 第 1 / 第 2 项（推送、升版发布）需要用户授权，跳过；第 3 项即本批千级压力轮。

## 2. 目标

在隔离桌面沙箱里把部分删除失败清单推到**千级**（单次递归删除 1000 个被占文件），验证：
1. 失败对话框摘要显示「已删除 2 项，1000 项没删掉。」且清单不截断；
2. 滚轮能从顶部多段滚动（含到底）并回到顶部；
3. 应用进程内存（工作集 / 私有字节 / 句柄数）在打开、滚动、关闭各阶段没有异常膨胀；
4. 点「知道了」仍能关闭面板；`panics=0`。

产品代码零改动（除非实测暴露缺陷 ⇒ 再评估虚拟列表并重新打包）。

## 3. 装置设计

- `.superpowers/sdd/b180-probe.ps1`：由 `b180-make-probe.mjs` 从 `b176-probe.ps1` 派生，新增 `appmem:<label>` 动作打印应用进程 `ws_mb` / `private_mb` / `handles`。
- `.superpowers/sdd/b180-hold-many.py`：占位夹具改为从**清单文件**逐行读路径（1000 条路径作命令行参数会超 Windows 32K 上限）。
- `.superpowers/sdd/b180-accept.ps1`：单轮 k1；夹具 `many/` 下 1000 个 `held-0001..1000.txt` 被占 + `free-1.txt` / `free-2.txt` + 根 `keep.txt`；服务端 `--remove-retry 1 --remove-retry-ms 0`（单个被占文件一次失败即返回，不 sleep）；点确认删除后等待 30 s。
- `.superpowers/sdd/b180-run-accept.ps1`：安装检查（sha 相同则 `INSTALL_SKIP`）→ 数据备份检查 → 驱动 → 杀进程 → 恢复真实数据。

## 4. 通过判据

`VERDICT k1 ok=True`：`auth_ok=True`、`remove_fail=1000`、`leftovers=1000`、`panics=0`、对话框与裁图齐全、`rows_ok=True`、`many_there=True`、`held_there=1000`、`free_gone=True`、`keep_there=True`、`scroll1/2/3_diff > 0`、`closed_diff > 0`、`mem_samples >= 4`。

## 5. 收尾

落盘本计划、`docs/handoff-2026-12-27-fluxfile-b180-remove-failures-thousand.md`，更新规格 §6.12.5 / §6.12.6、台账末尾三行（node 脚本追加，数字盘上回读）。
