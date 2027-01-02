// ==UserScript==
// @name         tavernkit Workbench Shell
// @namespace    https://github.com/jiozhaoyue/tavernkit
// @version      0.1.0
// @description  Thin HostBridge iframe shell mounting the unified tavernkit ui/dist bundle inside SillyTavern pages.
// @match        http://127.0.0.1:8000/*
// @match        http://localhost:8000/*
// @downloadURL  https://raw.githubusercontent.com/jiozhaoyue/tavernkit/main/adapters/userscript/tavernkit.user.js
// @updateURL    https://raw.githubusercontent.com/jiozhaoyue/tavernkit/main/adapters/userscript/tavernkit.user.js
// @grant        GM_getValue
// @grant        GM_setValue
// @grant        GM_registerMenuCommand
// ==/UserScript==

(() => {
  'use strict'
  const CHANNEL = 'tavernkit-host-bridge'
  const DEFAULT_API = 'http://127.0.0.1:18765'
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
  const readHostThemeVars = () => {
    const style = getComputedStyle(document.documentElement)
    const out = {}
    for (const name of SMART_THEME_VARS) {
      const val = style.getPropertyValue(name).trim()
      if (val) out[name] = val
    }
    return out
  }
  const getApiBase = () => String(GM_getValue('tk_api_base', DEFAULT_API) || DEFAULT_API).replace(/\/+$/, '')
  const getToken = () => String(GM_getValue('tk_api_token', '') || '')

  let panel = null
  function togglePanel() {
    if (panel) {
      panel.style.display = panel.style.display === 'none' ? 'flex' : 'none'
      return
    }
    const apiBase = getApiBase()
    const allowedOrigin = new URL(apiBase).origin
    panel = document.createElement('div')
    panel.style.cssText = 'position:fixed;inset:12px 12px 12px auto;width:min(460px,calc(100vw - 24px));z-index:9999;display:flex;flex-direction:column;border-radius:12px;overflow:hidden;border:1px solid rgba(255,255,255,.14);background:#1b1c1f;box-shadow:0 20px 60px rgba(0,0,0,.45)'
    const iframe = document.createElement('iframe')
    iframe.src = `${apiBase}/`
    iframe.title = 'tavernkit'
    iframe.sandbox = 'allow-scripts allow-same-origin allow-forms allow-downloads'
    iframe.style.cssText = 'flex:1;width:100%;height:100%;border:0'
    panel.appendChild(iframe)
    document.body.appendChild(panel)

    window.addEventListener('message', async (ev) => {
      if (ev.source !== iframe.contentWindow || ev.origin !== allowedOrigin) return
      const msg = ev.data
      if (!msg || msg.channel !== CHANNEL || !msg.id) return
      const reply = (ok, val) => ev.source?.postMessage({ channel: CHANNEL, version: 1, id: msg.id, ok, ...(ok ? { result: val } : { error: val }) }, ev.origin)
      if (msg.method === 'getApiBase') return reply(true, getApiBase())
      if (msg.method === 'getAuthToken') return reply(true, getToken())
      if (msg.method === 'getHostContext') return reply(true, { host: 'userscript', layout: 'compact' })
      if (msg.method === 'getHostTheme') return reply(true, readHostThemeVars())
      reply(false, 'unsupported_method')
    })
    const observer = new MutationObserver(() => {
      iframe.contentWindow?.postMessage(
        { channel: CHANNEL, version: 1, event: 'themeChanged', payload: readHostThemeVars() },
        allowedOrigin,
      )
    })
    observer.observe(document.documentElement, { attributes: true, attributeFilter: ['style', 'class', 'data-theme'] })
  }

  GM_registerMenuCommand('Toggle tavernkit Workbench', togglePanel)
  GM_registerMenuCommand('Configure tavernkit API URL', () => {
    const next = window.prompt('tavernkit API base URL:', getApiBase())
    if (next !== null) GM_setValue('tk_api_base', next.trim())
  })
})()
