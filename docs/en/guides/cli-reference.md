# CLI Reference

| Command | Purpose |
| --- | --- |
| `tavernkit check <project> [--json]` | Run YAML, zero-`{{user}}`, forbidden terms, lock guard, and isolation checks |
| `tavernkit build <project> --branch <b> --out <dir>` | Compile `worldbook`, `LIVE_BOOK`, `compact`, `graph`, and `manifest` |
| `tavernkit export-prompt <project> --branch <b> --out <dir>` | Export layer-filtered System Instruction Markdown plus `manifest.json` |
| `tavernkit live-book export\|apply ...` | Round-trip continuous editable Markdown and atomic YAML |
| `tavernkit quick-notes <project>` | Losslessly refresh `QUICK_NOTES.md` capture skeleton |
| `tavernkit triage <project> [--json]` | Classify `#src:` / `#origin:` notes across media layers |
| `tavernkit lock\|unlock\|lock-check ...` | Manage `.tavernkit/locks.yaml` and consume `UNLOCK_REQUESTS.md` |
| `tavernkit graph <project> --branch <b>` | Emit structured dependency and reference JSON |
| `tavernkit index rebuild\|search ...` | Rebuild or safely query the SQLite FTS5 index |
| `tavernkit skills status\|sync\|verify\|update` | Manage declarative `skills_sources` across agent harnesses |
| `tavernkit workspace emit-editor --all` | Emit multi-root `.code-workspace` files |
| `tavernkit serve [--bind ADDR] [--token TOK] [--datasets-dir DIR] [--ui-dist DIR] [--read-only]` | Start the `axum` REST API and optional static UI |
| `tavernkit archive --src <dir> --remote <key>` | Run manual one-way `rclone copy --backup-dir` mirror |
| `tavernkit toolchain status\|update <name>` | Manage optional upstream toolchains in user cache |
