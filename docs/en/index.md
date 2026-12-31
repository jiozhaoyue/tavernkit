# tavernkit Documentation

`tavernkit` is a Git-native layered worldbook compiler, governance engine, skill distributor, and local-first REST backend for structured creative assets.

## Design Goals

- Keep every asset in atomic, diff-friendly YAML or Markdown files.
- Keep `tavernkit-core` free of HTTP, database, and UI dependencies.
- Keep every source file, fixture, doc page, and CI rule domain-neutral.
- Treat Git as the bidirectional bus and cloud remotes as manual-only one-way archives.

## Sections

- **Architecture**: Crate DAG, branching model, workspace concepts, relation graph, media layering, property cards, and constraint axioms.
- **Guides**: Fine-grained locking, media note triage, multi-root editor workspaces, REST API security, CLI commands, and public hygiene checks.
