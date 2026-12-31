# 调研草案：分支时间轴 DAG 与工作区全仓图谱

- 状态：Draft（待立项转正）
- 关联能力：`TK-CORE-004`、`TK-CORE-005`、`TK-CORE-006`、`TK-GRAPH-002`、`TK-GRAPH-003`、`TK-GRAPH-004`

## 要解决的问题

1. `model.rs` 当前缺失 `fork_at / merge_at / timeline_stage / sync_anchors`，无法表达分叉起点、永久回流点与双轨同步门闩。
2. `merge.rs` 当前缺失 `$replace / $remove / $append / $disable` 列表/删除算子及 `stages/` 自动发现。
3. `graph.rs` 当前仅覆盖单项目基础边，无法支撑 L1 生态 / L2 单体仓模块 / L3 分支时间轴 / L4 实体公理四层可视化。

## 最小实施切口

1. **Slice 1**：在 `model.rs` 扩展 `BranchConfig`（全部字段 `#[serde(default)]` 保证零破坏）；在 `merge.rs` 补全 `$replace / $remove / $append / $disable` 与单元测试。
2. **Slice 2**：新增 `workspace_graph.rs`，消费 `workspace.yaml`、`project.yaml`、`link.yaml` 与 `.gitmodules`，输出 L1/L2 图节点与隔离红线校验结果。
3. **Slice 3**：升级 `graph.rs` 支持 `--scope workspace|project`，输出六类强类型边与字段级来源追踪。

## 待确认问题

- `link.yaml` 是否瘦身为仅保留 `project_id + asset_type`（路径统一以 `workspace.yaml` 为单真源），还是保留镜像字段并由 `check` 阻断漂移。
- `Presets/` 与全局文档目录在 `workspace.yaml` 中使用何种 `kind`（拟 `preset_pack` / `docs_hub`）。
