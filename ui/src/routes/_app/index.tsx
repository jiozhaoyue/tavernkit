import { useState } from 'react'
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { createFileRoute, Link } from '@tanstack/react-router'
import {
  AlertTriangle,
  CheckCircle2,
  Copy,
  FolderGit2,
  FolderTree,
  GitBranch,
  GitCompareArrows,
  Layers,
  Play,
  Send,
  ShieldAlert,
} from 'lucide-react'
import { toast } from 'sonner'
import { api } from '@/lib/api'
import { isGitWorkspaceDirty, totalGitDirtyCount, type CompileMode } from '@/lib/types'
import { useApiCfg, useT, useWorkbenchStore } from '@/stores/workbench-store'
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select'
import { Skeleton } from '@/components/ui/skeleton'
import { Textarea } from '@/components/ui/textarea'
import { Main } from '@/components/layout/main'

export const Route = createFileRoute('/_app/')({
  component: OverviewPage,
})

function OverviewPage() {
  const t = useT()
  const cfg = useApiCfg()
  const qc = useQueryClient()
  const activeProject = useWorkbenchStore((s) => s.activeProject)
  const activeBranch = useWorkbenchStore((s) => s.activeBranch)
  const setActiveProject = useWorkbenchStore((s) => s.setActiveProject)
  const setActiveBranch = useWorkbenchStore((s) => s.setActiveBranch)
  const [noteText, setNoteText] = useState('')
  const [buildMode, setBuildMode] = useState<CompileMode>('layered')
  const [diffFrom, setDiffFrom] = useState('')

  const healthQ = useQuery({ queryKey: ['health', cfg.baseUrl, cfg.token], queryFn: () => api.health(cfg) })
  const projectsQ = useQuery({ queryKey: ['projects', cfg.baseUrl, cfg.token], queryFn: () => api.projects(cfg) })
  const gitQ = useQuery({ queryKey: ['git-status', cfg.baseUrl, cfg.token], queryFn: () => api.gitStatus(cfg) })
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
  const checkQ = useQuery({
    queryKey: ['check', cfg.baseUrl, cfg.token, activeProject],
    queryFn: () => api.check(cfg, activeProject),
    enabled: Boolean(activeProject),
  })

  const activeProjObj = (projectsQ.data?.projects ?? []).find((p) => p.id === activeProject)
  const branchOptions = activeProjObj?.branches ?? []
  const fallbackFrom = branchOptions.find((b) => b !== activeBranch) ?? ''
  const resolvedDiffFrom =
    diffFrom && branchOptions.includes(diffFrom) && diffFrom !== activeBranch ? diffFrom : fallbackFrom

  const diffQ = useQuery({
    queryKey: ['diff', cfg.baseUrl, cfg.token, activeProject, resolvedDiffFrom, activeBranch],
    queryFn: () => api.diff(cfg, activeProject, resolvedDiffFrom, activeBranch),
    enabled: Boolean(activeProject && resolvedDiffFrom && activeBranch && resolvedDiffFrom !== activeBranch),
  })

  const buildMut = useMutation({
    mutationFn: () =>
      api.build(cfg, activeProject, activeBranch, `.runtime/ui-builds/${activeProject}/${activeBranch}`, buildMode),
    onSuccess: (res) => {
      toast.success(t('overview.buildDone', { dir: String(res.out_dir ?? 'dist') }))
    },
    onError: (err) => toast.error(err instanceof Error ? err.message : String(err)),
  })

  const captureMut = useMutation({
    mutationFn: () => api.captureNote(cfg, activeProject, noteText),
    onSuccess: () => {
      setNoteText('')
      toast.success(t('overview.captureOk'))
      void qc.invalidateQueries({ queryKey: ['quick-notes'] })
    },
    onError: (err) => toast.error(err instanceof Error ? err.message : String(err)),
  })

  const projects = projectsQ.data?.projects ?? []
  const violations = locksQ.data?.violations ?? []
  const checkErrors = checkQ.data?.errors ?? []
  const checkWarnings = checkQ.data?.warnings ?? []
  const isDirty = isGitWorkspaceDirty(gitQ.data)
  const dirtyCount = totalGitDirtyCount(gitQ.data)
  const readOnly = Boolean(healthQ.data?.read_only)

  async function copyPath(p: string) {
    try {
      await navigator.clipboard.writeText(p)
      toast.success(t('overview.copiedPath'))
    } catch {
      toast.error(p)
    }
  }

  return (
    <Main className='space-y-5 p-4 md:p-6'>
      <div className='flex flex-wrap items-start justify-between gap-3'>
        <div className='min-w-0'>
          <h1 className='text-2xl font-semibold tracking-tight'>{t('overview.title')}</h1>
          <p className='mt-0.5 text-sm text-muted-foreground'>{t('overview.subtitle')}</p>
        </div>
        <div className='flex flex-wrap items-center gap-2'>
          <Button
            size='sm'
            variant='outline'
            disabled={!activeProject || checkQ.isFetching}
            onClick={() => void checkQ.refetch()}
          >
            <CheckCircle2 className='size-4' />
            {t('overview.checkBtn')}
          </Button>
          <Select value={buildMode} onValueChange={(v) => setBuildMode(v as CompileMode)}>
            <SelectTrigger size='sm' className='w-36 text-[13px]' aria-label={t('overview.buildMode')}>
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value='layered' className='text-[13px]'>
                {t('overview.buildLayered')}
              </SelectItem>
              <SelectItem value='merged' className='text-[13px]'>
                {t('overview.buildMerged')}
              </SelectItem>
            </SelectContent>
          </Select>
          <Button
            size='sm'
            disabled={!activeProject || buildMut.isPending || readOnly}
            onClick={() => buildMut.mutate()}
          >
            <Play className='size-4' />
            {t('overview.buildBtn')}
          </Button>
        </div>
      </div>

      {/* KPI cards: proportional Inter + tabular-nums (clean 0 without slash) */}
      <div className='grid gap-3 sm:grid-cols-2 lg:grid-cols-4'>
        <Card>
          <CardHeader className='flex flex-row items-center justify-between pb-1.5'>
            <CardDescription className='text-[13px]'>{t('overview.projectsCard')}</CardDescription>
            <FolderGit2 className='size-4 text-muted-foreground' />
          </CardHeader>
          <CardContent>
            {projectsQ.isLoading ? (
              <Skeleton className='h-8 w-16' />
            ) : (
              <div className='text-2xl font-semibold tabular-nums'>{projects.length}</div>
            )}
            <p className='mt-1 text-xs text-muted-foreground tabular-nums'>
              {healthQ.data ? `${t('overview.apiInfo')} ${healthQ.data.version}` : t('common.offline')}
            </p>
          </CardContent>
        </Card>

        <Card>
          <CardHeader className='flex flex-row items-center justify-between pb-1.5'>
            <CardDescription className='text-[13px]'>{t('overview.entitiesCard')}</CardDescription>
            <Layers className='size-4 text-muted-foreground' />
          </CardHeader>
          <CardContent>
            {entitiesQ.isLoading ? (
              <Skeleton className='h-8 w-16' />
            ) : (
              <div className='text-2xl font-semibold tabular-nums'>{entitiesQ.data?.count ?? 0}</div>
            )}
            <p className='mt-1 truncate text-xs text-muted-foreground'>
              {activeBranch}
            </p>
          </CardContent>
        </Card>

        <Card>
          <CardHeader className='flex flex-row items-center justify-between pb-1.5'>
            <CardDescription className='text-[13px]'>{t('overview.locksCard')}</CardDescription>
            <ShieldAlert className={`size-4 ${violations.length > 0 ? 'text-destructive' : 'text-ok'}`} />
          </CardHeader>
          <CardContent>
            <div className={`text-2xl font-semibold tabular-nums ${violations.length > 0 ? 'text-destructive' : ''}`}>
              {violations.length}
            </div>
            <p className='mt-1 text-xs text-muted-foreground'>
              {violations.length === 0 ? t('overview.noViolations') : `${checkErrors.length} ${t('common.errors')}`}
            </p>
          </CardContent>
        </Card>

        <Link to='/ops' className='block rounded-xl focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring'>
          <Card className='h-full transition-colors hover:bg-accent/30'>
            <CardHeader className='flex flex-row items-center justify-between pb-1.5'>
              <CardDescription className='text-[13px]'>{t('overview.gitCard')}</CardDescription>
              <GitBranch className={`size-4 ${isDirty ? 'text-warn' : 'text-ok'}`} />
            </CardHeader>
            <CardContent>
              <div className={`text-lg font-semibold ${isDirty ? 'text-warn' : ''}`}>
                {gitQ.isLoading ? <Skeleton className='h-7 w-20' /> : isDirty ? t('overview.dirty') : t('overview.clean')}
              </div>
              <p className='mt-1 text-xs text-muted-foreground tabular-nums'>
                {isDirty ? `${t('overview.changedCount', { n: dirtyCount })} · ` : ''}
                {t('overview.submodulesCount', { n: gitQ.data?.submodules.length ?? 0 })}
              </p>
            </CardContent>
          </Card>
        </Link>
      </div>

      {/* Conditional anomaly alerts */}
      {(checkErrors.length > 0 || checkWarnings.length > 0 || violations.length > 0) && (
        <Alert variant={checkErrors.length > 0 || violations.length > 0 ? 'destructive' : 'default'}>
          <AlertTriangle className='size-4' />
          <AlertTitle>{t('overview.checkResult')}</AlertTitle>
          <AlertDescription className='mt-1 space-y-1 text-xs'>
            <div>
              {t('common.errors')}: {checkErrors.length} · {t('common.warnings')}: {checkWarnings.length} · {t('common.violations')}: {violations.length}
            </div>
            {violations.slice(0, 3).map((v) => (
              <div key={v.id}>
                {v.id}: {v.file} ({v.message})
              </div>
            ))}
          </AlertDescription>
        </Alert>
      )}

      {/* Projects grid + quick capture */}
      <div className='grid gap-4 lg:grid-cols-3'>
        <Card className='min-w-0 lg:col-span-2'>
          <CardHeader className='pb-3'>
            <CardTitle className='text-base'>{t('overview.projectsCard')}</CardTitle>
          </CardHeader>
          <CardContent className='grid min-w-0 gap-3 sm:grid-cols-2'>
            {projectsQ.isLoading &&
              Array.from({ length: 4 }).map((_, i) => <Skeleton key={i} className='h-24 w-full' />)}
            {projects.map((p) => {
              const selected = p.id === activeProject
              return (
                <div
                  key={p.id}
                  onClick={() => {
                    setActiveProject(p.id)
                    if (p.branches.length) {
                      setActiveBranch(p.branches.includes('main') ? 'main' : p.branches[0])
                    }
                  }}
                  role='button'
                  tabIndex={0}
                  onKeyDown={(e) => {
                    if (e.key === 'Enter' || e.key === ' ') {
                      setActiveProject(p.id)
                    }
                  }}
                  className={`min-w-0 rounded-lg border p-3.5 transition-colors hover:bg-accent/50 ${
                    selected ? 'border-ring bg-accent/40' : 'border-border'
                  }`}
                >
                  <div className='flex items-center justify-between gap-2'>
                    <span className='truncate text-sm font-semibold'>{p.id}</span>
                    <div className='flex shrink-0 items-center gap-1'>
                      {p.rating === 'nsfw' && (
                        <Badge variant='outline' className='border-warn/50 px-1.5 py-0 text-[13px] text-warn'>
                          NSFW
                        </Badge>
                      )}
                      <Button
                        size='icon'
                        variant='ghost'
                        className='size-6 text-muted-foreground hover:text-foreground'
                        title={`${t('overview.copyPath')}: ${p.path}`}
                        aria-label={`${t('overview.copyPath')} ${p.id}`}
                        onClick={(e) => {
                          e.stopPropagation()
                          void copyPath(p.path)
                        }}
                      >
                        <Copy className='size-3' />
                      </Button>
                    </div>
                  </div>
                  <div className='mt-1.5 flex flex-wrap items-center gap-2 text-xs text-muted-foreground tabular-nums'>
                    <span>{t('overview.branchCount', { n: p.branches.length })}</span>
                    {p.depends_on.length > 0 && (
                      <>
                        <span>·</span>
                        <span>{t('overview.depCount', { n: p.depends_on.length })}</span>
                      </>
                    )}
                    {p.git && (
                      <Badge variant='secondary' className='px-1.5 py-0 text-[13px]'>
                        Git
                      </Badge>
                    )}
                  </div>
                  <div className='mt-3 flex flex-wrap items-center gap-1.5'>
                    <Button asChild size='sm' variant='secondary' className='h-7 px-2.5 text-xs'>
                      <Link to='/entities'>{t('overview.openEntities')}</Link>
                    </Button>
                    <Button asChild size='sm' variant='ghost' className='h-7 px-2.5 text-xs'>
                      <Link to='/files'>
                        <FolderTree className='size-3.5' />
                        {t('overview.openFiles')}
                      </Link>
                    </Button>
                  </div>
                </div>
              )
            })}
          </CardContent>
        </Card>

        <Card className='min-w-0'>
          <CardHeader className='pb-3'>
            <CardTitle className='text-base'>{t('overview.quickCaptureTitle')}</CardTitle>
            <CardDescription className='text-xs'>{activeProject || '—'}</CardDescription>
          </CardHeader>
          <CardContent className='space-y-3'>
            <form
              className='space-y-2.5'
              onSubmit={(e) => {
                e.preventDefault()
                if (noteText.trim() && activeProject) captureMut.mutate()
              }}
            >
              <Textarea
                rows={4}
                value={noteText}
                onChange={(e) => setNoteText(e.target.value)}
                placeholder={t('overview.quickCapturePlaceholder')}
                disabled={!activeProject || readOnly}
                className='resize-none text-[13px]'
              />
              <Button
                type='submit'
                size='sm'
                className='w-full'
                disabled={!noteText.trim() || !activeProject || captureMut.isPending || readOnly}
              >
                <Send className='size-3.5' />
                {t('overview.quickCaptureBtn')}
              </Button>
            </form>
            {readOnly && (
              <p className='text-[13px] text-muted-foreground'>{t('files.readOnlyNotice')}</p>
            )}
          </CardContent>
        </Card>
      </div>

      {/* Live branch diff summary wired to GET /api/v1/projects/{project}/diff */}
      <Card className='min-w-0'>
        <CardHeader className='flex flex-row flex-wrap items-center justify-between gap-2 pb-3'>
          <div className='flex items-center gap-2'>
            <GitCompareArrows className='size-4 text-info' />
            <CardTitle className='text-base'>{t('overview.diffTitle')}</CardTitle>
          </div>
          {branchOptions.length > 1 && (
            <div className='flex flex-wrap items-center gap-2 text-[13px]'>
              <Select value={resolvedDiffFrom} onValueChange={setDiffFrom}>
                <SelectTrigger size='sm' className='w-40 text-[13px]' aria-label={t('overview.diffFrom')}>
                  <SelectValue placeholder={t('overview.diffFrom')} />
                </SelectTrigger>
                <SelectContent>
                  {branchOptions
                    .filter((b) => b !== activeBranch)
                    .map((b) => (
                      <SelectItem key={b} value={b} className='text-[13px]'>
                        {b}
                      </SelectItem>
                    ))}
                </SelectContent>
              </Select>
              <span className='text-muted-foreground'>→</span>
              <Badge variant='secondary'>{activeBranch}</Badge>
            </div>
          )}
        </CardHeader>
        <CardContent className='text-[13px]'>
          {branchOptions.length < 2 ? (
            <p className='text-muted-foreground'>{t('overview.diffNeedTwoBranches')}</p>
          ) : diffQ.isLoading ? (
            <Skeleton className='h-14 w-full' />
          ) : diffQ.isError ? (
            <p className='text-destructive'>
              {diffQ.error instanceof Error ? diffQ.error.message : t('errors.network')}
            </p>
          ) : diffQ.data ? (
            <div className='space-y-3'>
              <div className='flex flex-wrap items-center gap-2 tabular-nums'>
                <Badge variant='outline' className='border-ok/50 text-ok'>
                  {t('overview.diffAdded')} +{diffQ.data.added_count}
                </Badge>
                <Badge variant='outline' className='border-destructive/50 text-destructive'>
                  {t('overview.diffRemoved')} -{diffQ.data.removed_count}
                </Badge>
                <Badge variant='outline' className='border-warn/50 text-warn'>
                  {t('overview.diffChanged')} ~{diffQ.data.changed_count}
                </Badge>
              </div>
              {diffQ.data.added_count === 0 &&
              diffQ.data.removed_count === 0 &&
              diffQ.data.changed_count === 0 ? (
                <p className='text-muted-foreground'>{t('overview.diffEmpty')}</p>
              ) : (
                <div className='grid gap-2 sm:grid-cols-2 lg:grid-cols-3'>
                  {[
                    ...diffQ.data.added.slice(0, 6).map((item) => ({ kind: 'add' as const, item })),
                    ...diffQ.data.changed.slice(0, 6).map((item) => ({ kind: 'chg' as const, item })),
                    ...diffQ.data.removed.slice(0, 6).map((item) => ({ kind: 'rem' as const, item })),
                  ]
                    .slice(0, 9)
                    .map(({ kind, item }) => (
                      <div
                        key={`${kind}:${item.key}`}
                        className='flex min-w-0 items-center justify-between gap-2 rounded-md border border-border px-2.5 py-1.5'
                      >
                        <span className='min-w-0 truncate font-medium'>{item.display_name}</span>
                        <Badge
                          variant='outline'
                          className={
                            kind === 'add'
                              ? 'shrink-0 border-ok/50 text-ok'
                              : kind === 'rem'
                                ? 'shrink-0 border-destructive/50 text-destructive'
                                : 'shrink-0 border-warn/50 text-warn'
                          }
                        >
                          {kind === 'add'
                            ? t('overview.diffAdded')
                            : kind === 'rem'
                              ? t('overview.diffRemoved')
                              : t('overview.diffChanged')}
                        </Badge>
                      </div>
                    ))}
                </div>
              )}
            </div>
          ) : null}
        </CardContent>
      </Card>
    </Main>
  )
}
