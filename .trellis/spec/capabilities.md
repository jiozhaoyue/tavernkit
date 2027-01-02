# tavernkit 产品能力台账与实态矩阵

> 唯一能力状态真源（优先用足 `mini-trellis`，待真实使用暴露漂移后再评估增加自动脚本）。
> 状态枚举：`verified`（代码与实测均过）｜`implemented`（代码存在，待补端到端验收）｜`drift`（文档已声明、源码尚未兑现）｜`planned`（待排期）｜`deprecated`（退役，ID 禁复用）。

最后核验：2026-12-31（依据 `crates/tavernkit-core/src/{model,merge,graph}.rs`、`crates/tavernkit-api/src/lib.rs`、`HANDOFF.md`、`implementation-plan.md`）。

## 一、核心编译与叠层（`TK-CORE-*`）

| 永久 ID | 能力 | 状态 | 源码 / 入口锚点 | 实态说明 |
|---|---|---|---|---|
| `TK-CORE-001` | YAML 字典递归深合并与多分支叠层解析 | `verified` | `crates/tavernkit-core/src/merge.rs` | 已支持 `shared:`、`@node:layer`、`external_roots` 与顺序叠层 |
| `TK-CORE-002` | 两类媒介叠层与 `LayerFilter` | `verified` | `crates/tavernkit-core/src/merge.rs`、`prompt_export.rs` | 支持 `--only-layers` / `--exclude-layers` 导出紧凑提示词 |
| `TK-CORE-003` | 机械检查门禁（YAML / 禁词 / 纯原著零 `{{user}}` / SFW 隔离） | `verified` | `tavernkit check`、`check.rs` | 已实测大型作品仓样板（50 实体 0 错）与通用模块样板（7 实体 0 错） |
| `TK-CORE-004` | 列表合并算子（`$replace / $remove / $append`）与 `null / $disable` 删除语义 | `verified` | `crates/tavernkit-core/src/merge.rs` | 已实装 `$replace/$remove/$append` 与 `null/$disable` 删除语义并通过单测 |
| `TK-CORE-005` | `stages/` 与 `branches/` 独立实体目录自动发现 | `verified` | `crates/tavernkit-core/src/merge.rs:159-163` | 已实装并通过 `test_discover_entity_dirs_includes_stages_and_branches` |
| `TK-CORE-006` | `BranchConfig` 分支时间字段（`fork_at / merge_at / timeline_stage / sync_anchors`） | `verified` | `crates/tavernkit-core/src/model.rs:58-77` | 结构体与图谱边发射已补齐 |
| `TK-CORE-007` | 通用属性卡 + 常数公理静态冲突校验器 | `implemented` | `crates/tavernkit-core/src/check.rs` (`check_composition_axioms`) | 已接入 `check_project()`，校验 5 条常数公理（槽位互斥、可达前提、支撑守恒、优先级 0..=100、≥3 角色站位）；待补专项单测 |
| `TK-CORE-008` | ST 官方世界书递归字段透传、双模式编译与递归健康检查（`TAV-22`） | `verified` | `crates/tavernkit-core/src/{model,build,check}.rs` | `excludeRecursion`/`preventRecursion`/`delayUntilRecursion`/`ignoreBudget` 原样透传；支持 `layered`/`merged` 模式；`check` 自动诊断死条目、孤岛延迟、环、扇出爆炸与深链 |

## 二、人类双向 I/O（`TK-IO-*`）

| 永久 ID | 能力 | 状态 | 源码 / 入口锚点 | 实态说明 |
|---|---|---|---|---|
| `TK-IO-001` | `QUICK_NOTES.md` 无损刷新 | `verified` | `tavernkit quick-notes` | 已在大型作品仓样板落地 |
| `TK-IO-002` | `LIVE_BOOK.md` 锚点导出与回写 | `verified` | `tavernkit live-book` | HTML 注释锚点双向往返 YAML |
| `TK-IO-003` | `dist/` 产物矩阵编译 | `verified` | `tavernkit build` | 输出 `worldbook` / `LIVE_BOOK` / `compact` / `graph` / `manifest` |
| `TK-IO-004` | 单/双分支字段级 Diff 报告导出（CLI + REST API） | `verified` | `crates/tavernkit-core/src/diff.rs`、`GET /api/v1/projects/{project}/diff` | CLI 与 API 共享唯一核心实现并通过单测 |
| `TK-IO-005` | 媒介笔记归属预检器（`#src:` / `#origin:` → `manga` / `tv` 分拣） | `verified` | `tavernkit triage`、`triage.rs` | 扫描 `QUICK_NOTES.md` 与 `notes/*.md`，比对漫画基底自动分流 |
| `TK-LOCK-001` | 双锚定细颗粒度锁引擎（`yaml_key` / `md_block` / `line_range` + `UNLOCK_REQUESTS.md`） | `verified` | `tavernkit lock/unlock/lock-check`、`locks.rs` | 已接入 `check` (`lock_guard`) 与 `live-book apply` 写前拦截 |

## 三、图谱与关系模型（`TK-GRAPH-*`）

| 永久 ID | 能力 | 状态 | 源码 / 入口锚点 | 实态说明 |
|---|---|---|---|---|
| `TK-GRAPH-001` | 单项目基础图谱 `graph.json`（`extends` / `includes` / 角色名 `references`） | `verified` | `tavernkit graph`、`graph.rs` | 当前仅覆盖三类基础边 |
| `TK-GRAPH-002` | 时间轴排序边、`fork_at / merge_at`、`syncs_with` 边 | `verified` | `crates/tavernkit-core/src/graph.rs` | 已随 `TK-CORE-006` 落地并在 `build_graph()` 中发射 |
| `TK-GRAPH-003` | 工作区全仓图谱（`--scope workspace`，L1 生态 + L2 逻辑单元/分面/防火墙/Git 边界） | `implemented` | `crates/tavernkit-core/src/workspace_graph.rs` (`build_workspace_graph`) | 核心图谱构建与单测已落盘；待接入 CLI `--scope workspace` 与 API 端点 |
| `TK-GRAPH-004` | 孤儿分面与 `link.yaml ↔ workspace.yaml` 一致性门禁 | `implemented` | `crates/tavernkit-core/src/workspace_graph.rs` (`check_workspace_links`) | 核心门禁与单测（隔离/错配/孤儿）已落盘；待接入 CLI `check --workspace` |

## 四、存储、API 与运维（`TK-STORE-*` / `TK-API-*`）

| 永久 ID | 能力 | 状态 | 源码 / 入口锚点 | 实态说明 |
|---|---|---|---|---|
| `TK-STORE-001` | SQLite FTS5 可重建全文索引与搜索 | `verified` | `tavernkit index`、`sqlite.rs` | 已验绿 |
| `TK-STORE-002` | 全仓安全 CRUD（SHA-256 乐观锁、`originals/` 403、`.runtime/trash/` 软删） | `verified` | `workspace_fs.rs`、`/api/v1/files/*` | 已验绿 |
| `TK-STORE-003` | 声明式多 Harness `skills_sources` 管理器 | `verified` | `tavernkit skills`、`skills.rs` | 5/5 目标全 PASS |
| `TK-STORE-004` | 手动单向非破坏性云归档（`rclone copy --backup-dir`） | `verified` | `tavernkit archive`、`sync.rs` | 严禁定时任务与 `bisync` |
| `TK-API-001` | `axum` REST `/api/v1/*` + 可选 Bearer 鉴权 + OpenAPI 3.1 | `verified` | `crates/tavernkit-api/src/lib.rs` | 与薄壳 ST Server Plugin 共用后端 |
| `TK-OPS-001` | 可选外部工具链拉取（StageDog 按需缓存） | `verified` | `tavernkit toolchain` | 零核心 Node 依赖 |
| `TK-OPS-002` | 逻辑项目多根编辑器工作区生成（`.code-workspace`） | `verified` | `tavernkit workspace emit-editor`、`workspace_editor.rs` | 聚合主仓、四分面与上游依赖并自动只读保护 `originals/` 与锁账本 |
| `TK-OPS-003` | 可选 `liya-worldbook` 外部工具链集成（MIT `worldbook_tools.py`）与 ST 1.19.0 真实字段/陷阱检查 | `verified` | `crates/tavernkit-cli/src/main.rs`、`crates/tavernkit-core/src/{model,build,check}.rs` | 支持 `tavernkit toolchain {status,update,run} liya-worldbook`；核心字段与 `selectiveLogic`/二级键陷阱检查已落盘 |

## 五、前端（`TK-UI-*`）

| 永久 ID | 能力 | 状态 | 源码 / 入口锚点 | 实态说明 |
|---|---|---|---|---|
| `TK-UI-001` | 5 合 1 同构前端（基于 `satnaing/shadcn-admin` 模板，全量 29 路由 + 四层关系画布 + 时间滑块 + Monaco Diff） | `implemented` (in progress) | `ui/`、`docs/rfcs/ui-shadcn-admin-workbench.md` | 前端设计 Grill 已冻结并获批（`3dd19bb` 反例已删除归档） |
