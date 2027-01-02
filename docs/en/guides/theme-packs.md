# CSS Theme Pack Specification

`tavernkit` loads its built-in dark theme (`Warm Charcoal Dark`) and light theme (`Calm Paper Light`) through the exact same CSS token contract exposed to users. You can export the default template, edit semantic variables, import a `.css` file, preview changes live, and reset to default in one click.

## 1. Scope Tiers

- **Small / single-purpose tools**: dark/light toggle only, without extra theme-import UI.
- **Medium and large multi-host workbenches (including `tavernkit`)**: ship official built-in theme packs and enable full user-authored CSS theme customization by default.

## 2. Minimal Theme Pack Example

```css
:root.dark,
.dark,
[data-tk-theme='dark'] {
  --tk-bg: oklch(0.17 0.015 255);
  --tk-surface: oklch(0.21 0.015 255);
  --tk-surface-raised: oklch(0.24 0.015 255);
  --tk-border: oklch(1 0 0 / 12%);
  --tk-text: oklch(0.95 0.005 255);
  --tk-text-muted: oklch(0.75 0.01 255);
  --tk-accent: oklch(0.66 0.16 250);
  --tk-accent-soft: oklch(0.29 0.03 255);
  --tk-success: oklch(0.73 0.16 152);
  --tk-warning: oklch(0.79 0.15 78);
  --tk-danger: oklch(0.69 0.185 24);
  --tk-radius-card: 0.625rem;
}
```

> Defining `--tk-*` aliases automatically bridges them to the underlying shadcn/ui variables (for example `--tk-bg` maps to `--background`). You may also override low-level tokens (`--background`, `--card`, `--sidebar`, `--primary`, etc.) directly.

## 3. Public Semantic Tokens

| Alias (`--tk-*`) | Underlying token | Purpose |
| --- | --- | --- |
| `--tk-bg` | `--background` | Main canvas background |
| `--tk-surface` | `--card` | Cards, tables, and panels |
| `--tk-surface-raised` | `--popover` | Popovers, menus, and floating sheets |
| `--tk-border` | `--border` | Borders and dividers |
| `--tk-text` | `--foreground` | Primary body and heading text |
| `--tk-text-muted` | `--muted-foreground` | Secondary and helper text |
| `--tk-accent` | `--sidebar-primary` | Primary accent and focus indicator |
| `--tk-accent-soft` | `--accent` | Hover and selected surface tint |
| `--tk-success` | `--ok` | Clean / pass / healthy state |
| `--tk-warning` | `--warn` | Warning / dirty / pending state |
| `--tk-danger` | `--destructive` | Error / destructive action state |
| `--tk-radius-card` | `--radius` | Base card and control corner radius |

## 4. Allowed Selectors & Sanitizer Contract

To guarantee offline zero-CDN operation across embedded hosts (WebUI, SillyTavern extension, userscript, browser extension, desktop/mobile wrappers), CSS packs are sanitized before injection into `<style id="tk-theme-pack">`:

1. **Allowed selectors**: `:root`, `:root.dark`, `:root.light`, `.dark`, `.light`, `[data-tk-theme='dark'|'light'|'custom']`.
2. **Custom properties only**: only `--*` declarations are kept so themes cannot hide controls or break layout flow.
3. **Blocked constructs**: `@import`, any `url(...)`, `expression(...)`, `javascript:`, `vbscript:`, `behavior:`, `-moz-binding:`, and `<style>`/`</style>` tags are stripped automatically.
4. **Size limit**: maximum `64 KiB` per custom theme pack.

## 5. Authoring Workflow

1. Open **Settings** → **CSS Theme Packs**.
2. Click **Export default dark** to download the official baseline `.css`.
3. Customize values (`oklch(...)` is recommended for perceptual contrast).
4. Use **Import .css file** or paste CSS directly, then click **Live preview**.
5. Click **Apply & save** to persist in browser storage, or **Reset default dark** to restore immediately.

## 6. Shared Across All Unified Hosts

Every host mounting the single `ui/dist` bundle reuses the same `theme-pack.ts` engine and `<style id="tk-theme-pack">` slot. Syncing `HostContext.theme` (`'dark' | 'light'`) keeps visual identity consistent across standalone WebUI and embedded extensions.
