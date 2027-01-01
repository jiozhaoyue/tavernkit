# How the Toolkit Is Split: One Engine + One UI Everywhere

Keep one rule in mind: **there is only 1 core engine and 1 UI bundle**. CLI, TUI, Web UI, desktop/mobile App, VS Code extension, and SillyTavern adapters all call the same backend logic and render the same frontend build.

## 4 Crate Layers (Bottom to Top)

```text
┌────────────────────────────────────────────────────────────────────────────┐
│  tavernkit-core  (pure engine: merge/check/locks/triage/graph/build/export)│
└───────────┬────────────────────────────────────────────┬───────────────────┘
            ▼                                            ▼
┌──────────────────────────────┐        ┌────────────────────────────────────┐
│ tavernkit-store              │        │ [Planned] Lightweight TUI          │
│ (safe FS/FTS5/skills/archive)│        │ (SSH/Termux status/diff/quick edit)│
└───────────┬──────────────────┘        └────────────────────────────────────┘
            ▼
┌──────────────────────────────────────────┐
│ tavernkit-api (/api/v1/* + serves ui/dist)│──────► Single UI bundle ui/dist
└───────────┬──────────────────────────────┘         (Web / Tauri App /
            ▼                                         VS Code sidebar & tab /
┌──────────────────────────────────────────┐          SillyTavern extension)
│ tavernkit-cli (single tavernkit binary)   │
└──────────────────────────────────────────┘
```

- **`tavernkit-core` (pure calculation engine)**: handles rules, merges, and text transforms only. No database, no HTTP, no UI dependencies, no async runtime. Fast and embeddable anywhere.
- **`tavernkit-store` (disk & external helper)**: safe workspace file I/O (blocks path traversal, protects `originals/` and active locks, soft-deletes), rebuildable SQLite FTS5 search index, multi-harness skills sync, and manual one-way `rclone` archiving.
- **`tavernkit-api` (HTTP layer)**: exposes `/api/v1/*` with fail-closed auth, rate limiting, and explicit CORS allowlist, and optionally serves the single `ui/dist` bundle.
- **`tavernkit-cli` (single entry binary)**: ships all commands for humans, scripts, and CI.

## Why This Makes Multi-Device Work Easy

1. **UI edits never break compilation**: YAML merging, checks, builds, and Git stay stable even while layout evolves.
2. **One UI across every host**: when mounted inside a narrow VS Code sidebar, `HostBridge` sends `vscode-sidebar` context so the same `ui/dist` defaults to a focused compact view; opening an editor tab, browser, Tauri App, or SillyTavern drawer renders the exact same bundle.
3. **Zero Node requirement for core work**: checks, builds, prompt exports, graphs, locks, and triage run in a single Rust binary. Optional TS/Vue toolchains fetch on demand into local cache.

## Current Status (per `.trellis/spec/capabilities.md`)

- **Verified**: `tavernkit-core`, `tavernkit-store`, `tavernkit-api`, `tavernkit-cli` (16 top-level subcommands).
- **In progress**: single UI bundle `ui/` (`satnaing/shadcn-admin` baseline, awaiting real-data multi-viewport review).
- **Planned**: lightweight `ratatui` TUI, Tauri App package, and thin VS Code extension (reusing the same engine and `ui/dist`).

## Where to Go Next

- Folder layout for desktop & phone: [Workspace Model](./workspace-model.md) and [Multi-Device Distributed Workflow](../guides/multi-root-editor.md).
- Commands: [CLI Reference](../guides/cli-reference.md).
