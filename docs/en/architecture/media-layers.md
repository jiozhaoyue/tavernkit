# Two-Class Media & Canon Layering: Manga, TV, Movies Without Duplicating Cards

When one story has a manga, TV Season 1, TV Season 2, a recap movie, and your own AU canon, **copying 5 full character cards creates a maintenance nightmare**.

`tavernkit` stacks layers like transparent sheets: **keep the stable base canon underneath and write only changes on top**.

## Folder Layout for Both Classes

```text
entities/characters/hero/
├── base.yaml                  <- Class A base: pure canon (zero {{user}})
├── layers/
│   ├── tv_s1.yaml             <- Class A overlay: TV S1 additions & direction upgrades
│   ├── tv_s2.yaml             <- Class A overlay: TV S2 deltas
│   ├── movie_recap.yaml       <- Class A overlay: recap movie adjustments
│   └── au_main.yaml           <- Your AU overlay on top of canon

entities/characters/hero_spinoff_movie/
└── base.yaml                  <- Class B standalone track: separate original movie/spinoff
```

- **Class A (same-source adaptation layers)**: different adaptations of the same story live in one entity folder. Files in `layers/` hold **deltas only**.
- **Class B (standalone canon tracks)**: original movies or spin-off timelines become separate entities with their own `base.yaml`.
- **Cross-project reuse**: reference a shared actor from another registered node via `@shared_actor:base` inside your branch `stack` instead of copying files.

## Daily Mobile Capture Workflow

1. Jot observations straight into `QUICK_NOTES.md` or `notes/inbox_tv.md` without stopping to sort:
   ```markdown
   - [ ] `@hero` `#src:tv:ep04` `#origin:manga?` taps music stand three times before playing
   - [ ] `@hero` `#src:tv:ep08` `#origin:tv_only` extra backstage deep-breath shot
   ```
2. Run `tavernkit triage <project>` on desktop or CI to route each item into `base.yaml` or `layers/tv_s1.yaml` (see [Media Note Triage](../guides/media-triage.md)).
3. Export a trimmed System Instruction prompt containing only selected layers:
   ```bash
   tavernkit export-prompt <project> \
     --branch main \
     --exclude-layers layers/tv_s1,layers/movie_recap \
     --out <derived-root>/prompt-exports/sample_work
   ```

## Why `base.yaml` Forbids `{{user}}`

Base canon stays reusable across every branch and AU. Keeping `{{user}}` in top-level `au_main.yaml` or openings lets `tavernkit check` keep canon layers pure and clean for export.

## Common Pitfalls

- **Copying the whole `base.yaml` into `layers/tv_s1.yaml`**: future fixes to `base.yaml` get overwritten by stale values in the upper layer. Keep overlays sparse.
- **Clearing a key with an empty string to remove it**: use `null`, `"$disable"`, or `$remove` from [Branch Contract & Operators](./branch-contract.md).
