# Four-Layer Relation Graph

`tavernkit graph` emits structured JSON designed for C4-style progressive zoom.

1. **L1 Ecosystem & Peripherals (`--scope workspace`)**: Workspace, compiler binary, immutable asset storage, derived output root, skill sources, Git remotes, and manual cloud archive remotes.
2. **L2 Monorepo Modules & Boundaries (`--scope workspace`)**:
   - `depends_on`: Unit dependency edges.
   - `blueprint_conforms`: Shared structural schema to unit slot maps.
   - `cross_node_import`: Cross-unit stack references (`@<node_id>:<layer>`).
   - `facet_of`: Asset directory to owning logical unit.
   - `isolation_boundary`: Rating firewall boundary (`sfw -> nsfw` blocked in red).
   - `repo_boundary`: Git submodule grouping boxes.
   - `knowledge_link`: Links to specs, docs, and read-only manuscripts.
3. **L3 Branch & Linear Timeline (`--scope project`)**: `extends`, `overrides`, `fork_at`, `merge_at`, `syncs_with`, and `mounts_orthogonal`.
4. **L4 Entities & Constraints (`--scope project`)**: Entity references, field provenance deltas, property cards, and static axiom warnings.

Unregistered directories surface explicitly as `unregistered` nodes during validation.
