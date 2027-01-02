import { useMemo, useState } from 'react'
import { useQuery } from '@tanstack/react-query'
import { createFileRoute, useNavigate } from '@tanstack/react-router'
import {
  BookOpen,
  CalendarClock,
  ChevronRight,
  GitFork,
  Lock,
  MapPin,
  Search,
  Sparkles,
  User,
} from 'lucide-react'
import { api } from '@/lib/api'
import type { EntitySummary } from '@/lib/types'
import { useApiCfg, useIsCompactHost, useT, useWorkbenchStore } from '@/stores/workbench-store'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select'
import { Sheet, SheetContent, SheetHeader, SheetTitle } from '@/components/ui/sheet'
import { Skeleton } from '@/components/ui/skeleton'
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from '@/components/ui/table'
import { Main } from '@/components/layout/main'

export const Route = createFileRoute('/_app/entities')({
  component: EntitiesPage,
})

function domainIcon(domain: string) {
  switch (domain) {
    case 'characters':
      return <User className='size-3.5 shrink-0 text-info' />
    case 'locations':
      return <MapPin className='size-3.5 shrink-0 text-ok' />
    case 'events':
      return <CalendarClock className='size-3.5 shrink-0 text-warn' />
    case 'relations':
      return <GitFork className='size-3.5 shrink-0 text-chart-4' />
    case 'mechanics':
      return <BookOpen className='size-3.5 shrink-0 text-muted-foreground' />
    default:
      return <Sparkles className='size-3.5 shrink-0 text-muted-foreground' />
  }
}

function EntitiesPage() {
  const t = useT()
  const cfg = useApiCfg()
  const isCompactHost = useIsCompactHost()
  const navigate = useNavigate()
  const activeProject = useWorkbenchStore((s) => s.activeProject)
  const activeBranch = useWorkbenchStore((s) => s.activeBranch)
  const query = useWorkbenchStore((s) => s.entitiesQuery)
  const setQuery = useWorkbenchStore((s) => s.setEntitiesQuery)
  const setPendingOpenFile = useWorkbenchStore((s) => s.setPendingOpenFile)
  const [domainFilter, setDomainFilter] = useState('all')
  const [sortDir, setSortDir] = useState<'asc' | 'desc'>('asc')
  const [selected, setSelected] = useState<EntitySummary | null>(null)

  const entitiesQ = useQuery({
    queryKey: ['entities', cfg.baseUrl, cfg.token, activeProject, activeBranch],
    queryFn: () => api.entities(cfg, activeProject, activeBranch),
    enabled: Boolean(activeProject),
  })
  const locksQ = useQuery({
    queryKey: ['locks', cfg.baseUrl, cfg.token, activeProject],
    queryFn: () => api.locks(cfg, activeProject),
    enabled: Boolean(activeProject),
  })

  const entities = entitiesQ.data?.entities ?? []
  const locks = locksQ.data?.ledger.locks ?? []
  const domains = useMemo(() => [...new Set(entities.map((e) => e.domain))].sort(), [entities])

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase()
    const list = entities.filter((e) => {
      if (domainFilter !== 'all' && e.domain !== domainFilter) return false
      if (!q) return true
      return (
        e.id.toLowerCase().includes(q) ||
        e.display_name.toLowerCase().includes(q) ||
        e.domain.toLowerCase().includes(q) ||
        e.sources.some((s) => s.toLowerCase().includes(q))
      )
    })
    return [...list].sort((a, b) =>
      sortDir === 'asc'
        ? a.display_name.localeCompare(b.display_name)
        : b.display_name.localeCompare(a.display_name),
    )
  }, [entities, domainFilter, query, sortDir])

  function locksFor(ent: EntitySummary) {
    return locks.filter((l) => ent.sources.some((s) => s.endsWith(l.file)))
  }

  function openSource(src: string) {
    setPendingOpenFile(src)
    setSelected(null)
    void navigate({ to: '/files' })
  }

  return (
    <Main className='flex min-h-0 flex-1 flex-col gap-4 p-4 md:p-6'>
      <div className='flex flex-wrap items-center justify-between gap-2'>
        <div>
          <h1 className='text-2xl font-semibold tracking-tight'>{t('entities.title')}</h1>
          <p className='mt-0.5 text-[13px] text-muted-foreground tabular-nums'>
            {activeBranch} · {t('entities.countOf', { shown: filtered.length, total: entities.length })}
          </p>
        </div>
      </div>

      <div className='flex flex-wrap items-center gap-2'>
        <div className='relative min-w-[180px] flex-1 max-w-md'>
          <Search className='pointer-events-none absolute start-2.5 top-1/2 size-4 -translate-y-1/2 text-muted-foreground' />
          <Input
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder={t('common.searchPlaceholder')}
            className='ps-8'
          />
        </div>
        <Select value={domainFilter} onValueChange={setDomainFilter}>
          <SelectTrigger className='w-36 sm:w-40' aria-label={t('entities.domain')}>
            <SelectValue placeholder={t('common.all')} />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value='all'>{t('common.all')}</SelectItem>
            {domains.map((d) => (
              <SelectItem key={d} value={d}>
                {d}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
        <Button size='sm' variant='outline' onClick={() => setSortDir((d) => (d === 'asc' ? 'desc' : 'asc'))}>
          {sortDir === 'asc' ? 'A → Z' : 'Z → A'}
        </Button>
      </div>

      {entitiesQ.isLoading ? (
        <div className='space-y-2'>
          {Array.from({ length: 6 }).map((_, i) => (
            <Skeleton key={i} className='h-12 w-full' />
          ))}
        </div>
      ) : entitiesQ.isError ? (
        <div className='rounded-lg border border-destructive/40 p-6 text-center text-sm text-destructive'>
          {entitiesQ.error instanceof Error ? entitiesQ.error.message : t('errors.network')}
          <div className='mt-3'>
            <Button size='sm' variant='outline' onClick={() => void entitiesQ.refetch()}>
              {t('common.retry')}
            </Button>
          </div>
        </div>
      ) : filtered.length === 0 ? (
        <div className='rounded-lg border border-border p-10 text-center text-sm text-muted-foreground'>
          {t('entities.noMatches')}
        </div>
      ) : (
        <>
          {/* Compact card list for mobile 390px and narrow embedded hosts (zero clipped columns!) */}
          <div className={isCompactHost ? 'space-y-2' : 'space-y-2 md:hidden'}>
            {filtered.map((ent) => {
              const entLocks = locksFor(ent)
              return (
                <button
                  key={`${ent.domain}-${ent.id}`}
                  type='button'
                  onClick={() => setSelected(ent)}
                  className='flex w-full items-center gap-3 rounded-lg border border-border bg-card p-3 text-start transition-colors hover:bg-accent/50'
                >
                  <div className='min-w-0 flex-1 space-y-1'>
                    <div className='truncate text-sm font-medium'>{ent.display_name}</div>
                    <div className='flex flex-wrap items-center gap-2 text-xs text-muted-foreground'>
                      <span className='inline-flex items-center gap-1'>
                        {domainIcon(ent.domain)}
                        {ent.domain}
                      </span>
                      <span>·</span>
                      <span className='tabular-nums'>
                        {t('entities.layers')}: {ent.sources.length}
                      </span>
                      {entLocks.length > 0 && (
                        <Badge variant='outline' className='border-warn/50 px-1.5 py-0 text-[13px] text-warn'>
                          <Lock className='size-3' />
                          {entLocks.length}
                        </Badge>
                      )}
                    </div>
                  </div>
                  <ChevronRight className='size-4 shrink-0 text-muted-foreground' />
                </button>
              )
            })}
          </div>

          {/* Full table on desktop viewports */}
          {!isCompactHost && (
            <div className='hidden overflow-x-auto rounded-lg border border-border bg-card md:block'>
              <Table>
                <TableHeader>
                  <TableRow>
                    <TableHead>{t('entities.name')}</TableHead>
                    <TableHead>{t('entities.id')}</TableHead>
                    <TableHead>{t('entities.domain')}</TableHead>
                    <TableHead className='text-end'>{t('entities.layers')}</TableHead>
                    <TableHead>{t('entities.lockStatus')}</TableHead>
                  </TableRow>
                </TableHeader>
                <TableBody>
                  {filtered.map((ent) => {
                    const entLocks = locksFor(ent)
                    return (
                      <TableRow
                        key={`${ent.domain}-${ent.id}`}
                        className='cursor-pointer'
                        onClick={() => setSelected(ent)}
                      >
                        <TableCell className='font-medium'>{ent.display_name}</TableCell>
                        <TableCell className='text-[13px] text-muted-foreground'>{ent.id}</TableCell>
                        <TableCell>
                          <span className='inline-flex items-center gap-1.5 text-[13px]'>
                            {domainIcon(ent.domain)}
                            {ent.domain}
                          </span>
                        </TableCell>
                        <TableCell className='text-end tabular-nums'>{ent.sources.length}</TableCell>
                        <TableCell>
                          {entLocks.length > 0 ? (
                            <Badge variant='outline' className='border-warn/50 text-warn'>
                              <Lock className='size-3' />
                              {entLocks.length}
                            </Badge>
                          ) : (
                            <span className='text-xs text-muted-foreground'>—</span>
                          )}
                        </TableCell>
                      </TableRow>
                    )
                  })}
                </TableBody>
              </Table>
            </div>
          )}
        </>
      )}

      <Sheet open={Boolean(selected)} onOpenChange={(o) => !o && setSelected(null)}>
        <SheetContent className='w-full sm:max-w-md'>
          {selected && (
            <>
              <SheetHeader>
                <SheetTitle>{selected.display_name}</SheetTitle>
                <div className='flex flex-wrap items-center gap-1.5 text-[13px] text-muted-foreground'>
                  <Badge variant='secondary'>{selected.domain}</Badge>
                  <span>{selected.id}</span>
                </div>
              </SheetHeader>
              <div className='mt-6 space-y-5 px-4'>
                <div>
                  <h3 className='mb-2 text-xs font-medium text-muted-foreground'>{t('entities.sources')}</h3>
                  <div className='space-y-1.5'>
                    {selected.sources.map((src) => (
                      <div key={src} className='flex items-center justify-between gap-2 rounded-md border border-border p-2.5'>
                        <span className='min-w-0 flex-1 truncate text-[13px]' title={src}>
                          {src}
                        </span>
                        <Button size='sm' variant='secondary' className='h-7 shrink-0 text-xs' onClick={() => openSource(src)}>
                          {t('entities.openSource')}
                        </Button>
                      </div>
                    ))}
                  </div>
                </div>
                <div>
                  <h3 className='mb-2 text-xs font-medium text-muted-foreground'>{t('entities.locks')}</h3>
                  {locksFor(selected).length === 0 ? (
                    <p className='text-xs text-muted-foreground'>{t('entities.noLocks')}</p>
                  ) : (
                    <div className='space-y-2'>
                      {locksFor(selected).map((lk) => (
                        <div key={lk.id} className='rounded-md border border-warn/40 bg-warn/5 p-2.5 text-xs'>
                          <div className='flex items-center gap-1.5 font-medium text-warn'>
                            <Lock className='size-3.5' />
                            {lk.id}
                          </div>
                          <div className='mt-1 text-muted-foreground'>{lk.selector}</div>
                        </div>
                      ))}
                    </div>
                  )}
                </div>
              </div>
            </>
          )}
        </SheetContent>
      </Sheet>
    </Main>
  )
}
