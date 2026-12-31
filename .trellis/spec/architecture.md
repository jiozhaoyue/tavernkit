# tavernkit Core Architecture Specification

## 1. Crate Dependency DAG (Compile-Time Enforced)
```text
tavernkit-core  (pure: YAML/MD merge, LayerFilter, @node:layer, media layering, check gates, locks, triage, LIVE_BOOK, QUICK_NOTES, export-prompt, graph, dist, .code-workspace)
      ▲
tavernkit-store (workspace_fs full-repo CRUD + originals/locks/secrets guard + soft-delete + Git status, skills_sources multi-harness manager, SQLite/FTS5 index, manual-only one-way archiver)
      ▲
tavernkit-api   (axum REST /api/v1/* with fail-closed non-loopback auth, rate limit, CORS allowlist, OpenAPI 3.1, optional read-only datasets & static ui/dist)
      ▲
tavernkit-cli   (single binary: check, build, export-prompt, live-book, quick-notes, graph, index, skills, serve, archive, toolchain, lock, unlock, lock-check, triage, workspace)
```

## 2. Two-Class Media & Canon Layering
- **Class A — Same-Source Adaptation Layers**: One entity per story arc/unit:
  - `base.yaml`: Base canon (zero `{{user}}`, pure canon).
  - `layers/tv_s1.yaml`, `layers/tv_s2.yaml`: Only additions/changes/direction upgrades over base canon (paragraph-level natural prose overrides).
  - `layers/movie_recap.yaml`: Compilation movie adjustments.
- **Class B — Standalone Canon Tracks**: Original movies or spin-off works (parallel canon entities with their own `base.yaml`).
- **AU Main Overlay (`layers/au_main.yaml`) & Cross-Node Stacks (`@<node_id>:<layer>`)**: Stacks atop canon tracks and resolves sibling workspace nodes declared in `workspace.yaml` (e.g. `@shared_actor:base`).
- **Declarative Layer Filtering (`LayerFilter` & `export-prompt`)**: Supports `--only-layers` / `--exclude-layers` to export compact System Instruction Markdown + `manifest.json` with exact character/token estimates into isolated output directories.
- **Content Rating Physical Isolation**: Restricted overlay files and external modules only load in explicit opt-in branches; default check gate rejects any cross-boundary leak.

## 3. Full-Repo Access & Dual-Channel Human Interface
- **Full-Repo Safe Read/Write (`/api/v1/files/{tree,content,mkdir}`)**: Desktop and mobile clients can browse and edit allowed workspace files with atomic writes, SHA-256 optimistic locking, enforced `originals/` and `.tavernkit/locks.yaml` write protection, sensitive-file blocking, ancestor symlink escape checks, and non-destructive `.runtime/trash/` soft-delete.
- **`QUICK_NOTES.md`**: Auto-generated flat capture skeleton preserving all user-written notes.
- **`LIVE_BOOK.md`**: Merged continuous readable Markdown for a branch with HTML comment anchors `<!-- tavernkit:source=<rel_path> -->` that round-trip cleanly back to atomic YAML after path-traversal and lock validation.

## 4. Declarative Multi-Harness Skills Management (`tavernkit skills`)
- Reads `skills_sources` from `workspace.yaml` and manages `status`, `sync`, `verify`, and `update` across `codex_skills`, `claude_skills`, `opencode_skills`, `antigravity_plugin`, `dsh_bundle`, and generic `dir_copy` targets via both CLI and `/api/v1/skills/*`.

## 5. Manual-Only Non-Destructive Cloud Archiving & Optional Toolchains
- **Manual-Only Policy**: Cloud archiving to configured rclone remotes (`rclone copy --backup-dir <remote>_history/<ts>`) is strictly manual-only (zero background timers, zero `rclone bisync`).
- **Optional External Toolchains**: Core compilation, cards, presets, regex, `LIVE_BOOK.md`, `QUICK_NOTES.md`, `export-prompt`, and `graph.json` carry ZERO Node runtime dependency; `tavernkit toolchain update <name>` fetches unmodified upstream toolchains on demand into the local cache.
