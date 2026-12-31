# tavernkit

Git-native layered worldbook compiler, governance engine, skill distributor, and cross-platform REST backend for structured creative assets.

Documentation: [English](./docs/en/index.md) | [简体中文](./docs/zh/index.md)

## Architecture Highlights
- **Monorepo + Submodule Governance**: Top-level asset domains (`Lorebooks/`, `Characters/`, `Presets/`, `Regex/`, `Scripts/`) mirrored by project with fine-grained submodule versioning.
- **Two-Class Media Layering**:
  - Same-source adaptations stack as layers (`base[manga] -> layers/tv_s1 -> layers/tv_s2 -> layers/movie_recap`).
  - Standalone canon spin-offs / original movies live as parallel canon tracks.
  - Main AU overlays (`layers/au_main`) stack cleanly atop the highest canon tier.
- **Full-Repo Read/Write & Dual-Channel Human I/O**:
  - Safe workspace file API (`/api/v1/files/{tree,content,mkdir}`): atomic writes, SHA-256 optimistic locking, `originals/` & `.tavernkit/locks.yaml` write protection, sensitive-file blocking, ancestor symlink escape checks, active lock guards, and non-destructive `.runtime/trash/` soft-delete.
  - `QUICK_NOTES.md`: Auto-generated flat fine-grained capture skeleton.
  - `LIVE_BOOK.md`: Continuous readable & editable branch book with HTML source anchors that round-trip cleanly back into atomic YAML.
- **Declarative Multi-Harness Skills Management (`tavernkit skills`)**:
  - Driven by `skills_sources` in `workspace.yaml`, supporting `status`, `sync`, `verify`, and `update` across `codex_skills`, `claude_skills`, `opencode_skills`, `antigravity_plugin`, `dsh_bundle`, and generic `dir_copy` targets via both CLI and REST API (`/api/v1/skills/*`).
- **Fail-Closed Security & Isomorphic 2-Body Design**:
  - 1 Rust backend (`tavernkit-core` + `tavernkit-store` + `tavernkit-api` + `tavernkit-cli`) requiring `--token` / `TAVERNKIT_API_TOKEN` on non-loopback binds, constant-time token comparison, per-IP rate limiting, explicit CORS allowlist, read-only JSON dataset endpoints, and optional static `ui/dist` hosting.
  - 1 Vue 3 frontend mounted identically across standalone WebUI and `iframe` `HostBridge` hosts.
- **Manual-Only Non-Destructive Archiving**: Git private repo as the sole bidirectional bus; configured rclone remotes receive manual-only one-way `rclone copy --backup-dir` mirrors (zero timers, zero `rclone bisync`).
