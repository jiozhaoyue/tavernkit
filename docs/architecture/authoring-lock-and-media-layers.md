# 多端创作、细颗粒度锁定与原著媒介叠层规范

> 适用范围：`tavernkit` 通用引擎层（与具体作品数据解耦）。

## 一、设计目标

为非代码场景（手机、平板、电脑普通编辑器）提供稳定、可校验、防误改的创作闭环：
1. **读写分离**：速记池（`QUICK_NOTES.md`、`notes/inbox_*.md`）随时零摩擦录入；真源修改经 `LIVE_BOOK.md` 或 YAML 执行，受锁账本与合并门禁保护。
2. **双锚定细颗粒度锁（`TK-LOCK-001`）**：支持 YAML 语义键路径（`yaml_key`）、Markdown 区块（`md_block`）与物理行区间（`line_range`）三种粒度，统一落盘 `.tavernkit/locks.yaml` 保存 SHA-256 哈希。
3. **两步显式解锁**：修改任何锁定内容前必须显式解锁（CLI `tavernkit unlock <id>` 或手机端在 `UNLOCK_REQUESTS.md` 勾选 `- [x] unlock: <id>` 由 `tavernkit lock-check --consume-requests` 消费）。
4. **原著媒介单向叠层与上游优先分拣（`TK-CORE-004` + `TK-IO-005`）**：严格按 `canon_base -> media_manga -> media_tv -> media_spinoff/movie -> au/branch` 单向增量叠层。
5. **逻辑项目跨模块多根工作区（`TK-OPS-002`）**：由 `tavernkit workspace emit-editor` 按 `workspace.yaml` 聚合主仓、四分面与上游依赖，生成 `.runtime/workspaces/<unit_id>.code-workspace`。

## 二、细颗粒度锁协议（`TK-LOCK-001`）

### 2.1 三类锚定粒度
- `yaml_key`：点分 YAML 键路径（如 `角色标识.全名`），对规范化后的子树计算 SHA-256，天然免疫上下插行偏移。
- `md_block`：在 Markdown/文本中用 `<!-- @lock:start(id=...) -->` … `<!-- @lock:end -->`（或 `# @lock:start(id=...)` … `# @lock:end`）包裹，对区块正文计算 SHA-256。
- `line_range`：1-based 闭区间物理行（如 `12` 或 `12-18`），适用于纯文本定稿段。

### 2.2 硬拦截边界
- `tavernkit check` 自动调用 `lock_guard` 门禁，任何 `status: locked` 条目哈希失配均返回错误（`exit 1`）。
- `tavernkit live-book apply` 在落盘前对每个待改文件执行 `verify_pending_file_write`，命中活跃锁直接中止写回。
- `originals/` 维持文件系统只读与 API `403` 物理隔离。

### 2.3 零命令行手机解锁协议（`UNLOCK_REQUESTS.md`）
手机编辑器在项目根目录 `UNLOCK_REQUESTS.md` 写入并勾选：
```markdown
- [x] unlock: L-btr-001 修正原作第 1 卷细节
```
回到电脑端（或 CI/服务端）执行 `tavernkit lock-check <project> --consume-requests`，自动将对应锁置为 `unlocked` 并将该行标记为 `[CONSUMED]`。

## 三、原著媒介叠层与增量算子（`TK-CORE-004` + `TK-IO-005`）

### 3.1 合并算子
`merge_values` 在字典递归合并基础上支持：
- 列表算子：`$replace`（整表替换）、`$remove`（精确剔除）、`$append`（尾部追加）；
- 删除语义：`null`、`"$disable"` 或 `{ "$disable": true }` 删除上游键。

### 3.2 上游优先分拣协议（`tavernkit triage`）
笔记行使用轻量双标签区分「观察出处」与「真实起源层」：
```markdown
- [ ] `@gotoh_hitori` `#src:tv:ep04` `#origin:manga?` 吉他英雄账号细节
- [ ] `@ijichi_nijika` `#src:tv:ep08` `#origin:tv_only` 演出前后台加戏对白
```
`tavernkit triage <project>` 扫描 `QUICK_NOTES.md` 与 `notes/*.md`，比对 `base.yaml` 与 `*manga*` 层语料，自动归类为：
- `manga_existing`：漫画/基底已存在，仅补 `provenance` 并在 TV 有演出差异时写 1 行增量；
- `manga_new`：先落 `media_manga`，再按需叠 `media_tv`；
- `tv_delta`：直接用 `$append`/`$remove`/`$replace` 落 `media_tv`；
- `unknown_pending`：留待核实队列。

## 四、逻辑项目跨模块多根工作区（`TK-OPS-002`）

`tavernkit workspace emit-editor --workspace <root> --unit <id> | --all` 读取 `workspace.yaml` 与各分支 `external_roots`，输出 `.runtime/workspaces/<unit_id>.code-workspace`，自动包含：
1. `[Main]` 主作品 Lorebook；
2. `[Facet]` 该单元的 `character_card`、`regex`、`scripts` 分面目录；
3. `[Dep]` 全部 `depends_on` 与跨单元引用节点（`nsfw` 节点显式标记 `[Dep:NSFW-Isolated]`）；
4. 默认开启 `files.readonlyInclude` 保护 `**/originals/**` 与 `**/.tavernkit/locks.yaml`。
