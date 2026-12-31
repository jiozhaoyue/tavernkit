# Branch & Timeline DAG

Modeling narrative settings as a directed acyclic graph lets teams maintain parallel tracks, short rejoin arcs, and shared canon layers using Git concepts.

| Git Concept | Worldbook Equivalent | Role |
| --- | --- | --- |
| `main` | Main canon + AU line | Shared base, highest adaptation layer, and main overlay |
| `feature/*` | Short rejoin arc | Forks at one clock node and merges permanently back into `main` |
| `release/*` | Parallel route | Forks at one clock node and carries sparse deltas independently |
| Tag / Milestone | Cross-track anchor (`sync-*`) | Fixes ordering constraints across parallel tracks |
| Submodule / Mixin | Orthogonal overlay | Mounts independently of the timeline under rating isolation |

## Visual Axes

- **Horizontal axis (linear clock)**: Monotonic progression (`t0 -> t1 -> t2 -> ... -> tn`).
- **Vertical axis (lanes)**: Base canon, main track, spin-off track, rejoin arcs, parallel routes, and isolated overlays.
- **Six typed edges**: `extends`, `overrides`, `fork_at`, `merge_at`, `syncs_with`, and `mounts_orthogonal`.
