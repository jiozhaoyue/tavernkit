# Two-Class Media Layering

Media sources stack cleanly in one direction from earliest canon to downstream overrides.

## Class A — Same-Source Adaptation Layers

One entity folder holds a pure base and sparse adaptation overrides:

- `base.yaml`: Base canon (zero `{{user}}` references).
- `layers/tv_s1.yaml`, `layers/tv_s2.yaml`: Incremental additions and direction upgrades over base canon.
- `layers/movie_recap.yaml`: Compilation movie adjustments.

## Class B — Standalone Canon Tracks

Original movies or spin-off works live as parallel canon entities with their own `base.yaml`.

## Overlays & Filtering

- `layers/au_main.yaml`: Alternative-universe overlay stacked atop the highest canon tier.
- `@<node_id>:<layer>`: Cross-node stack reference resolved through `workspace.yaml`.
- `tavernkit export-prompt --only-layers ... --exclude-layers ...`: Emits compact System Instruction Markdown plus `manifest.json` with character and token estimates.
