# CLI 命令速查

| 命令 | 作用 |
| --- | --- |
| `tavernkit check <project> [--json]` | 执行 YAML、零 `{{user}}`、禁词、锁守卫与隔离检查 |
| `tavernkit build <project> --branch <b> --out <dir>` | 编译 `worldbook`、`LIVE_BOOK`、`compact`、`graph` 与 `manifest` |
| `tavernkit export-prompt <project> --branch <b> --out <dir>` | 按层筛选导出 System Instruction Markdown 与 `manifest.json` |
| `tavernkit live-book export\|apply ...` | 连续可读 Markdown 与原子 YAML 双向往返 |
| `tavernkit quick-notes <project>` | 无损刷新 `QUICK_NOTES.md` 速记骨架 |
| `tavernkit triage <project> [--json]` | 按 `#src:` / `#origin:` 分拣媒介笔记 |
| `tavernkit lock\|unlock\|lock-check ...` | 管理 `.tavernkit/locks.yaml` 与消费 `UNLOCK_REQUESTS.md` |
| `tavernkit graph <project> --branch <b>` | 产出结构化依赖与引用 JSON |
| `tavernkit index rebuild\|search ...` | 重建或安全转义检索 SQLite FTS5 索引 |
| `tavernkit skills status\|sync\|verify\|update` | 跨代理宿主管理声明式 `skills_sources` |
| `tavernkit workspace emit-editor --all` | 生成多根 `.code-workspace` 文件 |
| `tavernkit serve [--bind ADDR] [--token TOK] [--datasets-dir DIR] [--ui-dist DIR] [--read-only]` | 启动 `axum` REST 服务与可选静态 UI |
| `tavernkit archive --src <dir> --remote <key>` | 手动执行单向 `rclone copy --backup-dir` 镜像 |
| `tavernkit toolchain status\|update <name>` | 按需管理用户缓存目录下的可选外部工具链 |
