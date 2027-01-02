// Thin Tavern Helper script shell mounting the single tavernkit ui/dist bundle via HostBridge.
const CHANNEL = 'tavernkit-host-bridge'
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
]

function readHostThemeVars() {
  const style = getComputedStyle(document.documentElement)
  const out = {}
  for (const name of SMART_THEME_VARS) {
    const val = style.getPropertyValue(name).trim()
    if (val) out[name] = val
  }
  return out
}

export function mountTavernkitInHelper(container, options = {}) {
  const apiBase = String(options.apiBase || 'http://127.0.0.1:18765').replace(/\/+$/, '')
  const allowedOrigin = new URL(apiBase).origin
  const iframe = document.createElement('iframe')
  iframe.src = `${apiBase}/`
  iframe.title = 'tavernkit'
  iframe.sandbox = 'allow-scripts allow-same-origin allow-forms allow-downloads'
  iframe.style.cssText = 'width:100%;height:100%;min-height:480px;border:0;border-radius:10px'
  container.appendChild(iframe)

  const observer = new MutationObserver(() => {
    iframe.contentWindow?.postMessage(
      { channel: CHANNEL, version: 1, event: 'themeChanged', payload: readHostThemeVars() },
      allowedOrigin,
    )
  })
  observer.observe(document.documentElement, { attributes: true, attributeFilter: ['style', 'class', 'data-theme'] })

  const onMessage = async (ev) => {
    if (ev.source !== iframe.contentWindow || ev.origin !== allowedOrigin) return
    const msg = ev.data
    if (!msg || msg.channel !== CHANNEL || !msg.id) return
    const reply = (ok, val) =>
      ev.source?.postMessage(
        { channel: CHANNEL, version: 1, id: msg.id, ok, ...(ok ? { result: val } : { error: val }) },
        ev.origin,
      )
    try {
      if (msg.method === 'getApiBase') return reply(true, apiBase)
      if (msg.method === 'getAuthToken') return reply(true, String(options.authToken || ''))
      if (msg.method === 'getHostContext') {
        return reply(true, {
          host: 'helper-script',
          layout: options.layout || 'compact',
          character: options.character,
          chatId: options.chatId,
        })
      }
      if (msg.method === 'getHostTheme') return reply(true, readHostThemeVars())
      if (msg.method === 'quickCapture' && typeof options.onQuickCapture === 'function') {
        return reply(true, await options.onQuickCapture(msg.payload))
      }
      reply(false, 'unsupported_method')
    } catch (err) {
      reply(false, err instanceof Error ? err.message : String(err))
    }
  }

  window.addEventListener('message', onMessage)
  return () => {
    observer.disconnect()
    window.removeEventListener('message', onMessage)
    iframe.remove()
  }
}
