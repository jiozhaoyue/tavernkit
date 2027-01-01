# Organizing Your Workspace Folders: One Ledger for Desktop and Phone

Multi-work repositories get messy fast when lorebooks, cards, regexes, scripts, and shared cast live in unrelated folders. `tavernkit` uses **4 plain concepts** so desktop, phone, editor, and CI all agree on what a project is.

## 4 Core Concepts

| Concept | File / Location | Plain Meaning |
| --- | --- | --- |
| **Workspace** | Root `workspace.yaml` | Master roster listing asset roots, output root, cloud archive aliases, and every logical unit. |
| **Unit** | `id`, `kind`, `rating` in `project.yaml` | One logical work or module (e.g., `sample_work`, original character `hero`, shared world `shared_world`, or `rules_pack`). |
| **Facet** | `Lorebooks/`, `Characters/`, `Regex/`, `Scripts/`, `Presets/` | Type-sorted drawers for SillyTavern assets. Each drawer holds a `link.yaml` pointing back to its owning `project_id`. |
| **Repo Boundary** | `.git` / `.gitmodules` | Decides what one Git commit packs—either the parent monorepo or an independent submodule. |

## Concrete Directory Layout

```text
<workspace-root>/                    <- Parent Git repo
├── workspace.yaml                   <- Master roster
├── justfile                         <- Shortcut task runner
├── Lorebooks/
│   ├── Shared_World/                <- Regular folder tracked by parent repo
│   │   ├── project.yaml             <- id: shared_world, kind: shared, rating: sfw
│   │   └── entities/...
│   └── SampleWork/                  <- Optional Git submodule
│       ├── project.yaml             <- id: sample_work, kind: work, rating: sfw
│       ├── .tavernkit/locks.yaml    <- Fine-grained lock ledger
│       ├── QUICK_NOTES.md           <- Quick mobile/desktop capture inbox
│       ├── UNLOCK_REQUESTS.md       <- Checkbox unlock requests for mobile edits
│       └── entities/characters/hero/
│           ├── base.yaml
│           └── layers/tv_s1.yaml
├── Characters/SampleWork/link.yaml  <- project_id: sample_work, asset_type: character_card
├── Regex/SampleWork/link.yaml       <- project_id: sample_work, asset_type: regex
├── Scripts/SampleWork/link.yaml     <- project_id: sample_work, asset_type: scripts
└── .runtime/workspaces/             <- Generated, gitignored
    └── sample_work.code-workspace   <- Bundles main + facets + dependencies in one view
```

## 3 Steps to Register a New Project

1. Add an entry under `nodes:` in root `workspace.yaml` with unique `id`, `kind`, `rating` (`sfw`/`nsfw`), and path.
2. Put matching `id`, `kind`, `rating`, and `depends_on` inside the unit's `project.yaml`.
3. Place `link.yaml` inside matching `Characters/`, `Regex/`, and `Scripts/` facet folders pointing back to `project_id`.

## Using It on Desktop and Phone

- **Desktop**: generate focused multi-root workspaces so VS Code shows only the current unit, its facet drawers, and dependencies:
  ```bash
  tavernkit workspace emit-editor --workspace <workspace-root> --all
  ```
- **Phone**:
  - Host online: open the same `.runtime/workspaces/sample_work.code-workspace` via `code serve-web` / `code tunnel`.
  - Host offline: clone with `--recurse-submodules`, edit YAML/Markdown directly, and remember: **commit & push inside changed submodules first, then bump and push the parent repo**. See [Multi-Device Distributed Workflow](../guides/multi-root-editor.md).

## Common Pitfalls

- **Pushing only the parent repo while submodule edits stay local**: always push inside submodules first, then commit the updated pointer in the parent repo.
- **Renaming folders without updating `workspace.yaml` and `link.yaml`**: the directory appears as `unregistered`. Update all 3 references together.
- **Planned gate**: automated orphan-facet and `link.yaml ↔ workspace.yaml` drift checking (`TK-GRAPH-004`) is currently `planned`; run `tavernkit check` and `workspace emit-editor --all` after structural moves.
