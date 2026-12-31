# 工作区逻辑项目模型

四个正交概念取代“靠目录同名猜测项目”的隐式约定。

| 概念 | 唯一身份锚点 | 职责 |
| --- | --- | --- |
| **Workspace（工作区）** | `workspace.yaml` | 登记根目录、技能源、归档远端与全部逻辑单元 |
| **Unit（逻辑单元）** | `id` + `kind` + `rating` | 逻辑项目（`work`、`oc`、`module`、`shared`、`preset_pack`） |
| **Facet（资产分面）** | `project_id` + `asset_type` | 切面目录（`lorebook`、`character_card`、`regex`、`scripts`、`preset`） |
| **Repo（物理 Git 边界）** | `git_root` | 版本控制边界（父单体仓或子模块） |

## 判定为正式项目的三条充要条件

1. 在 `workspace.yaml` 登记唯一 `id`、`kind` 与分级 `rating`（`sfw` 或 `nsfw`）。
2. 在 `project.yaml` 显式声明一致的 `id`、`kind`、`rating`、`tool_ref` 与 `depends_on`。
3. 全部资产分面目录均携带 `link.yaml` 并唯一反查至已登记 `id`。
