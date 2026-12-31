# Multi-Root Editor Workspaces

Generate focused `.code-workspace` files per logical unit so desktop and mobile web-IDE sessions stay identical in scope.

```bash
tavernkit workspace emit-editor --workspace <root> --all
```

Output files live under `.runtime/workspaces/<unit_id>.code-workspace` (ignored by Git) and aggregate:

1. `[Main]` Primary lorebook unit.
2. `[Facet]` Unit slices (`character_card`, `regex`, `scripts`).
3. `[Dep]` Upstream dependencies declared via `depends_on` or `@node:layer` (restricted dependencies display `[Dep:NSFW-Isolated]`).
4. Read-only guards via `files.readonlyInclude` for `**/originals/**` and `**/.tavernkit/locks.yaml`.

## Desktop & Mobile Parity

Run VS Code Server (`code serve-web`) or Tunnel (`code tunnel`) behind authenticated HTTPS/SSH so phones and tablets open the exact same `.code-workspace` layout, integrated terminal, and Git diff workflow as desktop workstations.
