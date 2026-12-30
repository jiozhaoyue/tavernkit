# tavernkit Core Architecture Specification

## 1. Crate Dependency DAG (Compile-Time Enforced)
```text
tavernkit-core  (pure: YAML/MD merge, media layering, check gates, LIVE_BOOK, QUICK_NOTES, graph, dist)
      ▲
tavernkit-store (Git wrapper, SQLite/FTS5 rebuildable index, GD/OD append-only one-way archiver)
      ▲
tavernkit-api   (axum REST /api/v1/*, OpenAPI schema export, SSE file-change stream)
      ▲
tavernkit-cli   (single binary: check, build, live-book, quick-notes, graph, serve, sync, toolchain)
```

## 2. Two-Class Media & Canon Layering
- **Class A — Same-Source Adaptation Layers**: One entity per story arc/unit:
  - `base.yaml`: Manga canon (zero `{{user}}`, pure canon).
  - `layers/tv_s1.yaml`, `layers/tv_s2.yaml`: Only additions/changes/direction upgrades over manga (paragraph-level natural prose overrides, zero glue-patch fragments).
  - `layers/movie_recap.yaml`: Compilation movie adjustments.
- **Class B — Standalone Canon Tracks**: Original movies or spin-off works (parallel canon entities with their own `base.yaml`), never forced onto manga arc entities.
- **AU Main Overlay (`layers/au_main.yaml`)**: Stacks atop `canon_movie` (highest canon adaptation + all parallel canon tracks).
- **SFW / NSFW Physical Isolation**: `nsfw.yaml` and external NSFW modules only load in explicit NSFW branches; SFW check gate rejects any NSFW leak.

## 3. Dual-Channel Human Interface
- **`QUICK_NOTES.md`**: Auto-generated from real directory + entity inventory. Top fixed sections: `随手丢（待自动分拣）` and `架构与叠层调整` (`目录嵌套` / `Lorebook叠层与分支` / `跨作品蓝图` / `工具链与同步`), followed by flat fine-grained headings for every entity. Refreshing preserves all user-written notes. Mobile devices edit ONLY `QUICK_NOTES.md`.
- **`LIVE_BOOK.md`**: Merged continuous readable Markdown for a branch with HTML comment anchors `<!-- tavernkit:entity=<domain>/<id> layer=<layer> -->`. Editing on desktop and running `tavernkit live-book apply` diffs and writes back cleanly to atomic YAML, gated by `tavernkit check`.

## 4. Managed Optional Toolchains (StageDog)
- Worldbooks, cards, presets, regex, `LIVE_BOOK.md`, `QUICK_NOTES.md`, and `graph.json` have ZERO Node/StageDog dependency.
- Projects with TS/Vue UI scripts optionally declare `toolchains.stagedog.enabled: true` in `project.yaml`. `tavernkit toolchain` fetches unmodified upstream `StageDog/tavern_helper_template` into `~/.cache/tavernkit/toolchains/stagedog/` and invokes it without maintaining any fork.
