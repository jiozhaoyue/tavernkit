# tavernkit Repository Handoff

> Last updated: 2026-12-31
> Repository: Public standalone Rust workspace (`tavernkit`)
> Core specs: `.trellis/spec/{architecture.md,isomorphic-adapters.md,ci-dist-matrix.md,capabilities.md}` & `.trellis/workspace/implementation-plan.md`

## 1. Positioning & Hard Boundaries

- **Standalone Rust governance toolchain**: Zero legacy fork baggage, zero Python runtime required in core crates.
- **2-in-1 isomorphic backend**: `tavernkit serve` (standalone / LAN / container / cloud) and `adapters/st-server-plugin/index.js` (thin proxy plugin) share the single Rust `axum` REST backend.
- **Pure core crate**: `crates/tavernkit-core` holds zero HTTP, database, or UI dependencies.
- **Domain-neutral public repository**: Zero hard-coded project names, personal filesystem paths, private repository references, or domain-restricted content anywhere in source, tests, docs, or CI configs.
- **Optional external toolchains**: `tavernkit toolchain update <name>` fetches unmodified upstream toolchains on demand into the user cache directory.

## 2. Current Verified Capabilities

- **Workspace Crates**:
  - `tavernkit-core`: YAML deep merge, `$replace`/`$remove`/`$append`/`$disable` operators, two-class media layering, pure-canon zero-`{{user}}` check gate, fine-grained dual-anchor locks (`TK-LOCK-001`), media note triage (`TK-IO-005`), multi-root `.code-workspace` emitter (`TK-OPS-002`), `QUICK_NOTES.md`, `LIVE_BOOK.md` anchor export/apply, `export-prompt` layer filtering, `dist/` matrix compiler, `graph.json`.
  - `tavernkit-store`:
    - `sqlite.rs`: SQLite FTS5 full-text index with safe query escaping.
    - `sync.rs`: Manual one-way non-destructive archive mirror (`rclone copy --backup-dir <remote>_history/<ts>`).
    - `skills.rs`: Declarative `skills_sources` distributor across multiple agent harness targets (`status`/`sync`/`verify`/`update`).
    - `workspace_fs.rs`: Full-repo safe CRUD (SHA-256 optimistic lock, atomic writes, `originals/` & `.tavernkit/locks.yaml` write protection, sensitive-file denylist, ancestor symlink escape prevention, `.runtime/trash/` soft-delete, Git root + submodule status).
  - `tavernkit-api`: `axum` REST backend (`/api/v1/*`, fail-closed auth on non-loopback bind, constant-time token compare, per-IP failure rate limiting, explicit CORS allowlist, safe output path validation, registered archive remote allowlist, read-only datasets endpoint, project locks view, optional static `ui/dist` hosting).
  - `tavernkit-cli`: `check` / `build` / `export-prompt` / `live-book` / `quick-notes` / `graph` / `index` / `skills` / `serve` / `archive` / `toolchain` / `lock` / `unlock` / `lock-check` / `triage` / `workspace`.

## 3. Next Phase Focus

1. Bilingual atomic Markdown documentation site (`docs/{en,zh}/`) built with VitePress and published via GitHub Pages (strictly public, domain-neutral content).
2. `tavernkit/ui/` high-density three-pane workbench (Vue 3 + Vite + Pinia + Tailwind + Reka UI + TanStack Table + Zod + Vue Flow lazy-loaded) wired to the real `/api/v1/*` backend with explicit state machines and multi-viewport visual verification.
