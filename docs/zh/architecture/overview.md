# Crate 依赖与纯净边界

工作区在编译期强制隔离纯编译逻辑、文件系统/存储层、HTTP 服务层与 CLI 可执行入口。

```text
tavernkit-core   (纯逻辑：合并、叠层、检查、锁、分拣、图谱、编译、提示词导出、.code-workspace)
      ▲
tavernkit-store  (workspace_fs 安全读写、SQLite FTS5、skills_sources、手动单向归档)
      ▲
tavernkit-api    (axum REST /api/v1/*、鉴权、限流、CORS 白名单、数据集只读接口、可选静态 ui/dist)
      ▲
tavernkit-cli    (单一二进制，汇聚全部子命令)
```

## 边界约束

- `tavernkit-core` 零 HTTP、零数据库、零异步运行时、零 UI 依赖（由 CI 门禁强制阻断）。
- `adapters/` 仅保留薄代理或 `HostBridge` iframe 壳，零重复业务逻辑。
- 可选上游外部工具链按需拉取至用户本地缓存目录。
