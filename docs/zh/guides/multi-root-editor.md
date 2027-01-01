# 手机 + 电脑 + Git + 网盘：多端分布式协作实战手册

目标很简单：**无论电脑开着还是关着，无论你在手机、平板还是电脑前，都能看到同一套工作区、改同一批 YAML/Markdown、查清报错，并安全同步到多端**。

## 一、先选你当下用的通道（3 条通道各管一摊）

| 通道 | 什么时候用 | 管什么文件 | 核心优点 |
| --- | --- | --- | --- |
| **1. 在线同构（电脑开着）** | 回家或手机能连回电脑 | 全工作区 `.code-workspace` + 唯一网页 UI `ui/dist` | 手机上打开跟电脑 100% 一样：多根文件树、集成终端、Git Diff、关系图谱全齐。 |
| **2. 离线分布式 Git（电脑关着也行）** | 通勤、出门、多设备各自离线改 | 父仓 + 子模块里的全部纯文本真源（YAML / Markdown / 正则 / 脚本） | 真正分布式：能断网改、能看历史、能合并冲突，推上 GitHub 后由 Actions 自动跑 `check` 和预览构建。 |
| **3. 网盘与局域网直传** | 拿成品包、手机快速看/存 `LIVE_BOOK.md` 或随手草稿 | 成品发布区、备份归档、**不含 `.git`** 的纯文本交换区 | 手机网盘 App 直接看、直接下载导入酒馆；源码真源保持单向归档 + 隔离对账回流，避免双向覆盖把 `.git` 搞坏。 |

## 二、通道 1：电脑开着时，手机直开“跟电脑一样的工作区”

1. 在电脑上先给所有项目生成聚焦工作区文件（产物落在 `.runtime/workspaces/`，自动忽略入 Git）：
   ```bash
   tavernkit workspace emit-editor --workspace <workspace-root> --all
   ```
   每个 `.code-workspace` 自动打包：主世界书目录 + `Characters/Regex/Scripts` 三个抽屉 + `depends_on` 依赖（受限依赖标记为 `[Dep:NSFW-Isolated]`），并自动把 `**/originals/**` 与 `**/.tavernkit/locks.yaml` 设为只读。
2. 先检查一个空闲端口，再用受保护的隧道/内网访问方式启动 VS Code 网页版（或 `code tunnel`）：
   ```bash
   code serve-web \
     --host 127.0.0.1 \
     --port <空闲端口> \
     --default-workspace <workspace-root>/.runtime/workspaces/<unit_id>.code-workspace \
     --connection-token-file <令牌文件> \
     --accept-server-license-terms
   ```
3. 如果想顺带用 `tavernkit` 的图形界面（文件 Monaco 编辑、409 冲突左右 Diff、图谱、锁、速记分拣）：
   ```bash
   TAVERNKIT_API_TOKEN="<强随机令牌>" tavernkit serve \
     --workspace <workspace-root> \
     --bind 0.0.0.0:<另一空闲端口> \
     --ui-dist <tavernkit-root>/ui/dist
   ```
4. 手机浏览器通过 HTTPS 反向代理/SSH 端口转发打开，添加到主屏幕即可当 App 用。

## 三、通道 2：电脑关着时，手机直接用 Git + 编辑器改全工作区

### 第 1 步：首次拉取（**一定要带子模块！**）

- **Android（Termux）**：
  ```bash
  pkg install git lazygit neovim   # 或者用你顺手的手机编辑器打开 Termux 共享目录
  git clone --recurse-submodules <父仓远端URL> my-workspace
  cd my-workspace
  ```
- **iOS（Working Copy） / 图形化 Git 客户端**：克隆父仓后，把「拉取子模块（Submodules）」开关打开，确保子模块目录都变成真实内容。

### 第 2 步：在手机上改文件

- 普通文字、世界书、角色设定都在 `Lorebooks/<作品>/entities/.../*.yaml` 里；
- 灵感随手记直接往 `QUICK_NOTES.md` 或 `notes/inbox_*.md` 追加一行；
- 遇到内容锁挡路时，在手机编辑器里打开 `UNLOCK_REQUESTS.md`，勾选：
  ```markdown
  - [x] unlock: L-work-001 核对设定后微调
  ```
  回到有 `tavernkit` 的电脑或 CI 时运行 `tavernkit lock-check <项目> --consume-requests` 就会自动解锁并复核。

### 第 3 步：提交并推送（记住子模块先后顺序！）

只要改动落在独立子模块目录里（比如 `Lorebooks/SampleWork/`），**先推里面，再推外面**：

```bash
# 1. 先进入改动的子模块，切回主分支（避免游离 HEAD）、提交并推送
cd Lorebooks/SampleWork
git checkout main
git pull --ff-only
git add -A && git commit -m "edit: update hero profile"
git push

# 2. 回到父仓，把子模块的新提交指针一起登记并推送
cd ../..
git pull --ff-only
git add Lorebooks/SampleWork
git commit -m "chore: bump SampleWork submodule"
git push
```

- **普通目录**（没有独立 `.git` 的共享底盘、文档、草稿）直接在父仓里 `git add / commit / push` 即可。
- **回到电脑怎么同步**：在父仓跑 `git pull --ff-only --recurse-submodules`（或 `git submodule update --remote` 检查子模块最新提交）。

### 第 4 步：没有电脑时怎么查报错？

- 每次推送 GitHub 后，可以在工作区父仓与子模块配置 GitHub Actions 自动运行 `tavernkit check`（校验 YAML 缩进、禁词、`base.yaml` 零 `{{user}}`、锁完整性与 `sfw -> nsfw` 防火墙），失败会直接标红到具体文件和行号。
- 手机端如果在 Termux 里放置了对应架构的 `tavernkit` 可执行文件，也能直接离线跑 `tavernkit check`、`build`、`triage` 与 `live-book`。

## 四、通道 3：网盘（`rclone`）与直传怎么配合才不搞坏仓库

> [!WARNING]
> **不要把网盘双向同步工具（如 `rclone bisync`）或挂载盘直接指向含 `.git` 的源码工作区**。网盘冲突副本（`xxx (1)`）和中断写入会直接破坏 `.git` 索引与对象库。

安全的多端网盘闭环这样做：

1. **源码单向备份到网盘**（在 `workspace.yaml` 的 `archive_remotes` 里登记别名 `<remote_key>` 后手动执行）：
   ```bash
   tavernkit archive --src <workspace-root> --remote <remote_key>
   ```
   底层执行 `rclone copy --backup-dir <远端>_history/<时间戳>`，老文件全部进带日期的历史目录，零静默误删。
2. **手机从网盘直接拿成品 / `LIVE_BOOK.md`**：成品包导出到 `<derived-root>/releases/<tag>/` 并归档至网盘 `Releases/`，手机网盘 App 直接打开阅读或下载导入 SillyTavern。
3. **手机在网盘修改单份文稿再回流电脑**：只把**无 `.git` 的纯文本交换目录**（例如 `Inbox/` 或单份导出的 `LIVE_BOOK.md`）放进网盘交换区；回到电脑先拉到隔离区（如 `<derived-root>/_workspace/drive_pull_YYYY-MM-DD/`），核对大小与哈希后合入 Git 工作区并跑 `tavernkit check`。
4. **局域网/跨端即时直传（可选 Syncthing）**：如果不想每次手工传成品或草稿，只同步上述**非 `.git`** 目录，并在 `.stignore` 显式忽略 `.git`、`.runtime`、`node_modules`、`dist`。

## 五、手机端最容易踩的 5 个坑

1. **子模块变“游离 HEAD”导致提交找不到**：提交前先确认 `git status` 显示在 `main` 分支，不要直接在 detached HEAD 上写长篇改动。
2. **改完子模块忘了推父仓指针**：手机只推了子模块，电脑只拉父仓不带子模块参数，两边就对不上。按上面“先推里、再推外”执行即可。
3. **手机键盘误打全角冒号或制表符**：YAML 只认英文半角 `:` 加空格缩进；报错时优先看 `check` 报出的行号。
4. **换行符变来变去导致满屏假 Diff**：在仓库 `.gitattributes` 统一固定 `* text=auto eol=lf`。
5. **同时改了电脑和手机的同一行**：遇到 Git 冲突不要盲点覆盖；先用 `git diff` 或 `tavernkit` 的并排 Diff 看清两边差异，留住双方有效段落后再提交。
