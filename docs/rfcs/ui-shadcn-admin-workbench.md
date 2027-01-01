# RFC: `tavernkit/ui/` Based on `satnaing/shadcn-admin` Template

- **Status**: Approved
- **Scope**: `ui/`, `adapters/st-frontend-extension/` (minimal `HostBridge` shell), `adapters/st-server-plugin/` (existing thin proxy preserved)
- **Anti-pattern reference**: `.trellis/research/frontend-anti-pattern-3dd19bb.md`

## 1. Template Baseline

- **Upstream template**: `satnaing/shadcn-admin` (MIT, pure Vite + React 19 + TypeScript + `shadcn/ui` + Radix UI + TanStack Router/Table/Query + Recharts + `cmdk` + `sonner` + Zod + Zustand).
- **Surface token & layout inspiration**: Studio Admin dark layered charcoal palette with `file-manager` and `infrastructure` layouts, plus optional light theme toggle.
- **Zero external CDN**: Strip any Google Fonts or remote asset links from `index.html`; bundle local UI/mono font subsets or use high-contrast system CJK fallbacks.
- **Removed demo boilerplate**: Drop auth mock flows, marketing/sponsor widgets, billing/payments demos, and unrelated placeholder routes.

## 2. Route & API Coverage (29/29 Backend HTTP Routes)

| Sidebar Group | Route | Backend Endpoints |
| --- | --- | --- |
| Overview | `/` | `GET /api/v1/health`, `/openapi.json`, `/workspace`, `/projects`, `/projects/{p}/check`, `/projects/{p}/locks`, `/git/status` |
| Workbench | `/entities` | `GET /api/v1/projects/{p}/branches`, `/entities`, `/locks`, `/check` |
| Workbench | `/files` | `GET /api/v1/files/tree`, `GET/PUT/DELETE /api/v1/files/content`, `POST /api/v1/files/mkdir`, `GET/PUT /api/v1/projects/{p}/live-book`, `POST /projects/{p}/build`, `POST /projects/{p}/export-prompt` |
| Workbench | `/notes` | `GET /api/v1/projects/{p}/quick-notes`, `POST .../quick-notes/refresh`, `POST .../quick-notes/capture` |
| Workbench | `/search` | `GET /api/v1/search`, `POST /api/v1/index/rebuild` |
| Graph | `/topology` | `GET /api/v1/projects/{p}/graph`, `/workspace`, `/projects/{p}/branches` |
| Datasets | `/datasets` | `GET /api/v1/datasets`, `GET /api/v1/datasets/{name}` (separated units, explicit denominator, `<80%` freeze banner) |
| Ops | `/ops` | `GET /api/v1/skills`, `POST /api/v1/skills/{sync,verify,update}`, `GET /api/v1/git/status`, `POST /api/v1/archive` |
| Settings | `/settings` | Runtime API base URL CRUD (blank = same-origin, reset default), in-memory Bearer token, `zh-CN`/`en-US` locale, dark/light theme, `HostBridge` simulator |

## 3. Core Engineering Contracts

1. **Direct Monaco Editing & Conflict Resolution**: Opening any YAML or `LIVE_BOOK.md` file lazy-loads `Monaco Editor` (highlighting, line numbers, find/replace, `Ctrl+S`, unsaved-navigation guard). `409 Conflict` fetches the latest server revision and opens `Monaco DiffEditor` side by side.
2. **Scoped 4-Layer Topology & Worker Layout**: `@xyflow/react` + `elkjs` execute layout inside a dedicated Web Worker with topology-hash caching. Default view scopes strictly to a single layer (`L1`..`L4`) or selected node `N`-hop neighborhood paired with a timeline slider synced to the detail inspector.
3. **5-in-1 `HostBridge` Contract**: Define `getApiBase`, `getAuthToken`, `getHostContext`, and `quickCapture` over typed `postMessage` with explicit origin checking, plus a standalone simulator panel in Settings and a minimal ST frontend extension shell under `adapters/`.
4. **First-Class Mobile Navigation (`390px`)**: Retain the template drawer sidebar (`Menu` trigger) and add a fixed bottom 5-tab bar (`Overview / Files / Entities / Graph / More`). Opening Files on mobile starts at the directory list and pushes a full-screen editor view with a clear back control.
5. **Explicit State Machines & Request Safety**: Discriminated unions for `LoadState<T>` and `WriteState`, per-view search state, `AbortController` + monotonic request IDs to prevent stale-response overwrites, and zero cross-tab selection leaks.
6. **Artifacts & Verification**: Keep all CDP screenshots and reports strictly under `/tmp/tavernkit-ui-cdp/` (zero binary screenshots committed to `main`, zero tool junk placed in user creative asset directories). Test with both a realistic-scale sanitized fixture (50+ entities, nested folders, active locks, multi-hop edges, dataset freeze rows) and a real workspace read-only run across `1440/1280/1024/768/390`, followed by an independent blind-review pass.
