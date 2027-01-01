import { useQuery } from '@tanstack/react-query'
import { Link } from '@tanstack/react-router'
import {
  AlertCircle,
  BookOpen,
  CheckCircle2,
  Database,
  FolderGit2,
  FolderTree,
  GitBranch,
  Layers,
  LayoutGrid,
  NotebookPen,
  Search,
  Settings,
  Wrench,
} from 'lucide-react'
import { useLayout } from '@/context/layout-provider'
import { api } from '@/lib/api'
import { isGitWorkspaceDirty, totalGitDirtyCount } from '@/lib/types'
import { useApiCfg, useT, useWorkbenchStore } from '@/stores/workbench-store'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select'
import {
  Sidebar,
  SidebarContent,
  SidebarFooter,
  SidebarHeader,
  SidebarRail,
} from '@/components/ui/sidebar'
import { NavGroup } from './nav-group'
import type { NavGroup as NavGroupProps } from './types'

export function AppSidebar() {
  const { collapsible, variant } = useLayout()
  const t = useT()
  const cfg = useApiCfg()
  const activeProject = useWorkbenchStore((s) => s.activeProject)
  const activeBranch = useWorkbenchStore((s) => s.activeBranch)
  const setActiveProject = useWorkbenchStore((s) => s.setActiveProject)
  const setActiveBranch = useWorkbenchStore((s) => s.setActiveBranch)

  const projectsQ = useQuery({
    queryKey: ['projects', cfg.baseUrl, cfg.token],
    queryFn: () => api.projects(cfg),
  })
  const gitQ = useQuery({
    queryKey: ['git-status', cfg.baseUrl, cfg.token],
    queryFn: () => api.gitStatus(cfg),
  })
  const projects = projectsQ.data?.projects ?? []
  const currentProj = projects.find((p) => p.id === activeProject) ?? null
  const branches = currentProj?.branches ?? []
  const dirtyCount = totalGitDirtyCount(gitQ.data)
  const isDirty = isGitWorkspaceDirty(gitQ.data)

  const navGroups: NavGroupProps[] = [
    {
      title: t('nav.groupOverview'),
      items: [{ title: t('nav.overview'), url: '/', icon: LayoutGrid }],
    },
    {
      title: t('nav.groupWorkbench'),
      items: [
        { title: t('nav.entities'), url: '/entities', icon: Layers },
        { title: t('nav.files'), url: '/files', icon: FolderTree },
        { title: t('nav.notes'), url: '/notes', icon: NotebookPen },
        { title: t('nav.search'), url: '/search', icon: Search },
      ],
    },
    {
      title: t('nav.groupGraphData'),
      items: [
        { title: t('nav.topology'), url: '/topology', icon: GitBranch },
        { title: t('nav.datasets'), url: '/datasets', icon: Database },
      ],
    },
    {
      title: t('nav.groupOps'),
      items: [
        { title: t('nav.ops'), url: '/ops', icon: Wrench },
        { title: t('nav.settings'), url: '/settings', icon: Settings },
      ],
    },
  ]

  return (
    <Sidebar collapsible={collapsible} variant={variant}>
      <SidebarHeader className='gap-2.5 border-b border-sidebar-border pb-3'>
        <div className='flex items-center gap-2.5 px-2 py-1'>
          <div className='flex size-7 shrink-0 items-center justify-center rounded-md bg-sidebar-primary text-sidebar-primary-foreground'>
            <BookOpen className='size-4' />
          </div>
          <span className='truncate text-sm font-semibold tracking-tight group-data-[collapsible=icon]:hidden'>
            {t('brand')}
          </span>
        </div>
        <div className='space-y-1.5 px-1 group-data-[collapsible=icon]:hidden'>
          {projects.length > 0 && (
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
              <SelectTrigger size='sm' className='w-full text-[13px]' aria-label={t('nav.project')}>
                <FolderGit2 className='size-3.5 shrink-0 text-muted-foreground' />
                <SelectValue placeholder={t('nav.project')} />
              </SelectTrigger>
              <SelectContent>
                {projects.map((p) => (
                  <SelectItem key={p.id} value={p.id} className='text-[13px]'>
                    {p.id}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          )}
          {branches.length > 0 && (
            <Select value={activeBranch} onValueChange={setActiveBranch}>
              <SelectTrigger size='sm' className='w-full text-[13px]' aria-label={t('nav.branch')}>
                <GitBranch className='size-3.5 shrink-0 text-muted-foreground' />
                <SelectValue placeholder={t('nav.branch')} />
              </SelectTrigger>
              <SelectContent>
                {branches.map((b) => (
                  <SelectItem key={b} value={b} className='text-[13px]'>
                    {b}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          )}
        </div>
      </SidebarHeader>
      <SidebarContent>
        {navGroups.map((group) => (
          <NavGroup key={group.title} {...group} />
        ))}
      </SidebarContent>
      <SidebarFooter className='border-t border-sidebar-border p-2 group-data-[collapsible=icon]:hidden'>
        <Link
          to='/ops'
          className='flex items-center gap-2 rounded-md px-2 py-1.5 text-xs transition-colors hover:bg-sidebar-accent hover:text-sidebar-accent-foreground'
        >
          {isDirty ? (
            <>
              <AlertCircle className='size-3.5 shrink-0 text-warn' />
              <span className='truncate text-warn tabular-nums'>
                {t('nav.dirtyFooter', { n: dirtyCount })}
              </span>
            </>
          ) : (
            <>
              <CheckCircle2 className='size-3.5 shrink-0 text-ok' />
              <span className='truncate text-muted-foreground'>{t('nav.cleanFooter')}</span>
            </>
          )}
        </Link>
      </SidebarFooter>
      <SidebarRail />
    </Sidebar>
  )
}
