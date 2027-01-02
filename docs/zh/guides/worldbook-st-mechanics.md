# SillyTavern 世界书 1.19.0 实证机制与可选工具链

> 机制依据 [SillyTavern](https://github.com/SillyTavern/SillyTavern) 1.19.0 源码，总结与校验方法参考自 [liya-sillytavern-worldbook](https://github.com/feverZHONG/liya-sillytavern-worldbook)（代码 MIT，文档 CC BY 4.0，署名 **莉娅 / @feverZHONG**）。

## 六条关键实证结论

1. **来源分组优先于 `order`**：默认 `character_first`（`1`）下，卡内书整体先于独立书参与预算截断，`order` 仅在同组内降序比较。
2. **`selective` + `secondary_keys` 是强制门槛**：`selective: false` 时二级键整段被忽略；`selective: true` 时枚举为 `0=AND_ANY`、`1=NOT_ALL`、`2=NOT_ANY`、`3=AND_ALL`。
3. **卡内书摆设字段与独立书优势**：卡内嵌 `character_book` 转换时丢弃 `characterFilter`，且引擎不读取 book 级 `scan_depth` / `token_budget` / `recursive_scanning`。按角色或标签分流应使用独立 `.json` 世界书（在卡内 `data.extensions.world` 关联）。
4. **群聊 `characterFilter.names` 按当前发言成员生效**：SillyTavern 群聊在每轮成员生成前切换当前角色 ID，过滤按发言角色逐轮判断。
5. **预算截断与递归状态机**：累计 token 达到 `budget` 后，其后非 `ignoreBudget` 条目直接丢弃；全局 `world_info_recursive` 默认 `false`，开启后按 `INITIAL -> RECURSION -> MIN_ACTIVATIONS -> RECURSION` 状态机级联扫描已激活条目正文。
6. **扫描源默认包含名称前缀**：`world_info_include_names` 默认 `true`，以当前角色本体名作主键等价于隐性常驻。

## 配合 `liya-worldbook` 可选工具链使用

`tavernkit` 通过 `toolchain` 按需拉取 MIT 授权的 `liya-sillytavern-worldbook`（零强制 Python 依赖）：

```bash
tavernkit toolchain update liya-worldbook
tavernkit toolchain run liya-worldbook -- selftest
tavernkit toolchain run liya-worldbook -- check dist/demo/main/worldbook.main.json
tavernkit toolchain run liya-worldbook -- sim card.json "触发测试文本" --book dist/demo/main/worldbook.main.json
tavernkit toolchain run liya-worldbook -- keys dist/demo/main/worldbook.main.json
```

`tavernkit check` 的 `recursion_health` 与上述工具互补：前者排查多轮递归环、扇出爆炸、深链、死条目冲突与二级键误配；后者负责四道触发门单轮模拟、关键词撞车矩阵与 ST 上游版本差异检查。
