# tavernkit

Git-native layered worldbook compiler, governance engine, skill distributor, and cross-platform REST backend for tavern RP creative assets.

## Architecture Highlights
- **Monorepo + Submodule Governance**: Top-level asset domains (`Lorebooks/`, `Characters/`, `Presets/`, `Regex/`, `Scripts/`) mirrored by project with fine-grained submodule versioning.
- **Two-Class Media Layering**:
  - Same-source adaptations stack as layers (`base[manga] -> layers/tv_s1 -> layers/tv_s2 -> layers/movie_recap`).
  - Standalone canon spin-offs / original movies live as parallel canon tracks.
  - Main AU overlays (`layers/au_main`) stack cleanly atop the highest canon tier.
- **Full-Repo Read/Write & Dual-Channel Human I/O**:
  - Safe workspace file API (`/api/v1/files/{tree,content,mkdir}`): atomic writes, SHA-256 optimistic locking, `originals/` read-only protection, and non-destructive `.runtime/trash/` soft-delete.
  - `QUICK_NOTES.md`: Auto-generated flat fine-grained capture skeleton.
  - `LIVE_BOOK.md`: Continuous readable & editable branch book with hidden entity/layer anchors that round-trip cleanly back into atomic YAML.
- **Declarative Multi-Harness Skills Management (`tavernkit skills`)**:
  - Driven by `skills_sources` in `workspace.yaml` (e.g. `SkillPack`), supporting `status`, `sync`, `verify`, and `update` across `codex_skills`, `claude_skills`, `opencode_skills`, `antigravity_plugin`, `dsh_bundle`, and generic `dir_copy` targets via both CLI and REST API (`/api/v1/skills/*`).
- **Isomorphic 2-Body Design**:
  - 1 Rust backend (`tavernkit-core` + `tavernkit-store` + `tavernkit-api` + `tavernkit-cli`, with optional Bearer token auth via `--token` / `TAVERNKIT_API_TOKEN`) shared by standalone/LAN deployment and the thin SillyTavern server plugin proxy.
  - 1 Frontend body (Phase 2, after dedicated framework Grill) mounted identically across 5 hosts via `iframe` + 4-message `HostBridge`.
- **Manual-Only Non-Destructive Archiving**: Git private repo as the sole bidirectional bus; Google Drive & OneDrive receive manual-only one-way `rclone copy --backup-dir` mirrors (no timers, no `rclone bisync`).
