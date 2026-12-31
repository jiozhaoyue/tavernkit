# Constant-Size Composition Axioms

Five domain-neutral axioms govern arbitrary combinations of atomic property cards at O(1) rule count.

| Axiom | Condition | Resolution |
| --- | --- | --- |
| **1. Resource Exclusion** | One actor resource slot receives >= 2 targets in one beat | Split into sequential alternating beats or assign an idle actor |
| **2. Geometric Reachability** | Required distance/height differs from current geometry | Insert posture adjustment and alternate intense vs fine actions |
| **3. Support Conservation** | Active balance support leaves to perform an action | Record balance shift and constrain the new anchor point |
| **4. Priority Ladder** | Concurrent rules pull response direction apart | Resolve by numeric rank (`safety 100 > reflex 90 > recovery 80 > relation 60 > facade 50 > default 30`) |
| **5. Multi-Actor Allocation** | Three or more actors occupy one scene | Assign distinct positions and free slots to preserve balance |

| Metric | Pairwise Enum (`combo_A_B`) | Property Cards + 5 Axioms |
| --- | --- | --- |
| Cost per new action | Up to N bridge files | 1 self-contained card, 0 bridge files |
| Rule count growth | O(N²) | Constant 5 axioms (O(1)) |
| Runtime prompt cost | Grows with pair count | 1 constant axiom entry + active cards |
