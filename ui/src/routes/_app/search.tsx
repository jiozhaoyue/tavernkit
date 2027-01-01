import { useMemo, useState } from 'react'
import { useMutation, useQuery } from '@tanstack/react-query'
import { createFileRoute, useNavigate } from '@tanstack/react-router'
import { Database, FileText, Search } from 'lucide-react'
import { toast } from 'sonner'
import { api } from '@/lib/api'
import { useApiCfg, useT, useWorkbenchStore } from '@/stores/workbench-store'
import { Button } from '@/components/ui/button'
import { Card, CardContent } from '@/components/ui/card'
import { Input } from '@/components/ui/input'
import { Skeleton } from '@/components/ui/skeleton'
import { Main } from '@/components/layout/main'

export const Route = createFileRoute('/_app/search')({
  component: SearchPage,
})

function SearchPage() {
  const t = useT()
  const cfg = useApiCfg()
  const navigate = useNavigate()
  const activeProject = useWorkbenchStore((s) => s.activeProject)
  const activeBranch = useWorkbenchStore((s) => s.activeBranch)
  const setPendingOpenFile = useWorkbenchStore((s) => s.setPendingOpenFile)
  const [draftQ, setDraftQ] = useState('')
  const [submittedQ, setSubmittedQ] = useState('')

  const healthQ = useQuery({ queryKey: ['health', cfg.baseUrl, cfg.token], queryFn: () => api.health(cfg) })
  const entitiesQ = useQuery({
    queryKey: ['entities', cfg.baseUrl, cfg.token, activeProject, activeBranch],
    queryFn: () => api.entities(cfg, activeProject, activeBranch),
    enabled: Boolean(activeProject),
  })
  const searchQ = useQuery({
    queryKey: ['fts-search', cfg.baseUrl, cfg.token, submittedQ],
    queryFn: () => api.search(cfg, submittedQ, 50),
    enabled: Boolean(submittedQ.trim()),
  })

  const readOnly = Boolean(healthQ.data?.read_only)

  const rebuildMut = useMutation({
    mutationFn: () => api.rebuildIndex(cfg, activeProject, activeBranch),
    onSuccess: (res) => toast.success(t('search.rebuilt', { n: res.indexed })),
    onError: (err) => toast.error(err instanceof Error ? err.message : String(err)),
  })

  const sampleChips = useMemo(() => {
    const names = (entitiesQ.data?.entities ?? [])
      .map((e) => e.display_name.trim())
      .filter((s) => s.length >= 2 && s.length <= 24)
    const unique = [...new Set(names)].slice(0, 3)
    return unique.length > 0 ? unique : ['main', 'base', 'event']
  }, [entitiesQ.data?.entities])

  const hits = searchQ.data?.hits ?? []

  function runSample(term: string) {
    setDraftQ(term)
    setSubmittedQ(term)
  }

  return (
    <Main className='space-y-4 p-4 md:p-6'>
      <div className='flex flex-wrap items-center justify-between gap-2'>
        <div className='min-w-0'>
          <h1 className='text-2xl font-semibold tracking-tight'>{t('search.title')}</h1>
          <p className='mt-0.5 truncate text-[13px] text-muted-foreground'>
            {activeProject || '—'} · {activeBranch}
          </p>
        </div>
        <Button
          size='sm'
          variant='outline'
          disabled={readOnly || !activeProject || rebuildMut.isPending}
          onClick={() => rebuildMut.mutate()}
        >
          <Database className='size-4' />
          {t('search.rebuildBtn')}
        </Button>
      </div>

      <form
        className='flex flex-col gap-2 sm:flex-row'
        onSubmit={(e) => {
          e.preventDefault()
          setSubmittedQ(draftQ.trim())
        }}
      >
        <div className='relative min-w-0 flex-1'>
          <Search className='pointer-events-none absolute start-2.5 top-1/2 size-4 -translate-y-1/2 text-muted-foreground' />
          <Input
            value={draftQ}
            onChange={(e) => setDraftQ(e.target.value)}
            placeholder={t('search.placeholder')}
            className='ps-8'
          />
        </div>
        <Button type='submit' disabled={!draftQ.trim()}>
          {t('search.searchBtn')}
        </Button>
      </form>

      {!submittedQ ? (
        <Card>
          <CardContent className='space-y-4 p-6'>
            <div className='flex items-start gap-3'>
              <Search className='mt-0.5 size-5 shrink-0 text-muted-foreground' />
              <div className='min-w-0 space-y-1'>
                <p className='text-sm font-medium'>{t('search.idleHint')}</p>
                {readOnly && (
                  <p className='text-[13px] text-muted-foreground'>{t('files.readOnlyNotice')}</p>
                )}
              </div>
            </div>
            <div className='flex flex-wrap items-center gap-2'>
              <span className='text-[13px] text-muted-foreground'>{t('search.sampleQueries')}:</span>
              {sampleChips.map((chip) => (
                <Button
                  key={chip}
                  size='sm'
                  variant='secondary'
                  className='h-7 text-xs'
                  onClick={() => runSample(chip)}
                >
                  {chip}
                </Button>
              ))}
            </div>
          </CardContent>
        </Card>
      ) : searchQ.isLoading ? (
        <div className='space-y-2'>
          {Array.from({ length: 5 }).map((_, i) => (
            <Skeleton key={i} className='h-16 w-full' />
          ))}
        </div>
      ) : searchQ.isError ? (
        <div className='rounded-lg border border-destructive/40 p-6 text-center text-[13px] text-destructive'>
          {searchQ.error instanceof Error ? searchQ.error.message : t('errors.network')}
          <div className='mt-3'>
            <Button size='sm' variant='outline' onClick={() => void searchQ.refetch()}>
              {t('common.retry')}
            </Button>
          </div>
        </div>
      ) : hits.length === 0 ? (
        <div className='rounded-lg border border-border p-10 text-center text-[13px] text-muted-foreground'>
          {t('search.noHits')}
        </div>
      ) : (
        <div className='space-y-2'>
          <div className='text-[13px] text-muted-foreground tabular-nums'>
            {t('search.hitsCount', { n: hits.length })}
          </div>
          {hits.map((hit, idx) => {
            const filePath = hit.path ?? hit.file ?? ''
            return (
              <Card key={`${filePath}-${idx}`} className='min-w-0'>
                <CardContent className='flex flex-col gap-3 p-4 sm:flex-row sm:items-start sm:justify-between'>
                  <div className='min-w-0 flex-1 space-y-1'>
                    <div className='flex items-center gap-2'>
                      <FileText className='size-4 shrink-0 text-muted-foreground' />
                      <span className='truncate text-sm font-medium'>
                        {hit.title ?? hit.entity_id ?? filePath}
                      </span>
                    </div>
                    {filePath && (
                      <div className='truncate text-[13px] text-muted-foreground' title={filePath}>
                        {filePath}
                      </div>
                    )}
                    {hit.snippet && (
                      <p className='break-words text-[13px] text-muted-foreground'>{hit.snippet}</p>
                    )}
                  </div>
                  {filePath && (
                    <Button
                      size='sm'
                      variant='secondary'
                      className='shrink-0 self-start'
                      onClick={() => {
                        setPendingOpenFile(filePath)
                        void navigate({ to: '/files' })
                      }}
                    >
                      {t('search.openInFiles')}
                    </Button>
                  )}
                </CardContent>
              </Card>
            )
          })}
        </div>
      )}
    </Main>
  )
}
