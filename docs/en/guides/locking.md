# Fine-Grained Locking

`tavernkit` stores SHA-256 content anchors in `.tavernkit/locks.yaml` and enforces a two-step unlock flow across CLI, `LIVE_BOOK`, and REST writes.

## Anchor Granularities

- `yaml_key`: Dot-delimited YAML key path (immune to unrelated line shifts).
- `md_block`: Markdown or comment block wrapped in `@lock:start(id=...)` / `@lock:end`.
- `line_range`: 1-based inclusive line range (for example `12` or `12-18`).

## Enforcement Boundaries

- `tavernkit check` executes `lock_guard` and exits non-zero on any hash mismatch.
- `tavernkit live-book apply` verifies pending edits against active locks before atomic rename.
- `PUT /api/v1/files/content` blocks edits affecting locked targets and blocks direct overwrites of `.tavernkit/locks.yaml` and `originals/`.

## Two-Step Unlock

```bash
tavernkit unlock <project> --id L-work-001 --reason "verified correction"
```

Mobile or editor-only workflows check off `- [x] unlock: L-work-001 <reason>` in `UNLOCK_REQUESTS.md`, then run `tavernkit lock-check <project> --consume-requests`.
