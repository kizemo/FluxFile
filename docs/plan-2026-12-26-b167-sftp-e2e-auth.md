# 批次 167 计划：端到端 SFTP 凭据验证（原生表单存密码 → 真实密码认证 → 列目录）

- 日期：2026-12-26
- 版本：5.1.3（未提交 / 未升版 / 未发版 / 未推送）
- 前置：批次 166（凭据目录修复 ＋「清空已保存的密码」）已收口；其 handoff §4.4 记有「真实服务器端到端鉴权未验」。

## 1. 目标

把批次 166 修复的凭据链路做一次真机端到端闭环：在原生壳连接表单里填密码保存 → 打开连接 →
由 `registry::resolve_connection` 从应用数据目录 DPAPI vault 解出密码 → 送进 SFTP 服务器密码认证 →
列目录成功；再用错误密码做对照（服务器拒绝认证、界面如实报错）。

## 2. 方案（本批产品代码零改动）

- 复用批次 166 的 release 打包产物（已装 exe SHA256 `FAC477C0…`、105,372,160 B，与 `built_sha` 一致），不重新打包。
- 夹具：`.superpowers/sdd/b159-sftp-server.py`（密码认证 `demo` / `b159pass`，主机密钥复用
  `_acceptance\b159-remote-protocols\certs\ssh_host_ed25519_key`），服务根放 `hello-sftp.txt` 与 `docs/readme.txt`。
- 验收装置：
  - 探针复用 `.superpowers/sdd/b166-probe.ps1`（表单新点位、主机密钥信任按钮点位、远端页连接行点位）。
  - 驱动 `.superpowers/sdd/b167-accept.ps1`（t1 正确密码 / t2 错误密码；每轮先 restore → 灌空连接表 → 重置服务根 → 起 SFTP 服务器 → 跑探针 → 停服务器 → 读服务端日志与连接表 / vault 判据）。
  - runner `.superpowers/sdd/b167-run-accept.ps1`（杀进程 → 核对已装 exe → 备份 manifest 已存在则跳过 → 跑驱动 → finally 停夹具服务器 + 杀进程 + restore）。
- 判据：
  - t1：服务端日志含 `CMD AUTH user=demo ok=True` 与 `CMD LIST / (2 entries)`；连接表 `credentialKey == id`；
    vault 相对基线新增该 key；截图可见远端两个条目。
  - t2：服务端日志含 `CMD AUTH user=demo ok=False`、无 `CMD LIST`；截图可见认证失败提示。

## 3. 不做

- 不改任何产品代码；若验收暴露缺陷再按推荐方案修复并重跑门禁 / 打包 / 验收（本轮未暴露缺陷）。
- 不验 FTPS / FTP 的同类端到端（此前批次 159 / 161 已用种子密文验过传输与目录操作；本批只补 DPAPI 表单保存路径的密码认证闭环）。
