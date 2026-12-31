# 多根编辑器工作区

按逻辑单元生成聚焦的 `.code-workspace` 文件，保证电脑端与手机端浏览器 IDE 具备一致的工作范围。

```bash
tavernkit workspace emit-editor --workspace <root> --all
```

产物输出至 `.runtime/workspaces/<unit_id>.code-workspace`（忽略入 Git），自动聚合：

1. `[Main]` 主 Lorebook 单元。
2. `[Facet]` 单元分面目录（`character_card`、`regex`、`scripts`）。
3. `[Dep]` 经 `depends_on` 或 `@node:layer` 声明的上游依赖（受限依赖标记为 `[Dep:NSFW-Isolated]`）。
4. `files.readonlyInclude` 自动只读保护 `**/originals/**` 与 `**/.tavernkit/locks.yaml`。

## 桌面与移动对等工作区

在受认证 HTTPS/SSH 后运行 VS Code Server（`code serve-web`）或 Tunnel（`code tunnel`），手机与平板浏览器即可直开同一份 `.code-workspace`、集成终端与 Git Diff 视图。
