# tavernkit Core Architecture Specification

## 1. Crate Dependency DAG (Compile-Time Enforced)
```text
tavernkit-core  (pure: YAML/MD merge, LayerFilter, @node:layer, media layering, check gates, LIVE_BOOK, QUICK_NOTES, export-prompt, graph, dist)
      ▲
tavernkit-store (workspace_fs full-repo CRUD + originals/ guard + soft-delete + Git status, skills_sources multi-harness manager, SQLite/FTS5 index, manual-only GD/OD one-way archiver)
      ▲
tavernkit-api   (axum REST /api/v1/* with optional Bearer token auth, OpenAPI 3.1 schema)
      ▲
tavernkit-cli   (single binary: check, build, export-prompt, live-book, quick-notes, graph, index, skills, serve, archive, toolchain)
```

## 2. Two-Class Media & Canon Layering
- **Class A — Same-Source Adaptation Layers**: One entity per story arc/unit:
  - `base.yaml`: Manga canon (zero `{{user}}`, pure canon).
  - `layers/tv_s1.yaml`, `layers/tv_s2.yaml`: Only additions/changes/direction upgrades over manga (paragraph-level natural prose overrides, zero glue-patch fragments).
  - `layers/movie_recap.yaml`: Compilation movie adjustments.
- **Class B — Standalone Canon Tracks**: Original movies or spin-off works (parallel canon entities with their own `base.yaml`).
- **AU Main Overlay (`layers/au_main.yaml`) & Cross-Node Stacks (`@<node_id>:<layer>`)**: Stacks atop canon tracks and resolves sibling workspace nodes declared in `workspace.yaml` (e.g. `@shared_actor:base`).
- **Declarative Layer Filtering (`LayerFilter` & `export-prompt`)**: Supports `--only-layers` / `--exclude-layers` to export compact System Instruction Markdown (e.g. full AU main excluding canon facts) + `manifest.json` with exact character/token estimates into isolated derived directories and Drive `Exports/AIStudio/`.
- **SFW / NSFW Physical Isolation**: `nsfw.yaml` and external NSFW modules only load in explicit NSFW branches; SFW check gate rejects any NSFW leak.

## 3. Full-Repo Access & Dual-Channel Human Interface
- **Full-Repo Safe Read/Write (`/api/v1/files/{tree,content,mkdir}`)**: Desktop and mobile clients can browse and edit the entire workspace with atomic writes, SHA-256 optimistic locking, enforced `originals/` read-only 403 protection, and non-destructive `.runtime/trash/` soft-delete.
- **`QUICK_NOTES.md`**: Auto-generated flat capture skeleton preserving all user-written notes.
- **`LIVE_BOOK.md`**: Merged continuous readable Markdown for a branch with HTML comment anchors `<!-- tavernkit:entity=<domain>/<id> layer=<layer> -->` that round-trip cleanly back to atomic YAML.

## 4. Declarative Multi-Harness Skills Management (`tavernkit skills`)
- Reads `skills_sources` from `workspace.yaml` (e.g. `SkillPack`) and manages `status`, `sync`, `verify`, and `update` across `codex_skills`, `claude_skills`, `opencode_skills`, `antigravity_plugin`, `dsh_bundle`, and generic `dir_copy` targets via both CLI and `/api/v1/skills/*`.

## 5. Manual-Only Non-Destructive Cloud Archiving & Optional Toolchains
- **Manual-Only Policy**: Cloud archiving to GD/OD (`rclone copy --backup-dir <remote>_history/<ts>`) is strictly manual-only (zero systemd timers, zero `rclone bisync`).
- **StageDog Optional Toolchain**: Worldbooks, cards, presets, regex, `LIVE_BOOK.md`, `QUICK_NOTES.md`, `export-prompt`, and `graph.json` have ZERO Node/StageDog dependency; `tavernkit toolchain update stagedog` fetches unmodified upstream on demand into `~/.cache/tavernkit/toolchains/stagedog/`.
