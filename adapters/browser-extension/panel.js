// Zero-telemetry MV3 side-panel shell forwarding the 4 HostBridge primitives to ui/dist.
const CHANNEL = 'tavernkit-host-bridge'
const DEFAULT_API = 'http://127.0.0.1:18765'
const input = document.getElementById('apiBase')
const applyBtn = document.getElementById('applyBtn')
const iframe = document.getElementById('tkFrame')

let activeBase = DEFAULT_API
let allowedOrigin = new URL(DEFAULT_API).origin

function mount(base) {
  const cleaned = String(base || DEFAULT_API).trim().replace(/\/+$/, '')
  const parsed = new URL(cleaned)
  if (parsed.protocol !== 'http:' && parsed.protocol !== 'https:') return
  activeBase = cleaned
  allowedOrigin = parsed.origin
  input.value = activeBase
  iframe.src = `${activeBase}/`
}

chrome.storage?.local.get(['tk_api_base'], (res) => mount(res?.tk_api_base || DEFAULT_API))

applyBtn.addEventListener('click', () => {
  const next = input.value.trim() || DEFAULT_API
  mount(next)
  chrome.storage?.local.set({ tk_api_base: activeBase })
})

window.addEventListener('message', (ev) => {
  if (ev.source !== iframe.contentWindow || ev.origin !== allowedOrigin) return
  const msg = ev.data
  if (!msg || msg.channel !== CHANNEL || !msg.id) return
  const reply = (ok, val) =>
    ev.source?.postMessage(
      { channel: CHANNEL, version: 1, id: msg.id, ok, ...(ok ? { result: val } : { error: val }) },
      ev.origin,
    )
  if (msg.method === 'getApiBase') return reply(true, activeBase)
  if (msg.method === 'getAuthToken') return reply(true, '')
  if (msg.method === 'getHostContext') return reply(true, { host: 'browser-extension', layout: 'compact' })
  reply(false, 'unsupported_method')
})
