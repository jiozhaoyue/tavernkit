# Isomorphic Multi-Surface & Zero-Coupling Contract

## 1. Single Pure Engine (`tavernkit-core`)
- Pure synchronous Rust library (zero HTTP, DB, async runtime, or UI dependencies).
- Powers every surface without duplicating compile, merge, check, lock, triage, or graph logic:
  - **Headless CLI (`tavernkit-cli`)**: scriptable human-friendly commands + `--json` output, installed on `PATH` (planned enhancements: `unit_id` shorthand, `tavernkit diff`, `tavernkit sync`, colored summaries).
  - **Lightweight TUI (planned, `ratatui`)**: compact terminal dashboard for SSH/Termux (status, check, locks, triage, diff, quick actions) delegating heavy text editing and Git operations to external editors / `lazygit`.
  - **HTTP Backend (`tavernkit-api`)**: `tavernkit serve --bind 127.0.0.1:18765 --workspace <dir>`, shared by standalone server, Docker, and SillyTavern Server Plugin (`adapters/st-server-plugin/index.js`, <=50 lines, zero duplicated business logic).

## 2. Single UI Bundle (`ui/dist`) Across All Visual Hosts
- **One UI source of truth**: every visual host loads the exact same `ui/dist` bundle (built from `satnaing/shadcn-admin` baseline: React 19 + Vite + `shadcn/ui` + Radix + TanStack + lazy `@xyflow/react` + lazy `Monaco Editor`).
- **Supported hosts**:
  1. Standalone WebUI (desktop & mobile PWA, served directly from `ui/dist` with `base: './'` and hash routing)
  2. Tauri Desktop / Mobile App (planned thin wrapper)
  3. VS Code Extension (planned thin wrapper — **sidebar Webview** passes `host: 'vscode-sidebar'` / `layout: 'compact'` so the same `ui/dist` defaults to a focused compact view; **editor tab** expands the exact same bundle into the full workbench)
  4. SillyTavern Frontend Extension (`adapters/st-frontend-extension/`, implemented)
  5. Tavern Helper Script (`adapters/helper-script/index.js`, implemented), Userscript (`adapters/userscript/tavernkit.user.js`, implemented), and Browser Extension MV3 Side Panel (`adapters/browser-extension/`, implemented)
- Embedded hosts mount a sandboxed `<iframe>` or Webview pointing to `ui/dist` and communicate strictly via 4 typed `postMessage` primitives (`HostBridge`):
  1. `getApiBase`
  2. `getAuthToken`
  3. `getHostContext` (extended with optional `layout: 'full' | 'compact'` for narrow sidebars like `vscode-sidebar`)
  4. `quickCapture`
- Zero second UI implementation or duplicated tree-view logic across VS Code, App, or browser hosts.

## 3. Multi-Device Distributed Sync Boundary
- **Git (parent repo + submodules)**: primary bidirectional sync bus for pure text sources (`Lorebooks/`, branches, configs), working both online and offline.
- **Cloud Drive (`rclone`, one-way backup-dir archive)**: manual non-destructive snapshots (`archive`) and isolated pull/reconcile for non-`.git` plain-text drops and release downloads. Never point `rclone bisync` or cloud mounts at `.git` repositories.
- **Optional Syncthing**: peer-to-peer sync strictly for non-`.git` drop/release directories with `.git` excluded in `.stignore`.
