# tavernkit Implementation Plan

- [x] Step 1: Initialize local Git repository at `<workspace-root>/tavernkit`
- [x] Step 2: Initialize `.trellis/` governance & write full architecture specs + implementation plan
- [ ] Step 3: Create `jiozhaoyue/tavernkit` on GitHub, sync initial commit via `gh api`, mirror docs to Drive
- [ ] Step 4: Implement Rust Workspace (`tavernkit-core`, `tavernkit-store`, `tavernkit-api`, `tavernkit-cli`, `adapters/st-server-plugin`) with unit tests & zero frontend code
- [ ] Step 5: Build release binary, install to `~/.local/bin/tavernkit`, verify `cargo test --workspace` green, push to GitHub via `gh api`
- [ ] Step 6: Migrate `workspace-repo` & `SampleWork` to `tavernkit` governance:
  - [ ] Strip `{{user}}` from all 20 SampleWork `base.yaml` + `_shared/multitrack_tokyo/base.yaml` -> lossless migrate to `layers/au_main.yaml`
  - [ ] Isolate `interaction_dynamics`, `opening_and_identity`, `protagonist_anchors` out of `canon_pure`
  - [ ] Refactor `entities/events/canon/` to Two-Class Media Layering (same-source manga+tv_s1 arcs + standalone `gaiden_kikuri`) and update `branches/`
  - [ ] Generate `LIVE_BOOK.md`, `QUICK_NOTES.md`, and full `dist/` matrix via `tavernkit` binary & pass `tavernkit check`
  - [ ] Initialize `workspace-repo` root private GitHub monorepo + Git Submodules + non-destructive one-way archive to `gd:` & `od:`

## Execution Status (2026-12-30)

- [x] **Step 1–3**: Local `tavernkit` git repo initialized, `.trellis/` specs written, GitHub `jiozhaoyue/tavernkit` pushed, Drive spec mirrored.
- [x] **Step 4**: Rust workspace (`tavernkit-core`, `tavernkit-store`, `tavernkit-api`, `tavernkit-cli`) + thin ST Server Plugin (`adapters/st-server-plugin/index.js`) + GitHub Actions CI green (`completed success`).
- [x] **Step 5**: `workspace-repo` & `SampleWork` migrated to `tavernkit` governance:
  - Staging (`human_notes/`) cleaned to 4 SampleWork + 1 MNP pure literary passages.
  - Pure-canon `base.yaml` zero-`{{user}}` enforced across all 50 SampleWork entities & `_shared/multitrack_tokyo` (`tavernkit check`: `errors=0 warnings=0`, `canon_manga`/`canon_movie` `worldbook.json` `{{user}}_count=0`).
  - Two-Class Media Layering materialized (`arc_s1_e01..e12` + `arc_manga_vol_01..07` + standalone `standalone_gaiden_kikuri`, `branches/{canon_manga,canon_tv,canon_movie,canon_pure,main,...}.yaml`).
  - `QUICK_NOTES.md`, `LIVE_BOOK.md`, `dist/SampleWork/{main,canon_movie,canon_manga}/`, and SQLite FTS5 index generated and verified.
  - `SampleWork` (`jiozhaoyue/SampleWork_the_rock`) & `IsolatedModule` (`jiozhaoyue/MNP`) committed and pushed via `gh api`.
  - Fixed `tavernkit archive` `--backup-dir` overlap bug (`<remote>_history/<ts>`) and ran non-destructive one-way archives to GD & OD.
- [ ] **Remaining Gate**: Register `<storage-root>/workspace-repo` in host `[[maintained_repos]]` (`ENG-REPO-03`) to initialize the root private GitHub monorepo (`jiozhaoyue/workspace-repo`) with the 4 submodules.
- [ ] **Phase 2 (Separate Grill)**: Frontend 5-in-1 UI framework selection & implementation (`ui/` remains `README.md` only in Phase 1).
