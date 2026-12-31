# 四层下钻关系图谱

`tavernkit graph` 产出机器可读 JSON，支撑 C4 风格四层渐进缩放。

1. **L1 生态与外设层（`--scope workspace`）**：工作区、编译器二进制、只读原件存储、派生输出根、技能分发源、Git 远端与手动云归档远端。
2. **L2 单体仓模块与边界层（`--scope workspace`）**：
   - `depends_on`：单元依赖关系。
   - `blueprint_conforms`：共享结构蓝图与各单元槽位映射。
   - `cross_node_import`：跨单元叠层引用（`@<node_id>:<layer>`）。
   - `facet_of`：资产分面目录归属逻辑单元。
   - `isolation_boundary`：分级防火墙（`sfw -> nsfw` 标红阻断）。
   - `repo_boundary`：Git 子模块物理分组框。
   - `knowledge_link`：指向规范、文档与只读手稿。
3. **L3 分支与线性时间轴层（`--scope project`）**：`extends`、`overrides`、`fork_at`、`merge_at`、`syncs_with`、`mounts_orthogonal`。
4. **L4 实体与正交约束层（`--scope project`）**：实体引用、字段来源 Delta、属性卡参数与静态公理告警。

未登记目录在校验期显式标记为 `unregistered` 节点。
