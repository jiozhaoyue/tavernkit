# tavernkit Agent Governance

1. `crates/tavernkit-core` MUST remain pure (zero HTTP, zero DB, zero UI dependencies).
2. Zero work-specific hardcoding, personal paths, private repo identifiers, or secrets anywhere in `tavernkit` (all domains, schemas, media stacks, and forbidden terms are user-configurable via `workspace.yaml`, `project.yaml`, and `blueprint.yaml`).
3. `adapters/` MUST contain zero business logic (thin proxy / `HostBridge` iframe shell only).
4. `ui/` implements the approved `satnaing/shadcn-admin` (React 19 + Vite + `shadcn/ui`) template baseline documented in `docs/rfcs/ui-shadcn-admin-workbench.md` (zero external CDN, bilingual `zh-CN`/`en-US`, fail-closed in-memory token, zero binary screenshots committed to `main`).
5. Never use `rclone bisync` or destructive cloud mounts; cloud mirrors always use one-way backup-dir archiving.
6. Worldbook compilation follows official SillyTavern semantics without hardcoding recursion on or off: entry-level flags (`excludeRecursion`, `preventRecursion`, `delayUntilRecursion`, `ignoreBudget`) pass through user configuration verbatim, both per-layer (`layered`) and flattened (`merged`) output modes are supported, and `tavernkit check` MUST run recursion health diagnostics (cycles, fan-out explosion, excessive chain depth, contradictory dead entries, and unreachable delayed entries).

<!-- TRELLIS:START -->
# mini-trellis

Use relevant project knowledge before proposing a design, changing behavior or explaining how the project works. When the current context leaves a gap, open the relevant entry in `.trellis/index.md` or use `mini-trellis-session-insight` for project documents and earlier decisions. Check the source's conditions against the current task. Handle ordinary requests directly.

When the user confirms or corrects a project rule, save it once in the document that owns it unless asked not to save. Use `mini-trellis-remember` (`/mini-trellis:remember` in Claude Code and OpenCode) for ordinary knowledge and project descriptions. Use `mini-trellis-update-spec` for durable contracts and their indexes. Keep conditions, source and implementation status together. Update affected descriptions when behavior changes. Keep task-only decisions and progress in the original plan. A journal entry is optional even with an older guide. Record one on request or for a milestone or handoff worth finding by date. Work with no new knowledge needs no research or journal entry.

Use `mini-trellis-plan` to create a mini task (使用 mini 创建任务) or design a plan. Revise an existing plan at its original path. Use `mini-trellis-task` to find a plan, check its status, or carry out authorized work. A request to find or check a task is read-only.

When the user confirms a choice or changes a plan's scope, update the original plan with the decision and its authorization limits. Verify that each affected request can be followed by name or ID to its work, status and acceptance check. If implementation is also requested, save the decision before or with the first implementation edit and continue within the agreed scope.

Managed by mini-trellis. Edits outside this block are preserved.
<!-- TRELLIS:END -->
