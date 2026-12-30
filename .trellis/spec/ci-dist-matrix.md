# CI Gates & `dist/` Artifact Matrix

## Mechanical Check Gates (`tavernkit check`)
1. YAML syntax & atomic key hygiene.
2. Pure-canon `base.yaml` zero-`{{user}}` gate (configurable per project).
3. Forbidden terms / regex hygiene gate.
4. SFW / NSFW physical isolation leak check.
5. Zero work-specific hardcoding check (for `tavernkit` repo itself).

## Standard `dist/<project>/<branch>/` Matrix
- `worldbook.<branch>.json` (SillyTavern native World Info JSON)
- `LIVE_BOOK.<branch>.md` (continuous readable & editable Markdown with anchors)
- `compact.<branch>.md` (LLM-ready compact text)
- `graph.json` (non-hardcoded dependency DAG, media stack, character relation graph, timeline lanes)
- `manifest.json` (SHA256 hashes, branch stack, entity inventory, build timestamp)

## Non-Destructive Cloud Archiving (`tavernkit sync archive`)
- Git private monorepo + submodules is the sole bidirectional sync bus.
- Google Drive (`gd:`) & OneDrive (`od:`) receive one-way `rclone copy` / `--backup-dir _history/YYYY-MM-DD/` mirrors (never `rclone bisync`, never silent deletes).
