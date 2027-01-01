# 两类媒介与正史叠层：同一部作品有漫画、动画、剧场版怎么存

如果一部作品同时有漫画、动画第一季、动画第二季、剧场版和你的二创主线，**最累的写法是复制 5 份完整角色卡**——只要改一个口癖，5 份全得跟着改。

`tavernkit` 的做法像“透明胶片叠起来”：**底下一张放最稳的基础正史，上面每张只写“新加了什么、改了什么”**。

## 两类情况分别怎么放

```text
entities/characters/hero/
├── base.yaml                  ← A 类底层：基础正史（比如原作漫画，禁写 {{user}}）
├── layers/
│   ├── tv_s1.yaml             ← A 类叠层：只写动画第 1 季多出的演出和设定
│   ├── tv_s2.yaml             ← A 类叠层：只写动画第 2 季的新增变化
│   ├── movie_recap.yaml       ← A 类叠层：总集篇剧场版的局部调整
│   └── au_main.yaml           ← 你的主线二创覆写层，叠在最上面

entities/characters/hero_spinoff_movie/
└── base.yaml                  ← B 类独立正史：剧情线完全独立的新剧场版/外传，单开一个新实体
```

- **A 类（同源改编层）**：同一段故事的不同改编版本（漫画 → 动画 → 总集篇），放到同一个实体目录里。`layers/` 里的文件**只写有变化的那几行**，没提到的字段自动沿用下层。
- **B 类（独立正史轨道）**：平行外传、原创电影，剧情和时间线跟主故事完全不同，直接建一个新的实体目录，维护它自己的 `base.yaml`。
- **跨作品复用角色或设定**：如果 B 作品想直接引用共享角色库里的主角，不用复制档案，在分支配置的 `stack` 里写一行 `@shared_actor:base` 即可，`tavernkit` 会按根目录 `workspace.yaml` 找到那个仓并叠进来。

## 日常在手机上怎么改才不乱

1. 追番看到一个新细节，先别纠结它到底算漫画还是动画，直接往项目里的 `QUICK_NOTES.md` 或 `notes/inbox_tv.md` 记一行：
   ```markdown
   - [ ] `@hero` `#src:tv:ep04` `#origin:manga?` 练习前总先敲三下谱架
   - [ ] `@hero` `#src:tv:ep08` `#origin:tv_only` 后台上台前额外加的深呼吸镜头
   ```
2. 回到终端或 CI 跑 `tavernkit triage <项目路径>`，工具会告诉你这条该放回 `base.yaml`，还是只往 `layers/tv_s1.yaml` 补一条增量（详细见 [媒介笔记分拣](../guides/media-triage.md)）。
3. **只想导出某一层给外部 AI 当系统提示词**（例如只要漫画基底 + 你的主线二创，去掉动画原创镜头）：

```bash
tavernkit export-prompt <项目路径> \
  --branch main \
  --exclude-layers layers/tv_s1,layers/movie_recap \
  --out <derived-root>/prompt-exports/sample_work
```

执行后会生成一个干净的 Markdown 提示词文件，以及附带精确字符数与 Token 估算的 `manifest.json`。

## 为什么 `base.yaml` 里禁止写 `{{user}}`

底层正史是所有分支和同人线的公共地基。把玩家占位符 `{{user}}` 留在顶层的 `au_main.yaml` 或开场白里，`tavernkit check` 就能确保纯原作层随时能干干净净地复用或导出。

## 常见翻车怎么办

- **在 `layers/tv_s1.yaml` 里把整份 `base.yaml` 都复制了一遍**：以后改 `base.yaml` 的名字或身高，动画层会用旧值把你盖回去。记住 `layers/` 只写改动的字段。
- **想删掉底层某句话却直接留空**：空字符串可能会让结果变怪；想彻底删掉底层继承来的键或列表项，用 [分支契约与合并算子](./branch-contract.md) 里的 `null`、`"$disable"` 或 `$remove`。
