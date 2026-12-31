# tavernkit Spec 索引

本仓的耐久契约总入口。开展任何设计、排查或改动前先读本文件，再按需下钻对应短契约与 `docs/architecture/`。

## `.trellis/spec/` 耐久契约

- [核心架构规格](architecture.md) — 4-crate 依赖有向无环图、两类媒介叠层、安全全仓 CRUD、`LIVE_BOOK` / `QUICK_NOTES`、`skills` 管理
- [同构双端与零耦合适配器](isomorphic-adapters.md) — 后端 2 合 1、前端 5 合 1（Phase 2 Grill 前禁手写 `ui/`）
- [CI 门禁与产物矩阵](ci-dist-matrix.md) — `tavernkit check`、`dist/` 矩阵、手动单向云归档
- [产品能力台账与实态矩阵](capabilities.md) — 按永久 ID 记录全部已实现、文档/代码漂移与待规划能力

## `docs/architecture/` 正式架构文档（纯通用抽象）

- [分支与线性时间轴有向无环图](../../docs/architecture/branch-timeline-dag.md) — Git 式分支模型、线性时钟、六类强类型边、`branch.yaml` 目标契约
- [工作区项目定义与四层关系图谱](../../docs/architecture/workspace-project-model.md) — `Workspace / Unit / Facet / Repo` 四概念正交定义与 L1–L4 下钻图谱
- [正交组合引擎（属性卡与常数公理）](../../docs/architecture/orthogonal-composition-engine.md) — O(N) 属性卡 Schema 与 O(1) 通用约束公理求解模型

## `.trellis/research/` 调研与待定草案

- [分支 DAG 与全仓图谱契约草案](../research/branch-dag-and-graph.md)
- [通用属性卡与公理静态检查器草案](../research/orthogonal-axiom-checker.md)

## 使用纪律

1. 新增需求或修复缺陷前，先在 [capabilities.md](capabilities.md) 检索永久 ID，确认属于已有扩展、漂移修复或全新能力。
2. 探索期构想先落 `.trellis/research/`，定案且经代码与测试证实后再升格到 `.trellis/spec/` 与 `docs/`。
3. 本仓严格保持通用工具定位，严禁硬编码具体作品名或特定受限题材词。

- [多端创作、细颗粒度锁定与原著媒介叠层规范](../../docs/architecture/authoring-lock-and-media-layers.md) — 双锚定行/字段锁、两步解锁、`manga -> tv` 笔记分拣与逻辑项目 `.code-workspace`
