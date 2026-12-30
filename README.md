# tavernkit

Git-native layered worldbook compiler, governance engine, and cross-platform workbench for tavern RP creative assets.

## Architecture Highlights
- **Monorepo + Submodule Governance**: Top-level asset domains (`Lorebooks/`, `Characters/`, `Presets/`, `Regex/`, `Scripts/`) mirrored by project with fine-grained submodule versioning.
- **Two-Class Media Layering**:
  - Same-source adaptations stack as layers (`base[manga] -> layers/tv_s1 -> layers/tv_s2 -> layers/movie_recap`).
  - Standalone canon spin-offs / original movies live as parallel canon tracks.
  - Main AU overlays (`layers/au_main`) stack cleanly atop the highest canon tier.
- **Dual-Channel Human I/O**:
  - `QUICK_NOTES.md`: Auto-generated flat fine-grained capture skeleton (safe for mobile native Markdown editors; never mutates SSOT directly).
  - `LIVE_BOOK.md`: Continuous readable & editable branch book with hidden entity/layer anchors that round-trip cleanly back into atomic YAML.
- **Isomorphic 2-Body Design**:
  - 1 Rust backend (`tavernkit-core` + `tavernkit-store` + `tavernkit-api` + `tavernkit-cli`) shared by standalone deployment and the thin SillyTavern server plugin proxy.
  - 1 Frontend body (Phase 2, after dedicated framework Grill) mounted identically across 5 hosts (Standalone WebUI, ST Extension, Tavern Helper, Userscript, Browser Extension) via `iframe` + 4-message `HostBridge`.
- **Safe Non-Destructive Archiving**: Git private repo as the sole bidirectional bus; Google Drive & OneDrive receive append-only / backup-dir one-way mirrors (no `rclone bisync`).
