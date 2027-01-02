# RFC: Dark-First Workbench with Importable CSS Theme Packs

- **Status**: Proposed
- **Scope**: `ui/`, `adapters/st-frontend-extension/`, Tauri thin desktop/mobile shell (future)
- **Visual References** (from `ui.nite07.com` / `ui-style-atlas`):
  - `macos-light` (dark mode): calm layered charcoal surfaces, grouped rounded cards, zero ops-console clutter
  - `obsidian` (dark mode): file/entry tree + multi-tab split editor/preview + right outline and backlinks for recursive lorebook inspection
- **Rules**: `WEB-UI-04`, `WEB-UI-05`, `TAV-22`

## 1. Product Positioning (Thin Core Focus)

`tavernkit` focuses strictly on **creative asset authoring & governance**:
1. **Character Cards**: profile, greetings, author notes, metadata
2. **Worldbooks (Lorebooks)**: layered entries, official SillyTavern flags (`excludeRecursion`, `preventRecursion`, `delayUntilRecursion`, `ignoreBudget`), recursion health checks (cycles, fan-out, deep chains, dead/unreachable entries)
3. **Governance & Sync**: fine-grained locks, branch diffs, `LIVE_BOOK` round-trips, safe soft-delete, clean one-way archive

Presets, regex runners, and variable engines remain community plugins — `tavernkit` detects their presence and guides installation as needed.

## 2. Information Architecture (Zero Exposed Slash Paths)

- Main views display **natural-language names and grouped cards** (character names, book sections, branch labels).
- Relative filesystem paths and technical IDs stay tucked inside expandable detail drawers or a "Copy path" action button.
- Two complementary layout modes within the same React 19 + Vite + `shadcn/ui` bundle:
  - **Grouped Card Mode** (`macos-light` inspired): Overview, Character Cards, Health Check, Diffs, Sync, Theme Settings
  - **Split Authoring Mode** (`obsidian` inspired): Worldbook Entry Tree + Multi-Tab Editor/Preview + Right Outline & Recursive Backlinks Panel

## 3. Importable CSS Theme Pack Contract (Zero Hardcoded Colors)

All components reference semantic CSS custom properties only (`--tk-bg`, `--tk-surface`, `--tk-surface-raised`, `--tk-border`, `--tk-text`, `--tk-text-muted`, `--tk-accent`, `--tk-accent-soft`, `--tk-success`, `--tk-warning`, `--tk-danger`, `--tk-radius-card`, `--tk-font-ui`, `--tk-font-editor`).

- Built-in dark default ships as a standard CSS theme file (`themes/default-dark.css`) loaded through the exact same theme slot as user themes.
- Optional built-in light pair (`themes/default-light.css`) and community/user `.css` imports share a single contract:
  - **Import**: upload `.css` file or paste raw CSS in Settings
  - **Safe Scoping**: apply inside a dedicated `<style id="tk-theme-pack">` restricted to `:root` / `[data-tk-theme]` tokens (strip `@import`, `url(http...)`, and dangerous selectors before injection)
  - **Live Preview / Reset / Export**: instant preview without reload, export current built-in theme as a starting template, one-click reset to default dark
  - **Persistence**: store selected pack metadata and CSS safely per workspace/browser profile

## 4. Packaging & Cross-Platform Delivery

- **Backend**: pure Rust workspace (`tavernkit-core` + `tavernkit-store` + `tavernkit-api` + `tavernkit-cli`)
- **Frontend**: single `ui/dist` bundle served in standalone WebUI, SillyTavern thin `iframe` plugin (`HostBridge`), and Tauri thin native wrapper (desktop & mobile) — reusing Rust core directly without introducing a duplicate C++ runtime layer.
