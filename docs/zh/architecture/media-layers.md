# 两类媒介与正史叠层

媒介来源按单向链路从最早正史层向后续派生层逐级叠加。

## A 类：同源改编层

单个实体目录内包含纯净基底与稀疏改编叠层：

- `base.yaml`：基础正史层（零 `{{user}}` 引用）。
- `layers/tv_s1.yaml`、`layers/tv_s2.yaml`：相对基底的增量内容与演出升级。
- `layers/movie_recap.yaml`：剧场版总集篇局部调整。

## B 类：独立正史轨道

原创电影或外传作品以平行正史实体形式存放，各自维护独立 `base.yaml`。

## 覆写层与导出筛选

- `layers/au_main.yaml`：主线 AU 覆写层，叠在最高正史层之上。
- `@<node_id>:<layer>`：经 `workspace.yaml` 解析的跨节点叠层引用。
- `tavernkit export-prompt --only-layers ... --exclude-layers ...`：输出精简 System Instruction Markdown 与含字符/Token 估算的 `manifest.json`。
