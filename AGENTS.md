# tavernkit Agent Governance

1. `crates/tavernkit-core` MUST remain pure (zero HTTP, zero DB, zero UI dependencies).
2. Zero work-specific hardcoding anywhere in `tavernkit` (all domains, schemas, media stacks, and forbidden terms are user-configurable via `workspace.yaml`, `project.yaml`, and `blueprint.yaml`).
3. `adapters/` MUST contain zero business logic (thin proxy / `HostBridge` iframe shell only).
4. `ui/` stays empty in Phase 1 until the dedicated Frontend Framework Grill completes.
5. Never use `rclone bisync` or destructive cloud mounts; cloud mirrors always use one-way backup-dir archiving.
