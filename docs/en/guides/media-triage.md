# Media Note Triage

Quick notes use lightweight dual tags to separate where a detail was observed (`#src:`) from the earliest canonical layer where it originated (`#origin:`).

```markdown
- [ ] `@char_alpha` `#src:tv:ep04` `#origin:manga?` background prop detail
- [ ] `@char_beta` `#src:tv:ep08` `#origin:tv_only` stage dialogue addition
```

Run:

```bash
tavernkit triage <project>
```

`triage` scans `QUICK_NOTES.md` and `notes/*.md`, checks existing base and manga layers, and classifies each line into:

- `manga_existing`: Already present in base/manga; record provenance plus minimal TV delta if staged differently.
- `manga_new`: Add to base/manga first, then layer TV changes atop it.
- `tv_delta`: Write directly to the TV adaptation layer using `$append`, `$remove`, `$replace`, or `$disable`.
- `unknown_pending`: Hold for source verification.
