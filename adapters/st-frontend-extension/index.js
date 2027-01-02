// Thin iframe HostBridge shell (zero business logic).
const BRIDGE_CHANNEL = 'tavernkit-host-bridge';
const ALLOWED_UI_ORIGIN = window.location.origin;
const SMART_THEME_VARS = [
  '--SmartThemeBodyColor',
  '--SmartThemeEmColor',
  '--SmartThemeUnderlineColor',
  '--SmartThemeQuoteColor',
  '--SmartThemeBlurTintColor',
  '--SmartThemeChatTintColor',
  '--SmartThemeUserMesBlurTintColor',
  '--SmartThemeBotMesBlurTintColor',
  '--SmartThemeShadowColor',
  '--SmartThemeBorderColor',
  '--SmartThemeBlurStrength',
];

function readHostThemeVars() {
  const style = getComputedStyle(document.documentElement);
  const out = {};
  for (const name of SMART_THEME_VARS) {
    const val = style.getPropertyValue(name).trim();
    if (val) out[name] = val;
  }
  return out;
}

export function mountTavernkitHostBridge(iframe, getConfig, onQuickCapture) {
  const observer = new MutationObserver(() => {
    iframe.contentWindow?.postMessage(
      { channel: BRIDGE_CHANNEL, version: 1, event: 'themeChanged', payload: readHostThemeVars() },
      ALLOWED_UI_ORIGIN,
    );
  });
  observer.observe(document.documentElement, { attributes: true, attributeFilter: ['style', 'class', 'data-theme'] });

  const onMessage = async (ev) => {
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
      if (msg.method === 'getHostTheme') return reply(true, readHostThemeVars());
      if (msg.method === 'quickCapture') return reply(true, await onQuickCapture(msg.payload));
      reply(false, 'unknown_method');
    } catch (err) {
      reply(false, err instanceof Error ? err.message : String(err));
    }
  };
  window.addEventListener('message', onMessage);
  return () => {
    observer.disconnect();
    window.removeEventListener('message', onMessage);
  };
}
