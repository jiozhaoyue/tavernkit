# Four-Layer Relation Graph: Zoom From Ecosystem Down to One Character

Throwing works, submodules, shared actors, cloud remotes, and dozens of entities onto one canvas turns into a hairball. `tavernkit` borrows map zoom levels so you inspect one clean layer at a time.

| Layer | What You See | Problem It Solves | Status |
| --- | --- | --- | --- |
| **L1 Ecosystem & Peripherals** | Workspace root, CLI binary, read-only assets, derived output, skill sources, Git remotes, cloud archive remotes | See immediately where originals live, where builds go, where Git pushes, and where archives land. | `planned` (`TK-GRAPH-003`) |
| **L2 Modules & Boundaries** | Logical units, facet drawers (`facet_of`), `depends_on`, cross-node `@node:layer`, Git submodule boxes (`repo_boundary`), **red `sfw -> nsfw` firewall** | Check blast radius before editing a shared node and block accidental rating leaks. | `planned` (`TK-GRAPH-003`) |
| **L3 Branches & Timeline** | Mainline, rejoin arcs, parallel IF tracks and their links | Understand where each arc forks and rejoins. | Basic `extends` live; timeline edges pending `TK-GRAPH-002` |
| **L4 Entities & Constraints** | Within one branch: character/location/event references, field delta origins, property cards & axiom warnings | Find who references an entity before renaming or removing it. | Basic `includes` & name refs live (`TK-GRAPH-001`) |

## Generating Graph JSON

```bash
tavernkit graph <project> --branch main --out <derived-root>/graph.json
```

Outputs clean JSON (`nodes` + `edges`) ready for the single UI canvas (`ui/dist`) or scripted checks.

## Key Visual Markers

- **Red firewall (`isolation_boundary`)**: marks any illegal `sfw -> nsfw` reference rejected by `check`.
- **Unregistered node (`unregistered`)**: a folder exists on disk without matching `workspace.yaml` or `link.yaml` entries.
- **No silent truncation**: the UI computes layouts off the main thread in a Web Worker and scopes strictly to one layer or `N`-hop neighborhood instead of dropping nodes silently.

## Mobile Access

- Host online or preview published: tap **Graph** in the bottom mobile tab bar to switch L1–L4 and scrub the timeline.
- Offline: inspect `graph.json` or `depends_on` inside `workspace.yaml` directly in your editor.
