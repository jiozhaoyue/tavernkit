# 媒介笔记分拣

速记条目使用双标签区分“观察出处”（`#src:`）与“真实起源层”（`#origin:`）。

```markdown
- [ ] `@char_alpha` `#src:tv:ep04` `#origin:manga?` 关键道具背景细节
- [ ] `@char_beta` `#src:tv:ep08` `#origin:tv_only` 演出前后台加戏对白
```

执行：

```bash
tavernkit triage <project>
```

命令扫描 `QUICK_NOTES.md` 与 `notes/*.md`，比对基底与漫画层语料并输出分类建议：

- `manga_existing`：基底/漫画已存在，仅补出处并在演出有差异时写最小 TV 增量。
- `manga_new`：先落基底/漫画层，再按需叠加 TV 层。
- `tv_delta`：使用 `$append`、`$remove`、`$replace` 或 `$disable` 直接写入 TV 层。
- `unknown_pending`：暂留待核实队列。
