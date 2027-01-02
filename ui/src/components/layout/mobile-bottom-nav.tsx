import { Link, useLocation } from '@tanstack/react-router'
import { FolderTree, GitBranch, Layers, LayoutGrid, Menu } from 'lucide-react'
import { cn } from '@/lib/utils'
import { useSidebar } from '@/components/ui/sidebar'
import { useIsCompactHost, useT } from '@/stores/workbench-store'

export function MobileBottomNav() {
  const t = useT()
  const isCompactHost = useIsCompactHost()
  const { setOpenMobile } = useSidebar()
  const pathname = useLocation({ select: (loc) => loc.pathname })

  // Embedded narrow hosts (e.g. VS Code sidebar) provide their own compact top bar.
  if (isCompactHost) return null

  const tabs = [
    { to: '/', label: t('nav.shortOverview'), icon: LayoutGrid, active: pathname === '/' },
    { to: '/files', label: t('nav.shortFiles'), icon: FolderTree, active: pathname.startsWith('/files') },
    { to: '/entities', label: t('nav.shortEntities'), icon: Layers, active: pathname.startsWith('/entities') },
    { to: '/topology', label: t('nav.shortTopology'), icon: GitBranch, active: pathname.startsWith('/topology') },
  ] as const

  return (
    <nav
      aria-label='Mobile navigation'
      className='fixed inset-x-0 bottom-0 z-40 flex h-14 items-stretch border-t border-border bg-sidebar pb-[env(safe-area-inset-bottom)] md:hidden'
    >
      {tabs.map((item) => (
        <Link
          key={item.to}
          to={item.to}
          className={cn(
            'flex flex-1 flex-col items-center justify-center gap-0.5 text-[13px] font-medium transition-colors',
            item.active ? 'text-primary' : 'text-muted-foreground hover:text-foreground',
          )}
        >
          <item.icon className='size-4' />
          <span className='truncate'>{item.label}</span>
        </Link>
      ))}
      <button
        type='button'
        onClick={() => setOpenMobile(true)}
        className='flex flex-1 flex-col items-center justify-center gap-0.5 text-[13px] font-medium text-muted-foreground transition-colors hover:text-foreground'
      >
        <Menu className='size-4' />
        <span className='truncate'>{t('nav.more')}</span>
      </button>
    </nav>
  )
}
