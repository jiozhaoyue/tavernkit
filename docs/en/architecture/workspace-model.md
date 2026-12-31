# Workspace Project Model

Four orthogonal concepts replace implicit folder-name conventions.

| Concept | Identity Anchor | Responsibility |
| --- | --- | --- |
| **Workspace** | `workspace.yaml` | Declares roots, skills sources, archive remotes, and registered units |
| **Unit** | `id` + `kind` + `rating` | Logical project (`work`, `oc`, `module`, `shared`, `preset_pack`) |
| **Facet** | `project_id` + `asset_type` | Domain slice (`lorebook`, `character_card`, `regex`, `scripts`, `preset`) |
| **Repo** | `git_root` | Physical Git boundary (monorepo root or submodule) |

## Registration Criteria

1. Register unique `id`, `kind`, and `rating` (`sfw` or `nsfw`) in `workspace.yaml`.
2. Declare matching `id`, `kind`, `rating`, `tool_ref`, and `depends_on` in `project.yaml`.
3. Attach `link.yaml` inside every facet directory pointing back to the registered `id`.
