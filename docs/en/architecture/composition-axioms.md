# 5 Universal Rules: Resolve Every Action Combination in Constant Size

Even as your action library grows from 10 to 200 cards, the rule set stays fixed at **5 plain rules**.

| Rule | Trigger | Action | Rehearsal Example |
| --- | --- | --- | --- |
| **1. Exclusive resources** | Same person's same hand/voice gets 2 jobs in one beat | Split across 2 beats or hand off to a teammate with a free slot | Both hands are on the guitar when wanting to wipe sweat → pause half a beat or let a teammate pass a tissue. |
| **2. Reachable geometry** | Distance or height mismatches prerequisite | Insert a step closer / crouch, separate big motion from fine adjustments | Two meters from the amp knob → step closer first, then tweak. |
| **3. Keep balance** | A supporting limb leaves to do another task | State weight shift and new anchor point | Leaning on a wall, then reaching with that hand → plant both feet or lean shoulder first. |
| **4. Priority ladder** | Two active rules pull in opposite directions | Follow the higher priority number | Routine playing (`30`) while a speaker tips (`100`) → stop and dodge immediately. |
| **5. Multi-actor spread** | 3 or more actors share the scene | Assign distinct positions and free slots | Four bandmates around a table: note who sits by the door, takes notes, flips charts, pours water. |

## Priority Ladder

```text
Safety Abort 100 > Reflex 90 > Stable Wrap-Up 80 > Relationship/Emotion 60 > Cover-Up 50 > Routine Action 30
```

## Cost Comparison

| Metric | Pairwise Files (`combo_A_B`) | Property Card + 5 Rules |
| --- | --- | --- |
| Cost to add 1 action | Up to N bridge files | **1 card, 0 bridge files** |
| Rule count growth | Quadratic (`O(N²)`) | **Fixed at 5 (`O(1)`)** |
| Prompt footprint | Bloats with pairs | 1 compact rule block + active cards only |

## Current Status

> [!NOTE]
> Use this format directly in worldbook prompts today. The automated YAML static conflict checker (`TK-CORE-007`) is currently `planned`.
