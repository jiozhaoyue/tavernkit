# 分支契约与合并算子

每个分支的声明文件位于 `branches/<name>.yaml`。

```yaml
description: 自 t0 分叉、补跑局部阶段、于 t3 前永久合流 main
extends: main
fork_at: t0
merge_at: t3
timeline_stage: stage_1
sync_anchors:
  - sync-stage1-gate
stack:
  - shared:base
  - base
  - layers/adaptation_a
  - layers/main_au
  - branches/sample_rejoin
```

## 合并语义

- **字典**：自底层向顶层递归深合并。
- **列表**：默认追加，支持显式算子：
  - `$replace`：整表替换底层列表。
  - `$remove`：精确剔除匹配项。
  - `$append`：显式尾部追加。
- **删除 / 禁用**：`null`、`"$disable"` 或 `{ "$disable": true }` 移除继承键或条目。
- **来源追踪**：编译输出保留各字段来源路径，支撑检查器差分（Delta）预览。
