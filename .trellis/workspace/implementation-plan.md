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
