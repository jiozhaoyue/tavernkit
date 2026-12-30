# tavernkit 仓库交接文档（HANDOFF）

> 最后更新：2026-12-30
> 本地路径：`<workspace-root>/tavernkit`
> GitHub 仓库：`https://github.com/jiozhaoyue/tavernkit`（Public，`main`）
> Release 二进制：`target/release/tavernkit`（v0.1.0）
> 规范真源：`.trellis/spec/{architecture.md,isomorphic-adapters.md,ci-dist-matrix.md}` & `.trellis/workspace/implementation-plan.md`

## 一、定位与红线

- **独立 Rust 治理工具链**：彻底替代原 `StageDog/tavern_helper_template` fork，零历史包袱、零 Python 运行时依赖。
- **后端 2 合 1 同构**：`tavernkit serve`（独立/Docker/云端）与 `adapters/st-server-plugin/index.js`（≤45 行薄壳 SillyTavern Server Plugin）共用同一套 Rust `axum` REST 后端。
- **Phase 1 严禁写前端**：`ui/` 目录仅保留 `README.md`，严禁在未完成独立前端框架 Grill 前手写任何 HTML/CSS/SVG/JS 界面。
- **StageDog 降级为可选上游工具链**：通过 `tavernkit toolchain update stagedog` 按需拉取未修改上游至 `~/.cache/tavernkit/toolchains/stagedog/`。

## 二、当前已验证能力与线上状态

- **Workspace Crates**：`tavernkit-core`（YAML 深合并、两类媒介叠层、纯原著零 `{{user}}` 门禁、`QUICK_NOTES.md` 无损刷新、`LIVE_BOOK.md` 锚点导出/回写、`dist/` 矩阵编译、`graph.json`）、`tavernkit-store`（SQLite FTS5 索引 + `rclone copy --backup-dir <remote>_history/<ts>` 单向非破坏性云归档 + StageDog 工具链管理）、`tavernkit-api`（`axum` REST API）、`tavernkit-cli`。
- **真机实测结果（`SampleWork`）**：
  - `cargo test --workspace` 全绿；GitHub Actions CI 全绿。
  - `tavernkit check`：`entities=50 branches=11 errors=0 warnings=0`。
  - `tavernkit build`：`canon_manga` / `canon_movie` `worldbook.json` 零 `{{user}}`，`main` 无损保留 357 处。
  - `tavernkit archive`：已修复 `--backup-dir` 与目标路径重叠问题（改为同级 `<remote>_history/<ts>`），已实测通过 `gd:workspace-repo` 与 `od:workspace-repo`。

## 三、下一阶段（Phase 2）接续点

1. **前端 5 合 1 独立 Grill**：选定成熟开源前端框架与设计系统后，构建单一前端包并接入 4 个薄壳 `iframe` + 4 消息 `HostBridge`（ST Extension / Tavern Helper / Userscript / Browser Extension）。
2. **多作品推广**：将 `SampleWorkB`、`SampleWorkC`、`SampleWorkD`、`SharedActors`、`IsolatedModule` 依次接入 `tavernkit check` / `build` / `quick-notes` 统一治理。
