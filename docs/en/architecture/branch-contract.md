# Branch Contract & Merge Operators: Line-by-Line Guide

Each branch is a plain YAML file under `branches/<name>.yaml`. Open it in VS Code or any mobile editor and diff every change cleanly in Git.

## Annotated Example

```yaml
description: Fork at t0, run a short side arc, rejoin main before t3
extends: main                  # Base branch to inherit from
fork_at: t0                    # [Reserved, TK-CORE-006 pending] Divergence point
merge_at: t3                   # [Reserved, TK-CORE-006 pending] Rejoin point
timeline_stage: stage_1        # [Reserved, TK-CORE-006 pending] Stage label
sync_anchors:                  # [Reserved, TK-CORE-006 pending] Ordering gates
  - sync-stage1-gate
stack:                         # Applied bottom to top; lower lines win on conflict
  - shared:base                # 1. Shared world base
  - base                       # 2. Local project base canon
  - layers/adaptation_a        # 3. Adaptation overlay (e.g. TV)
  - layers/main_au             # 4. Main AU overlay
  - branches/sample_rejoin     # 5. This branch's own deltas
```

> [!NOTE]
> Live fields in `BranchConfig` today: `description`, `extends`, `stack`, `exclude_entities`, `external_roots`. The timeline fields marked `TK-CORE-006` are reserved contract fields pending implementation.

## 4 Everyday Operations (Before → After)

### 1. Dictionaries (Maps): write only changed keys

Base (`base.yaml`):
```yaml
profile:
  name: Alex Lin
  role: Guitarist
  favorite_drink: Iced Americano
```
Overlay (`layers/tv_s1.yaml`):
```yaml
profile:
  favorite_drink: Hot Cocoa
```
Result: `name` and `role` remain intact; `favorite_drink` updates to `Hot Cocoa`.

### 2. Lists (Arrays): append by default, or use explicit operators

Base: `tags: [Shy, Practice Freak]`

| Goal | Overlay Syntax | Result |
| --- | --- | --- |
| Append (default) | `tags: [Loves Cocoa]` | `[Shy, Practice Freak, Loves Cocoa]` |
| Explicit append | `tags: { $append: [Loves Cocoa] }` | `[Shy, Practice Freak, Loves Cocoa]` |
| Replace entire list | `tags: { $replace: [Confident, Vocalist] }` | `[Confident, Vocalist]` |
| Remove specific items | `tags: { $remove: [Shy] }` | `[Practice Freak]` |

### 3. Remove an inherited key or disable an entry

```yaml
old_note: null
extra_scene: "$disable"
legacy_hook: { $disable: true }
```

### 4. Tracing where a final value came from

Compilation tracks source paths per field for inspector delta views. Standalone CLI branch diff (`tavernkit diff`, `TK-IO-04`) is currently `planned`; use `git diff` on source files today.

## Common Pitfalls

- **List items refusing to disappear**: omitting an item simply appends nothing; wrap removals with `{ $remove: [...] }` or `{ $replace: [...] }`.
- **Smart-keyboard YAML typos**: watch out for full-width colons or tabs; run `tavernkit check <project>` or rely on GitHub Actions to report exact line numbers.
