import { useState } from 'react'
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { createFileRoute } from '@tanstack/react-router'
import {
  Archive,
  CheckCircle2,
  ChevronDown,
  ChevronRight,
  GitBranch,
  RefreshCw,
  ShieldAlert,
  XCircle,
} from 'lucide-react'
import { toast } from 'sonner'
import { api } from '@/lib/api'
import { isGitWorkspaceDirty, totalGitDirtyCount } from '@/lib/types'
import { useApiCfg, useT } from '@/stores/workbench-store'
import { Alert, AlertDescription } from '@/components/ui/alert'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card'
import { Label } from '@/components/ui/label'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select'
import { Skeleton } from '@/components/ui/skeleton'
import { Switch } from '@/components/ui/switch'
import { ConfirmDialog } from '@/components/confirm-dialog'
import { Main } from '@/components/layout/main'

export const Route = createFileRoute('/_app/ops')({
  component: OpsPage,
})

function OpsPage() {
  const t = useT()
  const cfg = useApiCfg()
  const qc = useQueryClient()
  const [selectedRemote, setSelectedRemote] = useState('')
  const [dryRun, setDryRun] = useState(true)
  const [confirmOpen, setConfirmOpen] = useState(false)
  const [expandedRepos, setExpandedRepos] = useState<Record<string, boolean>>({})

  const healthQ = useQuery({ queryKey: ['health', cfg.baseUrl, cfg.token], queryFn: () => api.health(cfg) })
  const wsQ = useQuery({ queryKey: ['workspace', cfg.baseUrl, cfg.token], queryFn: () => api.workspace(cfg) })
  const skillsQ = useQuery({ queryKey: ['skills', cfg.baseUrl, cfg.token], queryFn: () => api.skills(cfg) })
  const gitQ = useQuery({ queryKey: ['git-status', cfg.baseUrl, cfg.token], queryFn: () => api.gitStatus(cfg) })

  const readOnly = Boolean(healthQ.data?.read_only)
  const remoteKeys = Object.keys(wsQ.data?.archive_remotes ?? {})
  const activeRemote = selectedRemote || remoteKeys[0] || ''
  const skillSources = skillsQ.data?.sources ?? []

  const repos = [
    ...(gitQ.data?.root ? [{ ...gitQ.data.root, isRoot: true }] : []),
    ...(gitQ.data?.submodules ?? []).map((sub) => ({ ...sub, isRoot: false })),
  ]

  const syncMut = useMutation({
    mutationFn: () => api.skillsSync(cfg),
    onSuccess: () => {
      toast.success(t('ops.actionDone'))
      void qc.invalidateQueries({ queryKey: ['skills'] })
    },
    onError: (err) => toast.error(err instanceof Error ? err.message : String(err)),
  })
  const verifyMut = useMutation({
    mutationFn: () => api.skillsVerify(cfg),
    onSuccess: () => {
      toast.success(t('ops.actionDone'))
      void qc.invalidateQueries({ queryKey: ['skills'] })
    },
    onError: (err) => toast.error(err instanceof Error ? err.message : String(err)),
  })
  const updateMut = useMutation({
    mutationFn: () => api.skillsUpdate(cfg),
    onSuccess: () => {
      toast.success(t('ops.actionDone'))
      void qc.invalidateQueries({ queryKey: ['skills'] })
    },
    onError: (err) => toast.error(err instanceof Error ? err.message : String(err)),
  })
  const archiveMut = useMutation({
    mutationFn: () => api.archive(cfg, activeRemote, dryRun),
    onSuccess: () => {
      setConfirmOpen(false)
      toast.success(t('ops.actionDone'))
    },
    onError: (err) => toast.error(err instanceof Error ? err.message : String(err)),
  })

  function toggleRepo(key: string) {
    setExpandedRepos((prev) => ({ ...prev, [key]: !prev[key] }))
  }

  return (
    <Main className='space-y-4 p-4 md:p-6'>
      <div className='flex flex-wrap items-center justify-between gap-2'>
        <h1 className='text-2xl font-semibold tracking-tight'>{t('ops.title')}</h1>
        {readOnly && <Badge variant='outline'>{t('common.readOnly')}</Badge>}
      </div>

      {readOnly && (
        <Alert>
          <ShieldAlert className='size-4' />
          <AlertDescription className='text-[13px]'>{t('files.readOnlyNotice')}</AlertDescription>
        </Alert>
      )}

      <Card>
        <CardHeader className='flex flex-row flex-wrap items-center justify-between gap-2'>
          <CardTitle className='text-base'>{t('ops.skillsTitle')}</CardTitle>
          <div className='flex flex-wrap gap-2'>
            <Button
              size='sm'
              variant='outline'
              disabled={readOnly || verifyMut.isPending}
              onClick={() => verifyMut.mutate()}
            >
              <CheckCircle2 className='size-3.5' />
              {t('ops.skillsVerify')}
            </Button>
            <Button
              size='sm'
              variant='outline'
              disabled={readOnly || syncMut.isPending}
              onClick={() => syncMut.mutate()}
            >
              <RefreshCw className='size-3.5' />
              {t('ops.skillsSync')}
            </Button>
            <Button
              size='sm'
              disabled={readOnly || updateMut.isPending}
              onClick={() => updateMut.mutate()}
            >
              {t('ops.skillsUpdate')}
            </Button>
          </div>
        </CardHeader>
        <CardContent className='space-y-3'>
          {skillsQ.isLoading ? (
            <Skeleton className='h-24 w-full' />
          ) : skillsQ.isError ? (
            <div className='rounded-md border border-destructive/40 p-4 text-[13px] text-destructive'>
              {skillsQ.error instanceof Error ? skillsQ.error.message : t('errors.network')}
            </div>
          ) : skillSources.length === 0 ? (
            <p className='text-[13px] text-muted-foreground'>{t('ops.noSkills')}</p>
          ) : (
            skillSources.map((src) => {
              const okCount = src.targets.filter((target) => target.ok).length
              return (
                <div key={src.id} className='min-w-0 space-y-2.5 rounded-lg border border-border p-3.5'>
                  <div className='flex flex-wrap items-center justify-between gap-2'>
                    <div className='flex min-w-0 flex-wrap items-center gap-2'>
                      <span className='truncate text-sm font-semibold'>{src.id}</span>
                      {src.language && (
                        <Badge variant='secondary' className='text-xs'>
                          {src.language}
                        </Badge>
                      )}
                      {src.head && (
                        <span className='font-mono text-xs text-muted-foreground'>
                          {src.head.slice(0, 8)}
                        </span>
                      )}
                      <span className='text-xs text-muted-foreground tabular-nums'>
                        {t('ops.skillsCount', { n: src.upstream_skills.length })}
                      </span>
                    </div>
                    <Badge
                      variant='outline'
                      className={src.ok ? 'border-ok/50 text-ok' : 'border-destructive/50 text-destructive'}
                    >
                      {src.ok ? t('ops.statusPass') : t('ops.statusFail')} ·{' '}
                      <span className='tabular-nums'>
                        {t('ops.targetsCount', { ok: okCount, total: src.targets.length })}
                      </span>
                    </Badge>
                  </div>

                  {src.targets.length > 0 && (
                    <div className='divide-y divide-border rounded-md border border-border/80 bg-muted/20'>
                      {src.targets.map((target) => (
                        <div
                          key={`${src.id}-${target.kind}-${target.path}`}
                          className='flex flex-col gap-1 px-3 py-2 text-[13px] sm:flex-row sm:items-center sm:justify-between'
                        >
                          <div className='flex min-w-0 items-center gap-2'>
                            {target.ok ? (
                              <CheckCircle2 className='size-4 shrink-0 text-ok' />
                            ) : (
                              <XCircle className='size-4 shrink-0 text-destructive' />
                            )}
                            <span className='shrink-0 font-medium'>{target.kind}</span>
                            <span className='min-w-0 truncate text-muted-foreground' title={target.path}>
                              {target.path}
                            </span>
                          </div>
                          {target.detail && (
                            <span className='shrink-0 text-xs text-muted-foreground tabular-nums'>
                              {target.detail}
                            </span>
                          )}
                        </div>
                      ))}
                    </div>
                  )}
                </div>
              )
            })
          )}
        </CardContent>
      </Card>

      <Card>
        <CardHeader className='flex flex-row flex-wrap items-center justify-between gap-2'>
          <CardTitle className='flex items-center gap-2 text-base'>
            <GitBranch className='size-4' />
            {t('ops.gitTitle')}
          </CardTitle>
          {gitQ.data && (
            <Badge
              variant={isGitWorkspaceDirty(gitQ.data) ? 'outline' : 'secondary'}
              className={isGitWorkspaceDirty(gitQ.data) ? 'border-warn/50 text-warn' : 'border-ok/40 text-ok'}
            >
              {isGitWorkspaceDirty(gitQ.data)
                ? `${t('ops.dirty')} (${totalGitDirtyCount(gitQ.data)})`
                : t('ops.clean')}
            </Badge>
          )}
        </CardHeader>
        <CardContent className='space-y-2'>
          {gitQ.isLoading ? (
            <Skeleton className='h-28 w-full' />
          ) : gitQ.isError ? (
            <div className='rounded-md border border-destructive/40 p-4 text-[13px] text-destructive'>
              {gitQ.error instanceof Error ? gitQ.error.message : t('errors.network')}
            </div>
          ) : repos.length === 0 ? (
            <p className='text-[13px] text-muted-foreground'>{t('common.empty')}</p>
          ) : (
            repos.map((repo) => {
              const key = `${repo.isRoot ? 'root' : 'sub'}:${repo.path}`
              const isDirty = repo.dirty_count > 0
              const expanded = Boolean(expandedRepos[key])
              return (
                <div key={key} className='min-w-0 rounded-lg border border-border p-3'>
                  <div className='flex flex-wrap items-center justify-between gap-2'>
                    <div className='flex min-w-0 flex-wrap items-center gap-2'>
                      <span className='truncate text-sm font-semibold'>{repo.name}</span>
                      <Badge variant={repo.isRoot ? 'default' : 'secondary'} className='text-xs'>
                        {repo.isRoot ? t('ops.rootRepo') : t('ops.submoduleTag')}
                      </Badge>
                      <Badge variant='outline' className='text-xs'>
                        {repo.branch || 'detached'}
                      </Badge>
                      {repo.head && (
                        <span className='font-mono text-xs text-muted-foreground'>
                          {repo.head.slice(0, 8)}
                        </span>
                      )}
                    </div>
                    <div className='flex items-center gap-2'>
                      <Badge
                        variant={isDirty ? 'outline' : 'secondary'}
                        className={isDirty ? 'border-warn/50 text-warn tabular-nums' : 'text-ok'}
                      >
                        {isDirty ? `${t('ops.dirty')} (${repo.dirty_count})` : t('ops.clean')}
                      </Badge>
                      {isDirty && (
                        <Button
                          size='sm'
                          variant='ghost'
                          className='h-7 gap-1 px-2 text-xs'
                          onClick={() => toggleRepo(key)}
                        >
                          {expanded ? <ChevronDown className='size-3.5' /> : <ChevronRight className='size-3.5' />}
                          {expanded ? t('ops.hideFiles') : t('ops.showFiles')}
                        </Button>
                      )}
                    </div>
                  </div>
                  <div className='mt-1 truncate text-xs text-muted-foreground' title={repo.path}>
                    {repo.path}
                  </div>
                  {expanded && isDirty && (
                    <ul className='mt-2.5 max-h-48 space-y-1 overflow-auto rounded-md border border-border/80 bg-muted/20 p-2.5 text-xs text-muted-foreground'>
                      {repo.dirty_files.map((line, i) => (
                        <li key={`${key}-${i}`} className='break-all'>
                          {line}
                        </li>
                      ))}
                    </ul>
                  )}
                </div>
              )
            })
          )}
        </CardContent>
      </Card>

      <Card>
        <CardHeader>
          <CardTitle className='flex items-center gap-2 text-base'>
            <Archive className='size-4' />
            {t('ops.archiveTitle')}
          </CardTitle>
        </CardHeader>
        <CardContent className='space-y-4'>
          {remoteKeys.length === 0 ? (
            <p className='text-[13px] text-muted-foreground'>{t('ops.archiveEmpty')}</p>
          ) : (
            <div className='flex flex-wrap items-center gap-4'>
              <Select value={activeRemote} onValueChange={setSelectedRemote}>
                <SelectTrigger className='w-48 text-[13px]' aria-label={t('ops.archiveRemote')}>
                  <SelectValue placeholder={t('ops.archiveRemote')} />
                </SelectTrigger>
                <SelectContent>
                  {remoteKeys.map((k) => (
                    <SelectItem key={k} value={k} className='text-[13px]'>
                      {k}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
              <div className='flex items-center gap-2'>
                <Switch
                  id='dry-run-sw'
                  checked={dryRun}
                  disabled={readOnly}
                  onCheckedChange={setDryRun}
                />
                <Label htmlFor='dry-run-sw' className='text-[13px]'>
                  {t('ops.archiveDryRun')}
                </Label>
              </div>
              <Button
                size='sm'
                disabled={readOnly || !activeRemote || archiveMut.isPending}
                onClick={() => setConfirmOpen(true)}
              >
                {t('ops.archiveRun')}
              </Button>
            </div>
          )}
        </CardContent>
      </Card>

      <ConfirmDialog
        open={confirmOpen}
        onOpenChange={setConfirmOpen}
        title={t('ops.archiveTitle')}
        desc={t('ops.archiveConfirm', { remote: activeRemote })}
        confirmText={t('common.confirm')}
        handleConfirm={() => archiveMut.mutate()}
      />
    </Main>
  )
}
