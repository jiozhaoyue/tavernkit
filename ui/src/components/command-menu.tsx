import React from 'react'
import { useQuery } from '@tanstack/react-query'
import { useNavigate } from '@tanstack/react-router'
import {
  ArrowRight,
  Database,
  FolderGit2,
  FolderTree,
  GitBranch,
  Languages,
  Laptop,
  Layers,
  LayoutGrid,
  Moon,
  NotebookPen,
  Search,
  Settings,
  Sun,
  Wrench,
} from 'lucide-react'
import { useSearch } from '@/context/search-provider'
import { useTheme } from '@/context/theme-provider'
import { api } from '@/lib/api'
import { useApiCfg, useT, useWorkbenchStore } from '@/stores/workbench-store'
import {
  CommandDialog,
  CommandEmpty,
  CommandGroup,
  CommandInput,
  CommandItem,
  CommandList,
  CommandSeparator,
} from '@/components/ui/command'
import { ScrollArea } from '@/components/ui/scroll-area'

export function CommandMenu() {
  const navigate = useNavigate()
  const { setTheme } = useTheme()
  const { open, setOpen } = useSearch()
  const t = useT()
  const cfg = useApiCfg()
  const locale = useWorkbenchStore((s) => s.locale)
  const setLocale = useWorkbenchStore((s) => s.setLocale)
  const setActiveProject = useWorkbenchStore((s) => s.setActiveProject)
  const setActiveBranch = useWorkbenchStore((s) => s.setActiveBranch)

  const projectsQ = useQuery({
    queryKey: ['projects', cfg.baseUrl, cfg.token],
    queryFn: () => api.projects(cfg),
  })
  const projects = projectsQ.data?.projects ?? []

  const run = React.useCallback(
    (fn: () => unknown) => {
      setOpen(false)
      fn()
    },
    [setOpen],
  )

  const navItems = [
    { to: '/', label: t('nav.overview'), icon: LayoutGrid },
    { to: '/entities', label: t('nav.entities'), icon: Layers },
    { to: '/files', label: t('nav.files'), icon: FolderTree },
    { to: '/notes', label: t('nav.notes'), icon: NotebookPen },
    { to: '/search', label: t('nav.search'), icon: Search },
    { to: '/topology', label: t('nav.topology'), icon: GitBranch },
    { to: '/datasets', label: t('nav.datasets'), icon: Database },
    { to: '/ops', label: t('nav.ops'), icon: Wrench },
    { to: '/settings', label: t('nav.settings'), icon: Settings },
  ] as const

  return (
    <CommandDialog modal open={open} onOpenChange={setOpen}>
      <CommandInput placeholder={t('nav.commandHint')} />
      <CommandList>
        <ScrollArea type='hover' className='h-80 pe-1'>
          <CommandEmpty>{t('common.empty')}</CommandEmpty>
          <CommandGroup heading={t('nav.groupWorkbench')}>
            {navItems.map((item) => (
              <CommandItem key={item.to} value={item.label} onSelect={() => run(() => navigate({ to: item.to }))}>
                <item.icon className='size-4 text-muted-foreground' />
                <span>{item.label}</span>
                <ArrowRight className='ms-auto size-3 text-muted-foreground' />
              </CommandItem>
            ))}
          </CommandGroup>
          {projects.length > 0 && (
            <>
              <CommandSeparator />
              <CommandGroup heading={t('nav.project')}>
                {projects.map((p) => (
                  <CommandItem
                    key={p.id}
                    value={`project ${p.id}`}
                    onSelect={() =>
                      run(() => {
                        setActiveProject(p.id)
                        if (p.branches.length) {
                          setActiveBranch(p.branches.includes('main') ? 'main' : p.branches[0])
                        }
                      })
                    }
                  >
                    <FolderGit2 className='size-4 text-muted-foreground' />
                    <span className='font-mono'>{p.id}</span>
                  </CommandItem>
                ))}
              </CommandGroup>
            </>
          )}
          <CommandSeparator />
          <CommandGroup heading={t('settings.themeTitle')}>
            <CommandItem onSelect={() => run(() => setLocale(locale === 'zh-CN' ? 'en-US' : 'zh-CN'))}>
              <Languages className='size-4' />
              <span>{t('common.langToggle')}</span>
            </CommandItem>
            <CommandItem onSelect={() => run(() => setTheme('dark'))}>
              <Moon className='size-4' />
              <span>{t('common.themeDark')}</span>
            </CommandItem>
            <CommandItem onSelect={() => run(() => setTheme('light'))}>
              <Sun className='size-4' />
              <span>{t('common.themeLight')}</span>
            </CommandItem>
            <CommandItem onSelect={() => run(() => setTheme('system'))}>
              <Laptop className='size-4' />
              <span>{t('common.themeSystem')}</span>
            </CommandItem>
          </CommandGroup>
        </ScrollArea>
      </CommandList>
    </CommandDialog>
  )
}
