# CSS 主题包编写规范（用户高度自定义指南）

`tavernkit` 的默认深色模式（`Warm Charcoal Dark`）与浅色模式（`Calm Paper Light`）直接通过标准 CSS 主题包槽位加载。任何创作者都可以导出官方模板、修改颜色与圆角、导入本地 `.css` 文件、实时预览并一键恢复默认。

## 1. 适用范围分层

- **轻量子项目 / 小卡片**：默认只需深色、浅色切换，无需堆砌复杂主题导入器。
- **中大型工作台与全端同构项目（含 `tavernkit` 自身）**：默认开放完整 CSS 主题包槽位，官方提供内置深/浅色基准包，同时允许用户自由撰写、导入、导出、预览与重置主题包。

## 2. 最小可用主题包示例

```css
:root.dark,
.dark,
[data-tk-theme='dark'] {
  --tk-bg: oklch(0.17 0.015 255);
  --tk-surface: oklch(0.21 0.015 255);
  --tk-surface-raised: oklch(0.24 0.015 255);
  --tk-border: oklch(1 0 0 / 12%);
  --tk-text: oklch(0.95 0.005 255);
  --tk-text-muted: oklch(0.75 0.01 255);
  --tk-accent: oklch(0.66 0.16 250);
  --tk-accent-soft: oklch(0.29 0.03 255);
  --tk-success: oklch(0.73 0.16 152);
  --tk-warning: oklch(0.79 0.15 78);
  --tk-danger: oklch(0.69 0.185 24);
  --tk-radius-card: 0.625rem;
}
```

> 编写 `--tk-*` 语义别名时，运行时会自动桥接到对应的 shadcn/ui Token（例如 `--tk-bg` 自动映射到 `--background`），也可以直接覆写 `--background`、`--card`、`--sidebar`、`--primary` 等底层变量以精细控制局部表面。

## 3. 公开语义变量清单

| 语义别名 (`--tk-*`) | 对应底层变量 | 作用范围 |
| --- | --- | --- |
| `--tk-bg` | `--background` | 主画布与页面背景 |
| `--tk-surface` | `--card` | 卡片、表格与面板表面 |
| `--tk-surface-raised` | `--popover` | 弹层、菜单与悬浮面板 |
| `--tk-border` | `--border` | 分割线与控件描边 |
| `--tk-text` | `--foreground` | 主正文与标题文字 |
| `--tk-text-muted` | `--muted-foreground` | 次级说明与辅助文字 |
| `--tk-accent` | `--sidebar-primary` | 主强调色与焦点指示 |
| `--tk-accent-soft` | `--accent` | 悬停与选中态柔和底色 |
| `--tk-success` | `--ok` | 通过 / 干净 / 正常状态 |
| `--tk-warning` | `--warn` | 告警 / 待处理 / 脏态 |
| `--tk-danger` | `--destructive` | 错误 / 危险 / 不可逆操作 |
| `--tk-radius-card` | `--radius` | 全局卡片与按钮基础圆角 |

## 4. 允许的选择器与安全清洗边界

为了保证离线零外部 CDN 与多宿主嵌入（WebUI、SillyTavern 扩展、油猴脚本、浏览器扩展、桌面端）的安全性，主题包加载器在注入 `<style id="tk-theme-pack">` 前会执行确定性清洗：

1. **允许的选择器**：`:root`、`:root.dark`、`:root.light`、`.dark`、`.light`、`[data-tk-theme='dark'|'light'|'custom']`。
2. **仅放行自定义属性**：只保留 `--*` CSS 变量声明，防止第三方主题包隐藏关键按钮或破坏布局流。
3. **强制拦截危险内容**：自动剥离 `@import`、所有 `url(...)`、`expression(...)`、`javascript:`、`vbscript:`、`behavior:`、`-moz-binding:` 以及 `<style>`/`</style>` 标签。
4. **体积上限**：单个自定义主题包不超过 `64 KiB`。

## 5. 操作与分发流程

1. 打开工作台 **连接与设置** → **CSS 主题包**；
2. 点击 **导出默认深色模板** 获取官方基准 `.css` 文件；
3. 按需修改颜色（推荐使用 `oklch(...)` 保持明度对比度一致）与圆角；
4. 点击 **导入 .css 文件** 或直接粘贴到文本框，先点 **实时预览** 确认效果；
5. 满意后点击 **应用并保存**（自动持久化至浏览器存储）；随时可点 **恢复默认深色** 一键还原。

## 6. 多宿主共用同一套主题契约

所有挂载 `ui/dist` 的宿主（独立 WebUI、SillyTavern 前端扩展、后续的油猴脚本 / 浏览器扩展 / 酒馆助手脚本 / Tauri / VS Code 扩展）共用同一份 `theme-pack.ts` 与 `<style id="tk-theme-pack">` 槽位。只要宿主同步 `HostContext.theme`（`'dark' | 'light'`），即可在不同端保持一致的自定义视觉体验。
