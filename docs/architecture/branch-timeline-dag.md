# 分支与线性时间轴有向无环图（Branch & Timeline DAG）

> 适用范围：`tavernkit` 通用世界书编译架构规范（领域无关，零作品硬编码）。
> 关联能力：`TK-CORE-004`、`TK-CORE-005`、`TK-CORE-006`、`TK-GRAPH-002`。

## 一、核心心智模型：把设定库当成代码仓库

| 代码仓库概念 | 世界书等价物 | 职责 |
|---|---|---|
| `main` 分支 | 正史主线 `main` | 共享底盘 + 最高原著叠层 + 主线原创层 |
| `feature/*` 短期分支 | 回流支线（如 `fork_e01_merge_e09`） | 自某时间点分叉，补跑/改写局部剧情后永久合入主线 |
| `release/*` 长期平行线 | 平行分支（如 `alt_route`） | 自某时间点分叉，仅存稀疏差分，长期独立推进 |
| Git Tag / Milestone | 跨轨交汇锚点 `sync-*` | 锁死两条并行叙事轨的时间先后与前置状态 |
| Submodule / Mixin | 正交功能挂载层（`overlay`） | 与剧情时间轴解耦，按需独立挂载并受分级防火墙隔离 |

## 二、坐标系与可视化规范

- **横轴（线性时钟）**：按有序阶段与事件序号单向递增（如 `t0 -> t1 -> t2 -> ... -> tn`），拖动时间滑块即可计算任意时刻各实体的生效叠层快照。
- **纵轴（轨道与分支）**：自上而下分层排列：
  1. 原著基座与同源改编层（零 `{{user}}`）；
  2. 主线 A 轨；
  3. 并行外传 B 轨；
  4. 短期回流支线（同时标注分叉点与合流点）；
  5. 长期平行支线（标注分叉点，合流点留空）；
  6. 正交隔离挂载面（虚线轨，受分级隔离开关控制，默认关闭）。
- **竖向虚线**：跨轨同步锚点 `sync-*`，直观标识并发约束。

## 三、六类强类型关系边

| 边类型 | 连接两端 | 语义 |
|---|---|---|
| `extends` | `branch -> branch` | 分支继承父分支未覆写的全部字段 |
| `overrides` | `layer -> entity` | 同源改编层或叠层按字段覆盖下层内容 |
| `fork_at` | `event/stage -> branch` | 明确分支从线性时钟的哪个节点分叉 |
| `merge_at` | `branch -> event/stage` | 明确回流分支永久合入主线的目标节点 |
| `syncs_with` | `track_A node <-> track_B node` | 并行轨因果门闩，阻断时间倒流 |
| `mounts_orthogonal` | `overlay -> branch` | 正交功能模块按需挂载，独立于时间推进 |

## 四、目标 `branch.yaml` 最小契约

```yaml
description: 自 t0 分叉 -> 补跑阶段 -> t3 前永久合流 main
extends: main
fork_at: t0
merge_at: t3            # 省略或 null 表示长期平行分支
timeline_stage: stage_1 # 决定当前叠加的阶段稀疏层
sync_anchors:
  - sync-stage1-gate
stack:
  - shared:base
  - base
  - layers/adaptation_a
  - layers/main_au
  - branches/sample_rejoin
```

## 五、稀疏叠加与合并语义目标

1. **字典**：递归深合并。
2. **列表**：支持显式算子 `$replace`、`$remove`、`$append`（待 `TK-CORE-004` 在 `merge.rs` 落地，消除当前整值覆盖落差）。
3. **删除 / 禁用**：`null` 或 `$disable: true` 表示显式剔除下层键或条目。
4. **字段来源追踪**：编译输出必须保留每个生效字段的最终来源文件路径，支撑检查器「差分（Delta）预览」。
