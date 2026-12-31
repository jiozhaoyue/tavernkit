# REST API 安全边界

`tavernkit serve` 对工作区完整性与网络安全采用默认闭环拒绝（fail-closed）策略。

- **非回环强制鉴权**：绑定任何非 loopback 地址时必须提供 `--token` 或 `TAVERNKIT_API_TOKEN`；未配令牌直接拒绝启动。
- **恒定时间校验与失败限流**：令牌经 SHA-256 摘要后使用 `subtle::ConstantTimeEq` 比较；单 IP 在 60 秒内连续失败 5 次返回 HTTP `429` 与 `Retry-After: 60`。
- **显式 CORS 白名单**：默认拒绝跨域；仅放行 `--cors-origin` 或 `TAVERNKIT_CORS_ORIGINS` 精确配置的来源，自动忽略通配符 `*`。
- **只读模式**：`--read-only` 拦截全部 `POST`/`PUT`/`DELETE`/`PATCH` 写操作并返回 HTTP `403`。
- **路径与软链防护**：工作区读写、`build --out`、`export-prompt --out-dir` 与 `LIVE_BOOK` 写回均校验相对路径、祖先目录 `canonicalize`、敏感文件黑名单（`.env*`、`*.key`、`*.pem`、`.npmrc`、`credentials*`、`.git`）、`originals/` 只读与活跃锁。
- **归档远端白名单**：`POST /api/v1/archive` 仅接受 `workspace.yaml` 中 `archive_remotes` 已登记的简写键。
- **不可信数据集接口**：`--datasets-dir` 暴露严格只读 JSON 端点（`/api/v1/datasets{,/:name}`），携带 `X-Content-Source: untrusted-dataset` 响应头并限制 16 MiB 上限。
