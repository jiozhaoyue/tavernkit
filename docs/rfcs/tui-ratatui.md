# RFC: Thin `ratatui` TUI Surface for `tavernkit`

- **Status**: Proposed
- **Date**: 2026-12-31
- **Scope**: `crates/tavernkit-cli` (optional feature or `crates/tavernkit-tui`)
- **Depends on**: `tavernkit-core`, `tavernkit-store`

## 1. Goal

Provide a fast, keyboard-first terminal dashboard sharing `tavernkit-core` and `tavernkit-store` directly, matching the `A2` decision: CLI + thin TUI run in parallel, leaving heavy text editing and Git conflict resolution to `$EDITOR` and `lazygit`.

## 2. Non-Goals

- Reimplementing YAML/Markdown text editors or three-way Git merge tools inside the terminal.
- Adding a second data model or diverging from `workspace.yaml` / `locks.yaml`.
- Shipping mandatory TUI dependencies inside `tavernkit-api` or `tavernkit-core`.

## 3. Proposed Views & Keybindings

| Key / Tab | View | Core API | External Handoff |
| --- | --- | --- | --- |
| `1` | Workspace Status | `list_workspace_manifest`, `git_workspace_status`, `run_skills(Status)` | `g` opens `lazygit` |
| `2` | Check & Violations | `check_project`, `verify_locks` | `e` opens offending file in `$EDITOR` |
| `3` | Branch Diff | `resolve_branch_entities` (two branches) | `d` expands changed source files |
| `4` | Triage & Notes | `triage_notes` | `Enter` opens `QUICK_NOTES.md` in `$EDITOR` |
| `q` | Quit | Clean terminal restore | — |

## 4. Architecture & Dependency Gate

- Create a separate workspace member `crates/tavernkit-tui` (or Cargo feature `tui` on `tavernkit-cli`, default off) so headless server builds stay lean.
- Candidate crates (to verify live GitHub stars & latest release before adding to `Cargo.toml`): `ratatui` + `crossterm`.
- Terminal state restoration via drop guard so panics never leave raw mode active.

## 5. Acceptance Criteria

1. Launches in `< 100ms` on a full multi-module workspace.
2. Read-only by default; mutating actions (`unlock`, `skills sync`) require explicit confirmation keystroke.
3. Zero regressions to `cargo test --workspace` headless CI build when feature `tui` is disabled.
