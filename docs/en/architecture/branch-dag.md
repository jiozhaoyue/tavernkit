# Branches & Timeline: Git-Style Mainline, Side Arcs, and Parallel IF Lines

Long worldbooks run into two classic fears: adding a side arc might break later chapters, and experimenting with an alternate IF timeline might overwrite your main canon.

`tavernkit` reuses the Git mental model on a forward-moving timeline (`t0 -> t1 -> t2 -> t3`).

```text
main:      t0(Intro) ──► t1(First Meet) ──► t2(First Show) ──► t3(Official Band)
               │                                │
               └─ fork_at: t0 ──► [Side Arc A] ── merge_at: t3 ──┘
                                                │
                                                └─ fork_at: t2 ──► [IF Line: No Breakup] (independent)
```

## Git Analogy at a Glance

| Git Concept | Worldbook Equivalent | When to Use |
| --- | --- | --- |
| `main` | Canon mainline + main AU overlay | Default day-to-day timeline. |
| `feature/*` | Short-lived rejoin side arc | Fork at `t0`, fill a gap, permanently merge back at `t3`. |
| `release/*` | Long-lived parallel / IF line | Fork at a milestone and maintain sparse deltas independently. |
| Tag / Milestone | Sync anchor `sync-*` | Lock causal ordering between parallel story tracks. |
| Submodule / Mixin | Orthogonal module mount | Timeline-independent rule packs guarded by rating boundaries. |

## Axes & 6 Edge Labels

- **Horizontal axis (time)**: moves strictly forward (`t0 -> t1 -> t2 -> ...`).
- **Vertical lanes (tracks)**: base canon, main, spin-off, rejoin branch, parallel line, orthogonal mount.
- **6 edge types**: `extends`, `overrides`, `fork_at`, `merge_at`, `syncs_with`, `mounts_orthogonal`.

## Current Status

> [!NOTE]
> - **Verified today**: `description`, `extends`, `stack`, `exclude_entities`, and `external_roots` inside `branches/<name>.yaml`.
> - **Schema drift (`drift`)**: `fork_at`, `merge_at`, `timeline_stage`, and `sync_anchors` are documented contract fields pending `BranchConfig` (`TK-CORE-006`) and automatic `stages/`/`branches/` discovery (`TK-CORE-005`), which unblock timeline edges (`TK-GRAPH-002`).

## Editing from a Phone

Create or edit a plain YAML file such as `branches/if_no_breakup.yaml` in any mobile text editor following [Branch Contract & Operators](./branch-contract.md), then commit and push via Git.
