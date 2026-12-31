# 细颗粒度锁定与解锁

`tavernkit` 在 `.tavernkit/locks.yaml` 保存 SHA-256 锚点，并在 CLI、`LIVE_BOOK` 与 REST 写盘链路执行两步显式解锁门禁。

## 三种锚定粒度

- `yaml_key`：点分 YAML 键路径（免疫无关上下插行偏移）。
- `md_block`：以 `@lock:start(id=...)` 与 `@lock:end` 包裹的 Markdown 或注释区块。
- `line_range`：1-based 闭区间行号（如 `12` 或 `12-18`）。

## 硬拦截边界

- `tavernkit check` 运行 `lock_guard`，任意哈希失配即返回非零退出码。
- `tavernkit live-book apply` 在原子重命名前校验待写回文件。
- `PUT /api/v1/files/content` 拦截涉及活跃锁的改写，并保护 `.tavernkit/locks.yaml` 与 `originals/` 免遭直写或软删。

## 两步解锁流程

```bash
tavernkit unlock <project> --id L-work-001 --reason "核实修正"
```

移动或纯编辑器环境可在 `UNLOCK_REQUESTS.md` 勾选 `- [x] unlock: L-work-001 <原因>`，随后运行 `tavernkit lock-check <project> --consume-requests`。
