# REST API Security

`tavernkit serve` applies fail-closed defaults for workspace integrity and network safety.

- **Non-loopback auth**: Binding any non-loopback address requires `--token` or `TAVERNKIT_API_TOKEN`; startup refuses unauthenticated external binds.
- **Constant-time check & rate limiting**: Tokens compare via SHA-256 digests with `subtle::ConstantTimeEq`. Five consecutive failures from one IP within 60 seconds trigger HTTP `429` with `Retry-After: 60`.
- **Explicit CORS allowlist**: Cross-origin access stays disabled unless exact origins pass `--cors-origin` or `TAVERNKIT_CORS_ORIGINS`. Wildcard `*` entries are ignored.
- **Read-only mode**: `--read-only` rejects mutating `POST`/`PUT`/`DELETE`/`PATCH` requests with HTTP `403`.
- **Path & symlink protection**: All workspace writes, `build --out`, `export-prompt --out-dir`, and `LIVE_BOOK` targets enforce relative paths, ancestor canonicalization, sensitive-file blocking (`.env*`, `*.key`, `*.pem`, `.npmrc`, `credentials*`, `.git`), `originals/` read-only protection, and active lock checks.
- **Archive remote allowlist**: `POST /api/v1/archive` accepts only shorthand keys declared in `workspace.yaml` under `archive_remotes`.
- **Untrusted datasets**: `--datasets-dir` exposes strictly read-only JSON endpoints (`/api/v1/datasets{,/:name}`) tagged with `X-Content-Source: untrusted-dataset` and capped at 16 MiB.
