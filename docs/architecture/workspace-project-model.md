# 工作区项目定义与四层关系图谱

> 适用范围：`tavernkit` 通用工作区模型与 `graph.json` 规范（领域无关，零作品硬编码）。
> 关联能力：`TK-GRAPH-001`、`TK-GRAPH-003`、`TK-GRAPH-004`。

## 一、四个正交概念（告别「靠文件夹名字猜项目」）

过去容易把「目录名」「Git 仓」「项目」「共享模块」混为一谈。正式模型拆解为 4 个互不混淆的对象：

| 概念 | 唯一身份锚点 | 职责 |
|---|---|---|
| **Workspace（工作区）** | `workspace.yaml` | 登记外部工具、三根物理存储、技能源、云归档远端与全部逻辑单元表 |
| **Unit（逻辑单元 / 项目）** | 永久 `id` + 必填 `kind` + `rating` | 真正意义上的项目单位：`work`（独立交付作品）、`oc`（跨作品角色包）、`module`（可正交挂载的功能包）、`shared`（共享宇宙/蓝图）、`preset_pack`（全局预设包） |
| **Facet（资产分面）** | `project_id` + `asset_type` | 同一逻辑单元在不同目录树中的切面：`lorebook`、`character_card`、`regex`、`scripts`、`preset` |
| **Repo（物理 Git 边界）** | `git_root` | 版本控制与远端分发边界（独立子模块或由父单体仓托管）。一个 Git 仓可容纳 1 个或多个逻辑单元，与 `id` 保持解耦 |

## 二、判定「这是一个项目」的三条充要条件

1. 已在 `workspace.yaml` 登记唯一 `id`、`kind` 与分级 `rating`（`sfw | nsfw`）；
2. 存在主清单 `project.yaml`，显式自报 `id`、`kind`、`rating`、`tool_ref`、`depends_on` 与分级策略；
3. 通过孤儿分面校验：所有资产分面目录下的实体目录均携带 `link.yaml` 且唯一反查至已登记 `id`；分面路径以 `workspace.yaml` 为单真源（或由校验门禁强一致对账）。

## 三、四层下钻关系图谱（C4 风格）

统一由 `tavernkit graph` 产出机器可读 JSON，前端通过同一画布四档缩放切换：

1. **L1 生态与外设层（`--scope workspace`）**：工作区 ↔ 编译工具链 ↔ 只读原件存储（逻辑 ID + 哈希）↔ 可重建派生区 ↔ 技能分发源 ↔ Git 远端 ↔ 手动单向云归档。
2. **L2 单体仓模块与边界层（`--scope workspace`）**：
   - `depends_on`（作品 → 共享底盘）
   - `blueprint_conforms`（结构蓝图 → 各作品槽位映射）
   - `cross_node_import`（跨节点叠层引用 `@<node_id>:<layer>`）
   - `facet_of`（各资产分面目录 → 所属逻辑单元 `id`）
   - `isolation_boundary`（分级防火墙：`sfw -> nsfw` 标红色阻断线）
   - `repo_boundary`（Git 子模块物理框）
   - `knowledge_link`（项目 ↔ `.trellis/` / 文档 / 只读手稿）
3. **L3 单项目分支与线性时间轴层（`--scope project`）**：`extends`、`overrides`、`fork_at`、`merge_at`、`syncs_with`、`mounts_orthogonal`。
4. **L4 实体与正交约束层（`--scope project`）**：`references`、字段级 Delta、属性卡参数与公理校验告警。

## 四、防漂移约束

- 任何未在 `workspace.yaml` 登记的资产目录或全局预设包均在 L2 图谱标红为 `unregistered`，并在校验时给出明确缺口报告。
- `project.yaml` 的 `id` 必须与 `workspace.yaml` 登记的 `id` 全等；`tool_ref` 统一指向当前生效工具链。
