# tavernkit Agent Governance

1. `crates/tavernkit-core` MUST remain pure (zero HTTP, zero DB, zero UI dependencies).
2. Zero work-specific hardcoding, personal paths, private repo identifiers, or secrets anywhere in `tavernkit` (all domains, schemas, media stacks, and forbidden terms are user-configurable via `workspace.yaml`, `project.yaml`, and `blueprint.yaml`).
3. `adapters/` MUST contain zero business logic (thin proxy / `HostBridge` iframe shell only).
4. `ui/` implements the approved `satnaing/shadcn-admin` (React 19 + Vite + `shadcn/ui`) template baseline documented in `docs/rfcs/ui-shadcn-admin-workbench.md` (zero external CDN, bilingual `zh-CN`/`en-US`, fail-closed in-memory token, zero binary screenshots committed to `main`).
5. Never use `rclone bisync` or destructive cloud mounts; cloud mirrors always use one-way backup-dir archiving.
