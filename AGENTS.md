# tavernkit Agent Governance

1. `crates/tavernkit-core` MUST remain pure (zero HTTP, zero DB, zero UI dependencies).
2. Zero work-specific hardcoding, personal paths, private repo identifiers, or secrets anywhere in `tavernkit` (all domains, schemas, media stacks, and forbidden terms are user-configurable via `workspace.yaml`, `project.yaml`, and `blueprint.yaml`).
3. `adapters/` MUST contain zero business logic (thin proxy / `HostBridge` iframe shell only).
4. `ui/` stays empty until the dedicated Frontend Framework Grill completes and is approved (see `.trellis/research/frontend-anti-pattern-3dd19bb.md` for the rejected `3dd19bb` anti-pattern).
5. Never use `rclone bisync` or destructive cloud mounts; cloud mirrors always use one-way backup-dir archiving.
