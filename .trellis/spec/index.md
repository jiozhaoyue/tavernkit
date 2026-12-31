# tavernkit Spec 索引

本仓的耐久契约总入口。开展任何设计、排查或改动前先读本文件，再按需下钻对应短契约与 `docs/zh/` 原子化文档。

## `.trellis/spec/` 耐久契约

- [核心架构规格](architecture.md) — 4-crate 依赖有向无环图、两类媒介叠层、安全全仓 CRUD、`LIVE_BOOK` / `QUICK_NOTES`、`skills` 管理
- [同构双端与零耦合适配器](isomorphic-adapters.md) — 后端 2 合 1、前端 5 合 1
- [CI 门禁与产物矩阵](ci-dist-matrix.md) — `tavernkit check`、`dist/` 矩阵、手动单向云归档
- [产品能力台账与实态矩阵](capabilities.md) — 按永久 ID 记录全部已实现、文档/代码漂移与待规划能力

## `docs/{zh,en}/` 原子化公开文档（纯通用抽象，1:1 双语镜像）

- [总览](../../docs/zh/index.md) / [Overview](../../docs/en/index.md)
- [Crate 依赖与纯净边界](../../docs/zh/architecture/overview.md)
- [分支与线性时间轴 DAG](../../docs/zh/architecture/branch-dag.md)
- [分支契约与合并算子](../../docs/zh/architecture/branch-contract.md)
- [工作区逻辑项目模型](../../docs/zh/architecture/workspace-model.md)
- [四层下钻关系图谱](../../docs/zh/architecture/relation-graph.md)
- [两类媒介与正史叠层](../../docs/zh/architecture/media-layers.md)
- [原子属性卡](../../docs/zh/architecture/property-cards.md)
- [常数级通用公理](../../docs/zh/architecture/composition-axioms.md)
- [细颗粒度锁定与解锁](../../docs/zh/guides/locking.md)
- [媒介笔记分拣](../../docs/zh/guides/media-triage.md)
- [多根编辑器工作区](../../docs/zh/guides/multi-root-editor.md)
- [REST API 安全边界](../../docs/zh/guides/rest-api-security.md)
- [CLI 命令速查](../../docs/zh/guides/cli-reference.md)
- [公开仓脱敏规范](../../docs/zh/guides/public-sanitization.md)

## `.trellis/research/` 调研与待定草案

- [分支 DAG 与全仓图谱契约草案](../research/branch-dag-and-graph.md)
- [通用属性卡与公理静态检查器草案](../research/orthogonal-axiom-checker.md)
- [反例记录：`3dd19bb` 废止 `ui/` 实现](../research/frontend-anti-pattern-3dd19bb.md)

## 使用纪律

1. 新增需求或修复缺陷前，先在 [capabilities.md](capabilities.md) 检索永久 ID，确认属于已有扩展、漂移修复或全新能力。
2. 探索期构想先落 `.trellis/research/`，定案且经代码与测试证实后再升格到 `.trellis/spec/` 与 `docs/{zh,en}/`。
3. 本仓为公开通用工具仓，严禁硬编码具体作品名、个人绝对路径、私有仓名、凭据或受限题材词。
