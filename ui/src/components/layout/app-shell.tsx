import { useEffect } from 'react'
import { useQuery } from '@tanstack/react-query'
import { Link, Outlet, useLocation } from '@tanstack/react-router'
import { AlertTriangle, Languages, Maximize2, ShieldAlert } from 'lucide-react'
import { api, ApiError } from '@/lib/api'
import { getCookie } from '@/lib/cookies'
import { createHostBridgeClient, isEmbedded, subscribeHostThemeChanges } from '@/lib/host-bridge'
import { applyHostSmartTheme } from '@/lib/host-theme'
import { cn } from '@/lib/utils'
import { LayoutProvider } from '@/context/layout-provider'
import { SearchProvider } from '@/context/search-provider'
import { useApiCfg, useIsCompactHost, useT, useWorkbenchStore } from '@/stores/workbench-store'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select'
import { SidebarInset, SidebarProvider } from '@/components/ui/sidebar'
import { CommandMenu } from '@/components/command-menu'
import { Search } from '@/components/search'
import { SkipToMain } from '@/components/skip-to-main'
import { ThemeSwitch } from '@/components/theme-switch'
import { AppSidebar } from './app-sidebar'
import { Header } from './header'
import { MobileBottomNav } from './mobile-bottom-nav'

export function AppShell() {
  const defaultOpen = getCookie('sidebar_state') !== 'false'
  const t = useT()
  const cfg = useApiCfg()
  const isCompactHost = useIsCompactHost()
  const pathname = useLocation({ select: (loc) => loc.pathname })
  const locale = useWorkbenchStore((s) => s.locale)
  const setLocale = useWorkbenchStore((s) => s.setLocale)
  const activeProject = useWorkbenchStore((s) => s.activeProject)
  const activeBranch = useWorkbenchStore((s) => s.activeBranch)
  const hostContext = useWorkbenchStore((s) => s.hostContext)
  const setActiveProject = useWorkbenchStore((s) => s.setActiveProject)
  const setActiveBranch = useWorkbenchStore((s) => s.setActiveBranch)
  const setApiBaseUrl = useWorkbenchStore((s) => s.setApiBaseUrl)
  const setApiToken = useWorkbenchStore((s) => s.setApiToken)
  const setHostContext = useWorkbenchStore((s) => s.setHostContext)

  // Hydrate connection context from parent iframe/webview host when embedded.
  useEffect(() => {
    if (!isEmbedded()) return
    const client = createHostBridgeClient()
    void Promise.allSettled([
      client.getApiBase(),
      client.getAuthToken(),
      client.getHostContext(),
      client.getHostTheme(),
    ]).then(([baseRes, tokRes, ctxRes, themeRes]) => {
      if (baseRes.status === 'fulfilled' && typeof baseRes.value === 'string') setApiBaseUrl(baseRes.value)
      if (tokRes.status === 'fulfilled' && typeof tokRes.value === 'string') setApiToken(tokRes.value)
      if (ctxRes.status === 'fulfilled' && ctxRes.value) setHostContext(ctxRes.value)
      if (themeRes.status === 'fulfilled' && themeRes.value) applyHostSmartTheme(themeRes.value)
    })
    return subscribeHostThemeChanges((vars) => applyHostSmartTheme(vars))
  }, [setApiBaseUrl, setApiToken, setHostContext])

  const healthQ = useQuery({
    queryKey: ['health', cfg.baseUrl, cfg.token],
    queryFn: () => api.health(cfg),
  })

  const projectsQ = useQuery({
    queryKey: ['projects', cfg.baseUrl, cfg.token],
    queryFn: () => api.projects(cfg),
  })

  useEffect(() => {
    const list = projectsQ.data?.projects ?? []
    if (!list.length) return
    if (activeProject && list.some((p) => p.id === activeProject)) return
    // Prefer a real work node over shared base stubs so initial views carry rich data.
    const picked =
      list.find((p) => p.has_project_yaml && p.kind === 'work' && p.rating !== 'nsfw') ??
      list.find((p) => p.has_project_yaml && p.rating !== 'nsfw') ??
      list[0]
    setActiveProject(picked.id)
    if (picked.branches.length) {
      setActiveBranch(picked.branches.includes('main') ? 'main' : picked.branches[0])
    }
  }, [projectsQ.data, activeProject, setActiveProject, setActiveBranch])

  const authError =
    projectsQ.error instanceof ApiError && (projectsQ.error.status === 401 || projectsQ.error.status === 503)

  const projects = projectsQ.data?.projects ?? []
  const compactTabs = [
    { to: '/', label: t('nav.shortOverview') },
    { to: '/files', label: t('nav.shortFiles') },
    { to: '/entities', label: t('nav.shortEntities') },
    { to: '/topology', label: t('nav.shortTopology') },
    { to: '/ops', label: t('nav.ops') },
    { to: '/settings', label: t('nav.settings') },
  ] as const

  // Unified single ui/dist bundle renders compactly when mounted inside narrow sidebars (e.g. vscode-sidebar).
  if (isCompactHost) {
    return (
      <SearchProvider>
        <div className='flex min-h-svh w-full flex-col bg-background text-foreground'>
          <header className='sticky top-0 z-40 space-y-2 border-b border-border bg-sidebar p-2.5'>
            <div className='flex items-center gap-2'>
              <Badge variant='secondary' className='shrink-0 text-[13px]'>
                {t('nav.compactLabel')}
              </Badge>
              <Button
                size='sm'
                variant='ghost'
                className='ms-auto h-7 gap-1 px-2 text-xs'
                onClick={() => setHostContext({ ...hostContext, host: 'standalone', layout: 'full' })}
              >
                <Maximize2 className='size-3.5' />
                {t('nav.expandFull')}
              </Button>
            </div>
            {projects.length > 0 && (
              <div className='flex items-center gap-1.5'>
                <Select
                  value={activeProject || projects[0].id}
                  onValueChange={(val) => {
                    setActiveProject(val)
                    const nextProj = projects.find((p) => p.id === val)
                    if (nextProj?.branches.length) {
                      setActiveBranch(nextProj.branches.includes('main') ? 'main' : nextProj.branches[0])
                    }
                  }}
                >
                  <SelectTrigger size='sm' className='min-w-0 flex-1 text-xs'>
                    <SelectValue />
                  </SelectTrigger>
                  <SelectContent>
                    {projects.map((p) => (
                      <SelectItem key={p.id} value={p.id} className='text-xs'>
                        {p.id}
                      </SelectItem>
                    ))}
                  </SelectContent>
                </Select>
                <Badge variant='outline' className='shrink-0 text-[13px]'>
                  {activeBranch}
                </Badge>
              </div>
            )}
            <nav className='flex flex-wrap gap-1' aria-label='Compact navigation'>
              {compactTabs.map((item) => {
                const active = item.to === '/' ? pathname === '/' : pathname.startsWith(item.to)
                return (
                  <Link
                    key={item.to}
                    to={item.to}
                    className={cn(
                      'rounded-md px-2 py-1 text-xs transition-colors',
                      active
                        ? 'bg-sidebar-accent font-medium text-sidebar-accent-foreground'
                        : 'text-muted-foreground hover:bg-sidebar-accent/50 hover:text-foreground',
                    )}
                  >
                    {item.label}
                  </Link>
                )
              })}
            </nav>
          </header>
          <div className='flex min-h-0 min-w-0 flex-1 flex-col'>
            <Outlet />
          </div>
        </div>
      </SearchProvider>
    )
  }

  return (
    <SearchProvider>
      <LayoutProvider>
        <SidebarProvider defaultOpen={defaultOpen}>
          <SkipToMain />
          <AppSidebar />
          <SidebarInset className={cn('@container/content min-w-0 pb-14 md:pb-0')}>
            <Header fixed className='border-b border-border bg-background/95 backdrop-blur'>
              <Search placeholder={t('nav.commandHint')} className='hidden sm:flex' />
              {activeProject && (
                <div className='flex min-w-0 items-center gap-1.5 md:hidden'>
                  <span className='truncate text-[13px] font-medium'>{activeProject}</span>
                  <Badge variant='outline' className='hidden shrink-0 px-1.5 py-0 text-[13px] min-[360px]:inline-flex'>
                    {activeBranch}
                  </Badge>
                </div>
              )}
              <div className='ms-auto flex shrink-0 items-center gap-1.5 sm:gap-2'>
                {healthQ.data?.read_only && (
                  <Badge variant='outline' className='border-warn/50 px-1.5 text-[13px] text-warn'>
                    <AlertTriangle className='size-3.5' />
                    <span className='hidden sm:inline'>{t('common.readOnly')}</span>
                  </Badge>
                )}
                {authError && (
                  <Button asChild size='sm' variant='destructive'>
                    <Link to='/settings'>
                      <ShieldAlert className='size-3.5' />
                      {t('common.authRequired')}
                    </Link>
                  </Button>
                )}
                <Button
                  size='sm'
                  variant='outline'
                  className='h-8 px-2 text-xs'
                  onClick={() => setLocale(locale === 'zh-CN' ? 'en-US' : 'zh-CN')}
                  aria-label='Toggle language'
                >
                  <Languages className='size-3.5' />
                  {t('common.langToggle')}
                </Button>
                <ThemeSwitch />
              </div>
            </Header>
            <div className='flex min-h-0 min-w-0 flex-1 flex-col'>
              <Outlet />
            </div>
          </SidebarInset>
          <MobileBottomNav />
          <CommandMenu />
        </SidebarProvider>
      </LayoutProvider>
    </SearchProvider>
  )
}
