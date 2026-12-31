# Isomorphic 2-Body & Zero-Coupling Adapter Contract

## 1. Backend 2-in-1 Isomorphism
- **Standalone / Docker / Cloud**: `tavernkit serve --bind 127.0.0.1:18765 --workspace <dir>`.
- **SillyTavern Server Plugin (`adapters/st-server-plugin/index.js`, <=50 lines)**:
  - Either forwards `/api/plugins/tavernkit/*` to `TAVERNKIT_UPSTREAM_URL`, or spawns `tavernkit serve` on loopback and reverse-proxies all requests.
  - Zero duplicated business logic in Node.js.

## 2. Frontend 5-in-1 Isomorphism (Phase 2)
- Single frontend bundle served at `/ui/` (or static Pages for read-only `dist/` preview).
- Five hosts: (1) Standalone WebUI / Tauri, (2) ST Frontend Extension, (3) Tavern Helper Script, (4) Userscript, (5) Browser Extension.
- Hosts 2–5 mount a sandboxed `<iframe>` drawer pointing to the single frontend bundle and communicate strictly via 4 `postMessage` primitives (`HostBridge`):
  1. `getApiBase`
  2. `getAuthToken`
  3. `getHostContext`
  4. `quickCapture`
- Frontend framework & template baseline approved via Frontend Framework Grill: `satnaing/shadcn-admin` (React 19 + Vite + `shadcn/ui` + Radix + TanStack Table/Router/Query + `cmdk` + `sonner`) with Studio Admin dark surface tokens and `file-manager`/`infrastructure` layouts, plus lazy-loaded `@xyflow/react` and `Monaco Editor` (following `WEB-UI-04`).
