# Atomic Property Cards: One ID Card Per Action, Zero Pair Explosion

Describing which actions can happen together and which collide by writing pair files (`play_guitar_with_eat_bread.yaml`, `play_guitar_with_turn_page.yaml`, ...) grows out of control fast:

- 3 actions → **3** pair files
- 10 actions → **45** pair files
- 30 actions → **435** pair files

## Write Only Self-Description

Give each action or prop one compact card covering **4 facts about itself**: resources occupied, physical supports, geometry & prerequisites, and priority.

```yaml
property_card:
  resources:                  # Single-value slots exclusive within one beat
    actor_primary_hand: occupied_guitar_neck
    actor_secondary_hand: occupied_pick
    actor_voice: free
  supports: [floor_feet]      # What keeps the actor balanced
  geometry:
    distance: medium          # far | medium | close
    relative_height: level    # low | level | high
    facing: front             # front | back | side
    motion_axis: fine_sweep   # static | vertical | fine_sweep
  requires:
    distance: close
  priority: 30                # Higher number wins conflicts
```

## Quick Example

- **Play guitar**: occupies both hands, voice stays free, standing.
- **Hum chorus**: occupies voice only.
- **Catch falling music stand**: requires 1 free hand, priority `90` (safety reflex).

Adding a new action takes **1 card and 0 pair files**. Resolution lives in the fixed [5 Universal Rules](./composition-axioms.md).
