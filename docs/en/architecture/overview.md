# Crate DAG & Core Boundary

Compile-time crate boundaries enforce strict separation between pure compilation logic, filesystem/storage operations, HTTP serving, and the CLI binary.

```text
tavernkit-core   (pure merge, layering, check, locks, triage, graph, build, export-prompt, .code-workspace)
      ▲
tavernkit-store  (workspace_fs safe CRUD, SQLite FTS5, skills_sources, manual one-way archive)
      ▲
tavernkit-api    (axum REST /api/v1/*, auth, rate limit, CORS allowlist, datasets, optional ui/dist)
      ▲
tavernkit-cli    (single binary exposing all subcommands)
```

## Boundary Rules

- `tavernkit-core` carries zero HTTP, database, async runtime, or UI dependencies (checked in CI).
- `adapters/` holds thin proxy or `HostBridge` iframe shells with zero duplicated business logic.
- Optional upstream toolchains install on demand into the local user cache directory.
