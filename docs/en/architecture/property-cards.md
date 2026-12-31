# Atomic Property Cards

Pairwise interaction files (`combo_A_B.yaml`) scale at O(N²). Atomic property cards let each entry describe only its own physical and logical properties at O(N).

```yaml
property_card:
  resources:             # Single-occupancy actor/tool slots per beat
    actor_primary_hand: occupied_target_a
    actor_secondary_hand: free
    actor_voice: free
  supports: [floor_feet] # Balance support anchors
  geometry:
    distance: medium     # far | medium | close
    relative_height: high # low | level | high
    facing: front        # front | back | side
    motion_axis: vertical # static | vertical | fine_sweep
  requires: {}           # Preconditions (for example distance: close)
  priority: 30           # Global numeric priority ladder
```

Each card stays self-contained and avoids hard-coding peer action identifiers.
