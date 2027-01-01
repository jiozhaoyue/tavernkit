// Thin iframe HostBridge shell (<=50 lines, zero business logic).
const BRIDGE_CHANNEL = 'tavernkit-host-bridge';
const ALLOWED_UI_ORIGIN = window.location.origin;

export function mountTavernkitHostBridge(iframe, getConfig, onQuickCapture) {
  window.addEventListener('message', async (ev) => {
    if (ev.source !== iframe.contentWindow || ev.origin !== ALLOWED_UI_ORIGIN) return;
    const msg = ev.data;
    if (!msg || msg.channel !== BRIDGE_CHANNEL || !msg.id) return;
    const reply = (ok, payload) => {
      ev.source?.postMessage(
        { channel: BRIDGE_CHANNEL, version: 1, id: msg.id, ok, ...(ok ? { result: payload } : { error: payload }) },
        ev.origin,
      );
    };
    try {
      const cfg = getConfig() || {};
      if (msg.method === 'getApiBase') return reply(true, cfg.apiBase || '');
      if (msg.method === 'getAuthToken') return reply(true, cfg.authToken || '');
      if (msg.method === 'getHostContext') return reply(true, { host: 'st-extension', ...(cfg.context || {}) });
      if (msg.method === 'quickCapture') return reply(true, await onQuickCapture(msg.payload));
      reply(false, 'unknown_method');
    } catch (err) {
      reply(false, err instanceof Error ? err.message : String(err));
    }
  });
}
