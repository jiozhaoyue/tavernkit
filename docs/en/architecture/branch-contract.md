# Branch Contract & Merge Operators

Each branch configuration lives under `branches/<name>.yaml`.

```yaml
description: Forks at t0, covers a local arc, merges before t3
extends: main
fork_at: t0
merge_at: t3
timeline_stage: stage_1
sync_anchors:
  - sync-stage1-gate
stack:
  - shared:base
  - base
  - layers/adaptation_a
  - layers/main_au
  - branches/sample_rejoin
```

## Merge Semantics

- **Mappings**: Recursively deep-merged from lowest layer to highest layer.
- **Lists**: Default append, with explicit operators:
  - `$replace`: Replace the full list from lower layers.
  - `$remove`: Remove matching items.
  - `$append`: Append items explicitly.
- **Deletion / Disable**: `null`, `"$disable"`, or `{ "$disable": true }` removes an inherited key or entry.
- **Provenance**: Each resolved entity tracks its contributing source file paths to support field-level inspection.
