// Typed 4-primitive HostBridge contract shared by embedded iframe/webview hosts.
// Strict origin checking avoids wildcard cross-origin leaks.

export type HostBridgeMethod =
  | 'getApiBase'
  | 'getAuthToken'
  | 'getHostContext'
  | 'getHostTheme'
  | 'quickCapture'

export type HostKind =
  | 'standalone'
  | 'tauri'
  | 'vscode-sidebar'
  | 'vscode-tab'
  | 'st-extension'
  | 'helper-script'
  | 'userscript'
  | 'browser-extension'
  | 'simulator'

export interface HostContext {
  host: HostKind
  layout?: 'full' | 'compact'
  character?: string
  chatId?: string
  selectedText?: string
  theme?: 'dark' | 'light'
}

export interface HostBridgeRequest {
  channel: 'tavernkit-host-bridge'
  version: 1
  id: string
  method: HostBridgeMethod
  payload?: { text?: string; project?: string }
}

export interface HostBridgeResponse {
  channel: 'tavernkit-host-bridge'
  version: 1
  id: string
  ok: boolean
  result?: unknown
  error?: string
}

export function isEmbedded(): boolean {
  try {
    return typeof window !== 'undefined' && window.parent !== window
  } catch {
    return false
  }
}

export function isCompactHostContext(ctx: HostContext): boolean {
  return ctx.layout === 'compact' || ctx.host === 'vscode-sidebar'
}

export function createHostBridgeClient(allowedOrigin?: string) {
  let seq = 0

  function call<T = unknown>(
    method: HostBridgeMethod,
    payload?: HostBridgeRequest['payload'],
    timeoutMs = 1500,
  ): Promise<T> {
    if (!isEmbedded()) {
      return Promise.reject(new Error('not_embedded'))
    }
    const id = `tk-${++seq}-${Date.now()}`
    const targetOrigin = allowedOrigin || (document.referrer ? new URL(document.referrer).origin : window.location.origin)

    return new Promise<T>((resolve, reject) => {
      const timer = window.setTimeout(() => {
        window.removeEventListener('message', onMsg)
        reject(new Error(`host_bridge_timeout:${method}`))
      }, timeoutMs)

      function onMsg(ev: MessageEvent) {
        if (allowedOrigin && ev.origin !== allowedOrigin) return
        if (!allowedOrigin && ev.origin !== targetOrigin) return
        const data = ev.data as Partial<HostBridgeResponse> | null
        if (!data || data.channel !== 'tavernkit-host-bridge' || data.id !== id) return
        window.clearTimeout(timer)
        window.removeEventListener('message', onMsg)
        if (data.ok) resolve(data.result as T)
        else reject(new Error(data.error || 'host_bridge_error'))
      }

      window.addEventListener('message', onMsg)
      const req: HostBridgeRequest = {
        channel: 'tavernkit-host-bridge',
        version: 1,
        id,
        method,
        payload,
      }
      window.parent.postMessage(req, targetOrigin)
    })
  }

  return {
    getApiBase: () => call<string>('getApiBase'),
    getAuthToken: () => call<string>('getAuthToken'),
    getHostContext: () => call<HostContext>('getHostContext'),
    getHostTheme: () => call<Record<string, string>>('getHostTheme'),
    quickCapture: (project: string, text: string) => call<{ status: string }>('quickCapture', { project, text }),
  }
}

export function subscribeHostThemeChanges(
  onTheme: (vars: Record<string, string>) => void,
  allowedOrigin?: string,
): () => void {
  if (typeof window === 'undefined' || !isEmbedded()) return () => undefined
  const expectedOrigin = allowedOrigin || (document.referrer ? new URL(document.referrer).origin : window.location.origin)
  const onMsg = (ev: MessageEvent) => {
    if (ev.source !== window.parent || ev.origin !== expectedOrigin) return
    const data = ev.data as { channel?: string; event?: string; payload?: Record<string, string> } | null
    if (!data || data.channel !== 'tavernkit-host-bridge' || data.event !== 'themeChanged') return
    if (data.payload && typeof data.payload === 'object') onTheme(data.payload)
  }
  window.addEventListener('message', onMsg)
  return () => window.removeEventListener('message', onMsg)
}
