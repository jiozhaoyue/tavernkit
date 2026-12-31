# tavernkit Agent Governance

1. `crates/tavernkit-core` MUST remain pure (zero HTTP, zero DB, zero UI dependencies).
2. Zero work-specific hardcoding, personal paths, private repo identifiers, or secrets anywhere in `tavernkit` (all domains, schemas, media stacks, and forbidden terms are user-configurable via `workspace.yaml`, `project.yaml`, and `blueprint.yaml`).
3. `adapters/` MUST contain zero business logic (thin proxy / `HostBridge` iframe shell only).
4. `ui/` holds the single Vue 3 three-pane workbench served via `tavernkit serve --ui-dist ui/dist` (zero external CDN, bilingual `zh-CN`/`en-US`, fail-closed auth token held in memory only).
5. Never use `rclone bisync` or destructive cloud mounts; cloud mirrors always use one-way backup-dir archiving.
