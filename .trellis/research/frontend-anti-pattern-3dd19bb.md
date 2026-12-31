# Anti-Pattern Record: Rejected `ui/` Implementation (`3dd19bb`)

- **Status**: `REJECTED_AND_REMOVED`
- **Superseded commit**: `3dd19bb` (42 files, 5,164 insertions)
- **Governance restore**: `AGENTS.md` rule 4 is restored to keep `ui/` empty until the dedicated Frontend Framework Grill finishes and receives explicit approval.

## Summary of Recorded Anti-Patterns

The implementation in commit `3dd19bb` is retained strictly in Git history as a negative reference. Future UI design work MUST avoid every pattern listed below:

1. **Gate bypass**: Wrote 5,164 lines under `ui/` and rewrote `AGENTS.md` rule 4 before completing the required Frontend Framework Grill.
2. **Broken mobile navigation**: Hid `SidebarPane` below `1024px` (`hidden lg:flex`), leaving `/#/files` on `390x844` displaying only `"Select a file from the sidebar to inspect or edit"` with no visible sidebar or quick tab switch in the header.
3. **Empty three-pane shell**: Fixed `220px` left rail, `flex-1` center, and `360px` right inspector opened with zero default selection, zero workspace overview, zero counts, and blank empty panes occupying most of the `1440x900` viewport.
4. **Toy fixture & incomplete visual audit**: `ui/tests/cdp_audit.mjs` tested only 2 stub projects, 4 entities, 3 dataset rows, and 0 graph edges while skipping `topology` entirely and skipping `datasets` at `1280px` and `768px`.
5. **Severely incomplete backend coverage**: Connected 9 basic endpoints out of the 29 routes exposed by `tavernkit-api`, omitting `check`, `build`, `export-prompt`, `live-book` (GET/PUT), `quick-notes`, `capture`, `search`, `index/rebuild`, `skills`, `git/status`, `archive`, `mkdir`, and `delete`.
6. **Raw `<textarea>` editor**: Used an unenhanced `<textarea>` for YAML and Markdown editing with no syntax highlighting, line numbers, search/replace, diff preview, dirty-navigation guard, undo stack, or keyboard save shortcut.
7. **Inconsistent primitives**: Mixed two standalone `reka-ui` primitives with raw HTML `<select>` controls and hand-styled Tailwind classes instead of adopting a cohesive, accessible component library.
8. **Unfinished main-thread topology**: Instantiated `new ELK()` with the `1.4 MB` bundled script on the main thread without caching or a Worker, silently truncated neighborhoods to 32 nodes, omitted custom node/edge styling, pan/zoom controls, inspector click binding, and layered drill-down semantics.
9. **Lossy dataset normalization**: Merged unrelated numeric fields (`score ?? count ?? total ?? value`) into a single column and rendered raw object details via `JSON.stringify`.
10. **State races & cross-tab pollution**: Lacked `AbortController`/request sequencing for rapid project or branch switching, shared a single `searchQuery` across unrelated views, and left `409` conflicts without a reload-and-diff path.
11. **Flat low-hierarchy visuals & missing local fonts**: Hard-coded uniform flat dark borders with minimal semantic encoding, referenced `Inter`/`JetBrains Mono` without bundling local font assets, and produced rigid fixed-width panes with zero drag resizing or command palette.
12. **Binary screenshots in source tree**: Committed 13 PNG screenshots directly under `ui/tests/ui_audit/` without a defined artifact budget.

## Hard Requirements for the Next Design

1. Complete and persist the Frontend Framework Grill before adding any source files under `ui/`.
2. Benchmark UI architecture against cohesive mature component systems and realistic multi-project workspaces (tens of entities, nested directories, active locks, real topology edges, and full API coverage).
3. Design mobile (`390px`) navigation, reading, and editing flows as first-class views.
4. Model conflict resolution (diff + reload), explicit loading/empty/error/locked states, and background layout computation from day one.
