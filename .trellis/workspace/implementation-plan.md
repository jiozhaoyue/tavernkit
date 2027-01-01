# tavernkit Implementation Plan

- [x] Step 1: Initialize standalone Rust workspace repository
- [x] Step 2: Initialize `.trellis/` governance, architecture specs, and capabilities matrix
- [x] Step 3: Publish public repository and configure automated CI gates
- [x] Step 4: Implement Rust crates (`tavernkit-core`, `tavernkit-store`, `tavernkit-api`, `tavernkit-cli`, `adapters/st-server-plugin`) with unit tests
- [x] Step 5: Verify `cargo test --workspace` green and pure-core boundary checks
- [x] Step 6: Validate two-class media layering, pure-canon zero-`{{user}}` gate, `QUICK_NOTES.md` / `LIVE_BOOK.md` round-trip, and `dist/` matrix on sample fixtures
- [x] Step 7: Implement REST backend (`/api/v1/*`, safe CRUD, Bearer token auth, Git status, manual one-way archive) and declarative multi-harness `skills` manager
- [x] Step 8: Add `LayerFilter` (`--only-layers` / `--exclude-layers`), `@<node_id>:<layer>` stack resolution, `export-prompt`, and `POST /api/v1/projects/{project}/export-prompt`
- [x] Step 9: Implement `TK-CORE-004` list operators, `TK-LOCK-001` fine-grained locks, `TK-OPS-002` `.code-workspace` emitter, and `TK-IO-005` media triage
- [x] Step 10: Desanitize all public repository files, harden API/store security boundaries, add read-only datasets/locks APIs & static UI serving
- [x] Step 11: Atomize bilingual pure-Markdown docs (`docs/{en,zh}/`) with VitePress and publish to GitHub Pages
- [x] Step 12: Build Plan A three-pane `tavernkit/ui/` connected to real `/api/v1/*` backend with multi-viewport CDP audit and independent review

## Public Repository Policy

- Keep all code, fixtures, docs, `.trellis/`, and CI workflows strictly domain-neutral and free of personal filesystem paths, private repository identifiers, credentials, or restricted content.
