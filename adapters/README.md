# Unified Thin Host Adapters (`ui/dist` + 4-Primitive `HostBridge`)

Every adapter in this directory stays strictly thin (zero duplicated business logic, zero second UI stack) and mounts the exact same `ui/dist` bundle built from `ui/` (`base: './'`, hash routing, importable CSS theme packs).

| Adapter | Status | Path | Host Kind |
| --- | --- | --- | --- |
| SillyTavern Server Plugin | implemented | `st-server-plugin/index.js` | HTTP proxy/launcher |
| SillyTavern Frontend Extension | implemented | `st-frontend-extension/{index.js,manifest.json}` | `st-extension` |
| Tavern Helper Script Shell | implemented | `helper-script/index.js` | `helper-script` |
| Userscript (`.user.js`) | implemented | `userscript/tavernkit.user.js` | `userscript` |
| Browser Extension (MV3 Side Panel) | implemented | `browser-extension/{manifest.json,panel.html,panel.js}` | `browser-extension` |
| Tauri Desktop / Mobile Wrapper | planned | (outside `adapters/`, future thin shell) | `tauri` |
| VS Code Extension Wrapper | planned | (future thin Webview wrapper) | `vscode-sidebar` / `vscode-tab` |

> Zero telemetry, zero external CDN dependencies, strict `origin` validation on every `postMessage` exchange.
