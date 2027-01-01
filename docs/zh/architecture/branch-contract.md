# 分支配置与合并规则：`branches/<名字>.yaml` 逐行看懂

每条分支就是一个普通的 YAML 文本文件，放在 `branches/<名字>.yaml`。你用电脑 VS Code 或手机任意文本编辑器打开就能改，改完用 Git 一比就能看清改了哪一行。

## 一份完整例子（带中文逐行解释）

```yaml
description: 从 t0 分叉出来补一段前期日常，在 t3 前合回主线
extends: main                  # 继承哪条基础分支
fork_at: t0                    # [契约预留，TK-CORE-006 待实装] 从哪个时间点分出
merge_at: t3                   # [契约预留，TK-CORE-006 待实装] 在哪个时间点并回
timeline_stage: stage_1        # [契约预留，TK-CORE-006 待实装] 属于哪个阶段
sync_anchors:                  # [契约预留，TK-CORE-006 待实装] 交汇锚点名
  - sync-stage1-gate
stack:                         # 从底往顶按顺序叠！越靠下的文件优先级越高
  - shared:base                # 1. 先铺共享世界观底盘
  - base                       # 2. 再铺本项目基础正史
  - layers/adaptation_a        # 3. 叠上改编层（例如动画层）
  - layers/main_au             # 4. 叠上你的主线二创覆写层
  - branches/sample_rejoin     # 5. 最顶上叠本分支自己的改动
```

> [!NOTE]
> 当前源码 `BranchConfig` 已生效字段为 `description`、`extends`、`stack`、`exclude_entities`、`external_roots`；上面标注 `TK-CORE-006` 的时间轴字段暂作预留契约，尚未参与编译与图谱计算。

## 最常见的 4 种改法（改前 → 改后直接抄）

### 1. 普通字典字段：只写要改的键，其余自动留着

底层 `base.yaml`：
```yaml
profile:
  name: 林小满
  role: 吉他手
  favorite_drink: 冰美式
```
上层 `layers/tv_s1.yaml`：
```yaml
profile:
  favorite_drink: 热可可
```
合成结果：`name` 和 `role` 原封不动保留，`favorite_drink` 变成 `热可可`。

### 2. 列表（数组）：默认往后面追加，也可以精确替换/删除

底层 `base.yaml`：
```yaml
tags:
  - 怕生
  - 练琴狂
```

| 你想做的事 | 上层怎么写 | 合成结果 |
| --- | --- | --- |
| 往末尾**加**一条（默认） | `tags: [爱喝热可可]` | `[怕生, 练琴狂, 爱喝热可可]` |
| 明确写**追加**（`$append`） | `tags: { $append: [爱喝热可可] }` | `[怕生, 练琴狂, 爱喝热可可]` |
| **整张列表换掉**（`$replace`） | `tags: { $replace: [台风稳健, 主唱] }` | `[台风稳健, 主唱]` |
| **精准剔除**某一项（`$remove`） | `tags: { $remove: [怕生] }` | `[练琴狂]` |

### 3. 彻底删掉底层某个键或整条内容

底层有个字段你在这条支线里想完全抹掉，用下面任意一种写法即可：

```yaml
old_note: null                 # 写法一：设成 null 移除该键
extra_scene: "$disable"        # 写法二：字符串标记禁用
legacy_hook: { $disable: true } # 写法三：对象标记禁用
```

### 4. 怎么查某个字段到底是被哪个文件改掉的

编译时 `tavernkit` 会记住每个字段最终来自哪一层文件。以后在网页/App 检查器里点开条目，就能看到差分来源路径。CLI 端单/双分支字段级 Diff 报告（`tavernkit diff`，`TK-IO-04`）目前在规划中；眼下在电脑或手机终端直接用 `git diff` 对比源文件即可。

## 常见翻车怎么办

- **列表删不掉项**：直接写少了那一项只会触发“追加”，记得包一层 `{ $remove: [...] }` 或 `{ $replace: [...] }`。
- **YAML 缩进报错**：手机输入法容易打进全角冒号 `：` 或 Tab 制表符。保存后跑 `tavernkit check <项目路径>` 或推到 GitHub 让 Actions 自动报出具体行号。
