# tavernkit Implementation Plan

- [x] Step 1: Initialize local Git repository at `<workspace-root>/tavernkit`
- [x] Step 2: Initialize `.trellis/` governance & write full architecture specs + implementation plan
- [x] Step 3: Create `jiozhaoyue/tavernkit` on GitHub, sync commits via `gh api`, mirror docs to Drive
- [x] Step 4: Implement Rust Workspace (`tavernkit-core`, `tavernkit-store`, `tavernkit-api`, `tavernkit-cli`, `adapters/st-server-plugin`) with unit tests & zero frontend code
- [x] Step 5: Build release binary, verify `cargo test --workspace` green, push to GitHub via `gh api`
- [x] Step 6: Migrate `workspace-repo` & `SampleWork` to `tavernkit` governance (pure-canon zero-`{{user}}`, Two-Class Media Layering, `QUICK_NOTES.md`/`LIVE_BOOK.md`/`dist/`, private Monorepo + 4 submodules, manual-only non-destructive GD/OD archive — zero backup timers)
- [x] Step 7: Complete `tavernkit` REST backend (`/api/v1/*`, full-repo CRUD with `originals/` guard & `.runtime/trash/` soft-delete, Bearer token auth, Git status, manual archive) + `SkillPack` multi-harness `skills` manager (`tavernkit skills status|sync|verify|update` & `/api/v1/skills/*`)
- [x] Step 8: Add `LayerFilter` (`--only-layers` / `--exclude-layers`), `@<node_id>:<layer>` stack resolution, `tavernkit export-prompt` & `POST /api/v1/projects/{project}/export-prompt`, and `workspace-repo` manual `just export-aistudio` workflow (isolated `<derived-root>/prompt-exports/` + `gd:workspace-repo/Exports/AIStudio/`)

## Execution Status (2026-12-30)

- [x] **Steps 1–6**: All verified and pushed (`jiozhaoyue/workspace-repo` root monorepo + 4 submodules, `SampleWork` `entities=50 branches=11 errors=0 warnings=0`, all systemd backup timers permanently removed / manual-only policy enforced).
- [x] **Step 7 (`tavernkit@4819125dd4`, CI `52775671162` `GATE_PASS`)**: Full `axum` REST backend + `workspace_fs.rs` + `skills.rs` (`SkillPack @ fa4a37c` 5/5 PASS across 24/24 `zh-CN` & DSH `v3.3.2`).
- [x] **Step 8 (`tavernkit@bbcfae0d00`, CI `52783028861` `GATE_PASS`, `workspace-repo@56ae69eec5`)**: `LayerFilter` + `@shared_actor:base` resolution + `export-prompt` verified live on `SampleWork` (`main-shared_actor`, excluding `base,layers/tv_s1,layers/movie_recap` -> 29 entities, 42,630 chars, ~23,149 tokens) and uploaded to `gd:workspace-repo/Exports/AIStudio/SampleWork/`.
- [ ] **Phase 2 (Separate Grill)**: Frontend 5-in-1 UI framework selection & implementation (`ui/` remains `README.md` only in Phase 1).
