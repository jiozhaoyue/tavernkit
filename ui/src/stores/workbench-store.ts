import { create } from 'zustand'
import { isCompactHostContext, type HostContext } from '@/lib/host-bridge'
import { type AppLocale, type I18nKey, translate } from '@/lib/i18n'

const DEFAULT_ENDPOINTS: string[] = ['']

interface WorkbenchStoreState {
  // Connection state: API endpoints editable (blank = same-origin); token strictly in runtime memory.
  apiBaseUrl: string
  apiEndpoints: string[]
  apiToken: string
  locale: AppLocale
  activeProject: string
  activeBranch: string
  hostContext: HostContext
  // Per-view isolated search state.
  entitiesQuery: string
  datasetsQuery: string
  filesQuery: string
  pendingOpenFile: string | null
  setApiBaseUrl: (url: string) => void
  addApiEndpoint: (url: string) => void
  removeApiEndpoint: (url: string) => void
  setApiToken: (token: string) => void
  resetConnection: () => void
  setLocale: (locale: AppLocale) => void
  setActiveProject: (id: string) => void
  setActiveBranch: (branch: string) => void
  setHostContext: (ctx: HostContext) => void
  setEntitiesQuery: (q: string) => void
  setDatasetsQuery: (q: string) => void
  setFilesQuery: (q: string) => void
  setPendingOpenFile: (path: string | null) => void
}

export const useWorkbenchStore = create<WorkbenchStoreState>((set) => ({
  apiBaseUrl: '',
  apiEndpoints: DEFAULT_ENDPOINTS,
  apiToken: '',
  locale: 'zh-CN',
  activeProject: '',
  activeBranch: 'main',
  hostContext: { host: 'standalone', layout: 'full' },
  entitiesQuery: '',
  datasetsQuery: '',
  filesQuery: '',
  pendingOpenFile: null,
  setApiBaseUrl: (apiBaseUrl) => set({ apiBaseUrl: apiBaseUrl.trim() }),
  addApiEndpoint: (raw) =>
    set((s) => {
      const url = raw.trim()
      if (!url || s.apiEndpoints.includes(url)) return s
      return { apiEndpoints: [...s.apiEndpoints, url] }
    }),
  removeApiEndpoint: (raw) =>
    set((s) => {
      const next = s.apiEndpoints.filter((u) => u !== raw)
      const apiEndpoints = next.length > 0 ? next : DEFAULT_ENDPOINTS
      return {
        apiEndpoints,
        apiBaseUrl: s.apiBaseUrl === raw ? '' : s.apiBaseUrl,
      }
    }),
  setApiToken: (apiToken) => set({ apiToken: apiToken.trim() }),
  resetConnection: () => set({ apiBaseUrl: '', apiEndpoints: DEFAULT_ENDPOINTS, apiToken: '' }),
  setLocale: (locale) => set({ locale }),
  setActiveProject: (activeProject) => set({ activeProject }),
  setActiveBranch: (activeBranch) => set({ activeBranch }),
  setHostContext: (hostContext) => set({ hostContext }),
  setEntitiesQuery: (entitiesQuery) => set({ entitiesQuery }),
  setDatasetsQuery: (datasetsQuery) => set({ datasetsQuery }),
  setFilesQuery: (filesQuery) => set({ filesQuery }),
  setPendingOpenFile: (pendingOpenFile) => set({ pendingOpenFile }),
}))

export function useT() {
  const locale = useWorkbenchStore((s) => s.locale)
  return (key: I18nKey, vars?: Record<string, string | number>) => translate(locale, key, vars)
}

export function useApiCfg() {
  const apiBaseUrl = useWorkbenchStore((s) => s.apiBaseUrl)
  const apiToken = useWorkbenchStore((s) => s.apiToken)
  return { baseUrl: apiBaseUrl, token: apiToken }
}

export function useIsCompactHost() {
  return useWorkbenchStore((s) => isCompactHostContext(s.hostContext))
}
