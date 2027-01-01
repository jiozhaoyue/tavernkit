# 工作区文件夹怎么摆：让电脑和手机看到同一盘账

很多人一建多作品仓库就容易乱：角色卡放一个地方、正则放另一个地方、设定在子仓库、通用人物在共享目录。`tavernkit` 只用 **4 个大白话概念**把整个盘子理清，以后电脑、手机、编辑器和 CI 都按同一本花名册认项目。

## 4 个核心概念

| 概念 | 对应文件/位置 | 通俗理解 |
| --- | --- | --- |
| **工作区（Workspace）** | 根目录 `workspace.yaml` | 整个创作大本营的总花名册：记录素材放哪、导出放哪、网盘叫什么名字、下面一共管了哪些项目。 |
| **项目单元（Unit）** | `project.yaml` 里的 `id`、`kind`、`rating` | 你眼里的“一个独立作品或模块”，比如一部作品 `sample_work`、一个原创角色 `hero`、一个共享底盘 `shared_universe` 或一个通用规则包 `rules_pack`。 |
| **资产分面（Facet）** | `Lorebooks/`、`Characters/`、`Regex/`、`Scripts/`、`Presets/` | 同一个作品按 SillyTavern 资产类型拆开的 4～5 个抽屉。世界书放 `Lorebooks/`，开场白放 `Characters/`，正则放 `Regex/`，脚本放 `Scripts/`，每个抽屉放一张 `link.yaml` 指回同一个项目 `id`。 |
| **Git 边界（Repo）** | `.git` 或 `.gitmodules` | 决定“提交一次 Git 到底打包哪些文件夹”。可以是整个父仓一个大库，也可以把重头作品做成独立子模块仓库（submodule），手机和电脑都要靠它决定拉哪个仓。 |

## 一个看得懂的真实目录例子

```text
<workspace-root>/                    ← 父 Git 仓
├── workspace.yaml                   ← 总花名册（登记全部项目 id、类型、分级、网盘别名）
├── justfile                         ← 常用快捷命令入口
├── Lorebooks/
│   ├── Shared_World/                ← 普通目录（跟着父仓一起提交）
│   │   ├── project.yaml             ← id: shared_world, kind: shared, rating: sfw
│   │   └── entities/...
│   └── SampleWork/                  ← 可以是独立 Git 子模块（submodule）
│       ├── project.yaml             ← id: sample_work, kind: work, rating: sfw
│       ├── .tavernkit/locks.yaml    ← 内容锁账本
│       ├── QUICK_NOTES.md           ← 平时随手记灵感
│       ├── UNLOCK_REQUESTS.md       ← 手机端勾一下就能申请解锁
│       └── entities/
│           └── characters/hero/
│               ├── base.yaml
│               └── layers/tv_s1.yaml
├── Characters/SampleWork/link.yaml  ← 写明 project_id: sample_work, asset_type: character_card
├── Regex/SampleWork/link.yaml       ← 写明 project_id: sample_work, asset_type: regex
├── Scripts/SampleWork/link.yaml     ← 写明 project_id: sample_work, asset_type: scripts
└── .runtime/workspaces/             ← 自动生成，不入 Git
    └── sample_work.code-workspace   ← 把主仓 + 3 个抽屉 + 依赖打包成一个编辑器视图
```

## 怎样才算一个“正式登记的项目”

新增作品时，只需要核对这 **3 步**：

1. 在根目录 `workspace.yaml` 的 `nodes:` 里加一条，填清唯一的 `id`、`kind`（`work` / `oc` / `module` / `shared` / `preset_pack`）、分级 `rating`（`sfw` 或 `nsfw`），以及它的物理路径。
2. 在该作品自己的 `project.yaml` 里写明相同的 `id`、`kind`、`rating` 和 `depends_on`（依赖哪些共享底盘）。
3. 在 `Characters/`、`Regex/`、`Scripts/` 下对应目录里放一张 `link.yaml`，写明它归属哪个 `project_id`。

## 电脑和手机上实际怎么用

- **在电脑 VS Code 里**：跑一条命令生成聚焦工作区文件，打开后左侧一次就只看到这个作品的世界书、角色卡、正则、脚本和它依赖的共享底盘，不会在几百个文件夹里迷路：

```bash
tavernkit workspace emit-editor --workspace <workspace-root> --all
```

- **在手机上**：
  - 电脑开着时：手机浏览器连回 `code serve-web` / `code tunnel`，打开同一份 `.runtime/workspaces/sample_work.code-workspace`，看到的文件夹跟电脑完全一致；
  - 电脑关着时：手机用 Git 客户端（如 Termux + `git`、iOS Working Copy）拉取父仓时务必带 `--recurse-submodules`，改纯文本 YAML/Markdown 后**先在改动的子模块里提交推送，再回到父仓更新子模块指针并推送**。完整步骤见 [多端分布式协作指南](../guides/multi-root-editor.md)。

## 常见翻车怎么办

- **只改了父仓忘了子模块里的文件没推**：手机回到电脑一拉发现“我昨晚写的呢”。记住口诀：**有 `.git` 的子目录先 commit+push 里面，再 commit+push 外面的父仓。**
- **改了文件夹名字却没改 `workspace.yaml` 和 `link.yaml`**：`tavernkit` 会把找不到归属的目录标成未登记（`unregistered`）。改名前先把这三处同步改好。
- **规划中门禁**：自动拦截孤儿分面与 `link.yaml ↔ workspace.yaml` 漂移的检查项（`TK-GRAPH-004`）目前为 `planned`，现阶段修改目录结构后建议顺手跑 `tavernkit check` 与 `workspace emit-editor --all` 核验。
