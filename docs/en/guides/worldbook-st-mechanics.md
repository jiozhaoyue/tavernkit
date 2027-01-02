# SillyTavern 1.19.0 Worldbook Mechanics & Optional Toolchain

> Grounded in [SillyTavern](https://github.com/SillyTavern/SillyTavern) 1.19.0 source verification; mechanics summary and diagnostic method adapted with attribution from [liya-sillytavern-worldbook](https://github.com/feverZHONG/liya-sillytavern-worldbook) (code: MIT, docs: CC BY 4.0, credit **莉娅 / @feverZHONG**).

## Six Verified Takeaways

1. **Source grouping precedes `order`**: Under default `character_first` (`1`), embedded character books enter budget selection ahead of global books; `order` sorts descending within each group.
2. **`selective` + `secondary_keys` acts as a strict gate**: When `selective: false`, secondary keys are ignored; when `selective: true`, `selectiveLogic` maps to `0=AND_ANY`, `1=NOT_ALL`, `2=NOT_ANY`, `3=AND_ALL`.
3. **Standalone books vs embedded book dead fields**: Embedded `character_book` drops `characterFilter` on conversion, and book-level `scan_depth` / `token_budget` / `recursive_scanning` are unread by the engine. Use standalone `.json` worldbooks (linked via `data.extensions.world`) for character/tag filtering.
4. **Group chat `characterFilter.names` tracks active speaker**: SillyTavern switches character ID before each member turn in group chat, so name filters evaluate per speaker.
5. **Budget cutoff and recursion state machine**: Once token usage reaches `budget`, subsequent non-`ignoreBudget` entries are skipped; global `world_info_recursive` defaults to `false`, and when enabled runs `INITIAL -> RECURSION -> MIN_ACTIVATIONS -> RECURSION`.
6. **Speaker names are scanned by default**: With `world_info_include_names = true`, using the active character's own name as a primary key makes the entry effectively always-on.

## Optional `liya-worldbook` Toolchain Usage

`tavernkit` manages the MIT-licensed `liya-sillytavern-worldbook` scripts on demand (zero mandatory Python dependency for core builds):

```bash
tavernkit toolchain update liya-worldbook
tavernkit toolchain run liya-worldbook -- selftest
tavernkit toolchain run liya-worldbook -- check dist/demo/main/worldbook.main.json
tavernkit toolchain run liya-worldbook -- sim card.json "trigger test line" --book dist/demo/main/worldbook.main.json
tavernkit toolchain run liya-worldbook -- keys dist/demo/main/worldbook.main.json
```

`tavernkit check` complements the external tool: `recursion_health` catches cycles, fan-out explosions, deep chains, dead contradictions, and `selective` misconfigurations, while `liya-worldbook` provides single-turn 4-gate simulation, collision matrices, and upstream ST version diffing.
