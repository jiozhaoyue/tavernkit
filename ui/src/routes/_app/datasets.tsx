import { useMemo, useState } from 'react'
import { useQuery } from '@tanstack/react-query'
import { createFileRoute } from '@tanstack/react-router'
import { AlertTriangle, ChevronDown, ChevronRight, Database, ExternalLink, Search } from 'lucide-react'
import { api } from '@/lib/api'
import { normalizeDatasetAudit, safeExternalHref, type DatasetAuditRow } from '@/lib/types'
import { useApiCfg, useIsCompactHost, useT, useWorkbenchStore } from '@/stores/workbench-store'
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert'
import { Badge } from '@/components/ui/badge'
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card'
import { Input } from '@/components/ui/input'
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

export const Route = createFileRoute('/_app/datasets')({
  component: DatasetsPage,
})

function summarizeValue(val: unknown): string {
  if (val === null) return 'null'
  if (val === undefined) return '—'
  if (Array.isArray(val)) return `[${val.length}]`
  if (typeof val === 'object') return `{${Object.keys(val as Record<string, unknown>).length}}`
  if (typeof val === 'boolean') return val ? 'true' : 'false'
  return String(val)
}

function JsonTreeNode({ label, value, depth = 0 }: { label: string; value: unknown; depth?: number }) {
  const isObj = value !== null && typeof value === 'object'
  const entries = useMemo(() => {
    if (!isObj) return []
    if (Array.isArray(value)) {
      return value.slice(0, 100).map((item, idx) => [String(idx), item] as const)
    }
    return Object.entries(value as Record<string, unknown>).slice(0, 100)
  }, [isObj, value])

  const [open, setOpen] = useState(depth < 1)

  if (!isObj) {
    return (
      <div className='flex min-w-0 items-start gap-2 rounded px-2 py-1 text-[13px] hover:bg-muted/30'>
        <span className='shrink-0 font-medium text-muted-foreground'>{label}</span>
        <span className='min-w-0 flex-1 break-words text-foreground tabular-nums'>
          {summarizeValue(value)}
        </span>
      </div>
    )
  }

  const totalCount = Array.isArray(value)
    ? value.length
    : Object.keys(value as Record<string, unknown>).length

  return (
    <div className='min-w-0 rounded-md border border-border/60 bg-muted/15'>
      <button
        type='button'
        aria-expanded={open}
        onClick={() => setOpen((o) => !o)}
        className='flex w-full items-center gap-1.5 px-2.5 py-1.5 text-start text-[13px] hover:bg-accent/40'
      >
        {open ? (
          <ChevronDown className='size-3.5 shrink-0 text-muted-foreground' />
        ) : (
          <ChevronRight className='size-3.5 shrink-0 text-muted-foreground' />
        )}
        <span className='truncate font-medium'>{label}</span>
        <Badge variant='secondary' className='ms-auto shrink-0 text-xs tabular-nums'>
          {Array.isArray(value) ? `${totalCount} items` : `${totalCount} keys`}
        </Badge>
      </button>
      {open && (
        <div className='space-y-1 border-t border-border/50 p-2 ps-4'>
          {entries.map(([k, v]) => (
            <JsonTreeNode key={`${label}.${k}`} label={k} value={v} depth={depth + 1} />
          ))}
          {totalCount > 100 && (
            <div className='px-2 py-1 text-xs text-muted-foreground tabular-nums'>
              + {totalCount - 100} more
            </div>
          )}
        </div>
      )}
    </div>
  )
}

function DatasetsPage() {
  const t = useT()
  const cfg = useApiCfg()
  const isCompactHost = useIsCompactHost()
  const query = useWorkbenchStore((s) => s.datasetsQuery)
  const setQuery = useWorkbenchStore((s) => s.setDatasetsQuery)
  const [activeName, setActiveName] = useState('')
  const [selectedRow, setSelectedRow] = useState<DatasetAuditRow | null>(null)

  const listQ = useQuery({
    queryKey: ['datasets', cfg.baseUrl, cfg.token],
    queryFn: () => api.datasets(cfg),
  })
  const datasets = listQ.data?.datasets ?? []
  const pickedName = activeName || datasets[0]?.name || ''

  const detailQ = useQuery({
    queryKey: ['dataset', cfg.baseUrl, cfg.token, pickedName],
    queryFn: () => api.dataset(cfg, pickedName),
    enabled: Boolean(pickedName),
  })

  const normalized = useMemo(
    () => (detailQ.data ? normalizeDatasetAudit(detailQ.data.data) : { rows: [], freezeActive: false }),
    [detailQ.data],
  )

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase()
    if (!q) return normalized.rows
    return normalized.rows.filter(
      (r) =>
        r.id.toLowerCase().includes(q) ||
        r.label.toLowerCase().includes(q) ||
        r.category.toLowerCase().includes(q) ||
        r.status.toLowerCase().includes(q) ||
        (typeof r.raw.detail === 'string' && r.raw.detail.toLowerCase().includes(q)),
    )
  }, [normalized.rows, query])

  const isViolationTable = useMemo(
    () =>
      filtered.length > 0 &&
      filtered.every(
        (r) =>
          typeof r.raw.gate === 'string' &&
          typeof r.raw.code === 'string' &&
          r.coveragePct === null &&
          r.metricValue === null,
      ),
    [filtered],
  )

  const topEntries = useMemo(() => {
    const d = detailQ.data?.data
    if (!d || typeof d !== 'object' || Array.isArray(d)) return []
    return Object.entries(d as Record<string, unknown>)
  }, [detailQ.data?.data])

  const externalUrl = selectedRow
    ? safeExternalHref(
        typeof selectedRow.raw.url === 'string'
          ? selectedRow.raw.url
          : typeof selectedRow.raw.ref === 'string'
            ? selectedRow.raw.ref
            : null,
      )
    : null

  return (
    <Main className='space-y-4 p-4 md:p-6'>
      <div>
        <h1 className='text-2xl font-semibold tracking-tight'>{t('datasets.title')}</h1>
      </div>

      {!listQ.isLoading && (!listQ.data?.enabled || datasets.length === 0) ? (
        <Card>
          <CardContent className='flex flex-col items-center gap-2 p-10 text-center'>
            <Database className='size-6 text-muted-foreground' />
            <p className='max-w-md text-[13px] text-muted-foreground'>{t('datasets.noDir')}</p>
          </CardContent>
        </Card>
      ) : (
        <div className='grid gap-4 lg:grid-cols-4'>
          <div className='grid gap-2 sm:grid-cols-2 lg:col-span-1 lg:grid-cols-1 lg:content-start'>
            {datasets.map((ds) => (
              <button
                key={ds.name}
                type='button'
                onClick={() => setActiveName(ds.name)}
                className={`flex min-w-0 w-full items-center gap-2 rounded-lg border px-3 py-2 text-start text-[13px] transition-colors ${
                  ds.name === pickedName ? 'border-ring bg-accent' : 'border-border bg-card hover:bg-accent/50'
                }`}
              >
                <Database className='size-3.5 shrink-0 text-muted-foreground' />
                <div className='min-w-0 flex-1'>
                  <div className='truncate font-medium'>{ds.name}</div>
                  <div className='text-xs text-muted-foreground tabular-nums'>
                    {(ds.size_bytes / 1024).toFixed(1)} KiB
                  </div>
                </div>
              </button>
            ))}
          </div>

          <div className='min-w-0 space-y-3 lg:col-span-3'>
            {normalized.freezeActive && (
              <Alert className='border-warn/50 bg-warn/10 text-warn'>
                <AlertTriangle className='size-4' />
                <AlertTitle>{t('datasets.freezeBanner')}</AlertTitle>
                <AlertDescription className='text-[13px]'>{t('common.untrusted')}</AlertDescription>
              </Alert>
            )}

            {detailQ.isLoading ? (
              <Skeleton className='h-64 w-full' />
            ) : detailQ.isError ? (
              <div className='rounded-lg border border-destructive/40 p-6 text-[13px] text-destructive'>
                {detailQ.error instanceof Error ? detailQ.error.message : t('errors.network')}
              </div>
            ) : normalized.rows.length === 0 ? (
              <div className='space-y-3'>
                <Card>
                  <CardHeader className='flex flex-row flex-wrap items-center justify-between gap-2 pb-2'>
                    <CardTitle className='truncate text-base'>{pickedName}</CardTitle>
                    <Badge variant='outline' className='border-warn/50 text-warn'>
                      {t('common.untrusted')}
                    </Badge>
                  </CardHeader>
                  <CardContent className='space-y-3 text-[13px]'>
                    <p className='text-muted-foreground'>{t('datasets.noRows')}</p>
                    {detailQ.data && (
                      <div className='grid gap-2 sm:grid-cols-3'>
                        <div className='rounded-md border border-border p-2.5'>
                          <div className='text-xs text-muted-foreground'>{t('datasets.size')}</div>
                          <div className='mt-0.5 font-semibold tabular-nums'>
                            {(detailQ.data.size_bytes / 1024).toFixed(1)} KiB
                          </div>
                        </div>
                        <div className='rounded-md border border-border p-2.5'>
                          <div className='text-xs text-muted-foreground'>{t('datasets.topKeys')}</div>
                          <div className='mt-0.5 font-semibold tabular-nums'>{topEntries.length}</div>
                        </div>
                        <div className='rounded-md border border-border p-2.5'>
                          <div className='text-xs text-muted-foreground'>{t('files.sha256')}</div>
                          <div className='mt-0.5 font-mono text-xs'>
                            {detailQ.data.sha256.slice(0, 12)}
                          </div>
                        </div>
                      </div>
                    )}
                  </CardContent>
                </Card>

                {detailQ.data && (
                  <Card>
                    <CardHeader className='pb-2'>
                      <CardTitle className='text-base'>{t('datasets.summaryView')}</CardTitle>
                    </CardHeader>
                    <CardContent className='space-y-2'>
                      <JsonTreeNode label={pickedName} value={detailQ.data.data} depth={0} />
                    </CardContent>
                  </Card>
                )}
              </div>
            ) : (
              <>
                <div className='relative max-w-md'>
                  <Search className='pointer-events-none absolute start-2.5 top-1/2 size-4 -translate-y-1/2 text-muted-foreground' />
                  <Input
                    value={query}
                    onChange={(e) => setQuery(e.target.value)}
                    placeholder={t('common.searchPlaceholder')}
                    className='ps-8'
                  />
                </div>

                <div className={isCompactHost ? 'space-y-2' : 'space-y-2 md:hidden'}>
                  {filtered.map((row) => (
                    <button
                      key={row.id}
                      type='button'
                      onClick={() => setSelectedRow(row)}
                      className='flex w-full flex-col gap-1.5 rounded-lg border border-border bg-card p-3 text-start transition-colors hover:bg-accent/50'
                    >
                      <div className='flex items-center justify-between gap-2'>
                        <span className='truncate text-sm font-medium'>{row.label}</span>
                        {row.coveragePct !== null && (
                          <span
                            className={`shrink-0 text-[13px] font-semibold tabular-nums ${
                              row.coveragePct < 80 ? 'text-warn' : ''
                            }`}
                          >
                            {row.coveragePct.toFixed(1)}%
                          </span>
                        )}
                      </div>
                      <div className='flex flex-wrap items-center gap-2 text-xs text-muted-foreground tabular-nums'>
                        <span>{row.category}</span>
                        {isViolationTable ? (
                          <>
                            <span>·</span>
                            <span className='font-medium text-foreground'>{row.status}</span>
                            {typeof row.raw.detail === 'string' && row.raw.detail && (
                              <div className='w-full break-words pt-0.5 text-muted-foreground'>
                                {row.raw.detail}
                              </div>
                            )}
                          </>
                        ) : (
                          <>
                            <span>·</span>
                            <span>
                              {t('datasets.denominator')}: {row.denominator}
                            </span>
                            {row.metricValue !== null && (
                              <>
                                <span>·</span>
                                <span>
                                  {row.metricField}: {row.metricValue}
                                </span>
                              </>
                            )}
                          </>
                        )}
                      </div>
                    </button>
                  ))}
                </div>

                {!isCompactHost && (
                  <div className='hidden overflow-x-auto rounded-lg border border-border bg-card md:block'>
                    {isViolationTable ? (
                      <Table className='table-fixed'>
                        <TableHeader>
                          <TableRow>
                            <TableHead className='w-[26%]'>{t('datasets.violationCode')}</TableHead>
                            <TableHead className='w-[22%]'>{t('datasets.gate')}</TableHead>
                            <TableHead className='w-[14%]'>{t('datasets.target')}</TableHead>
                            <TableHead>{t('datasets.detail')}</TableHead>
                          </TableRow>
                        </TableHeader>
                        <TableBody>
                          {filtered.map((row) => (
                            <TableRow
                              key={row.id}
                              className='cursor-pointer'
                              onClick={() => setSelectedRow(row)}
                            >
                              <TableCell className='break-words align-top font-medium whitespace-normal'>
                                {String(row.raw.code ?? row.label)}
                              </TableCell>
                              <TableCell className='break-words align-top text-[13px] text-muted-foreground whitespace-normal'>
                                {String(row.raw.gate ?? row.category)}
                              </TableCell>
                              <TableCell className='break-words align-top text-[13px] whitespace-normal'>
                                <Badge variant='outline' className='border-warn/50 text-warn'>
                                  {String(row.raw.target ?? row.status)}
                                </Badge>
                              </TableCell>
                              <TableCell className='break-words align-top text-[13px] text-muted-foreground whitespace-normal'>
                                {String(row.raw.detail ?? '—')}
                              </TableCell>
                            </TableRow>
                          ))}
                        </TableBody>
                      </Table>
                    ) : (
                      <Table>
                        <TableHeader>
                          <TableRow>
                            <TableHead>{t('datasets.name')}</TableHead>
                            <TableHead>{t('datasets.category')}</TableHead>
                            <TableHead className='text-end'>{t('datasets.coverage')}</TableHead>
                            <TableHead className='text-end'>{t('datasets.denominator')}</TableHead>
                            <TableHead className='text-end'>{t('datasets.metricValue')}</TableHead>
                            <TableHead>{t('datasets.metricUnit')}</TableHead>
                            <TableHead>{t('datasets.status')}</TableHead>
                          </TableRow>
                        </TableHeader>
                        <TableBody>
                          {filtered.map((row) => (
                            <TableRow
                              key={row.id}
                              className='cursor-pointer'
                              onClick={() => setSelectedRow(row)}
                            >
                              <TableCell className='font-medium'>{row.label}</TableCell>
                              <TableCell className='text-[13px] text-muted-foreground'>{row.category}</TableCell>
                              <TableCell
                                className={`text-end tabular-nums ${
                                  row.coveragePct !== null && row.coveragePct < 80 ? 'text-warn' : ''
                                }`}
                              >
                                {row.coveragePct === null ? '—' : `${row.coveragePct.toFixed(1)}%`}
                              </TableCell>
                              <TableCell className='text-end text-[13px] text-muted-foreground tabular-nums'>
                                {row.denominator}
                              </TableCell>
                              <TableCell className='text-end tabular-nums'>
                                {row.metricValue === null ? '—' : row.metricValue}
                              </TableCell>
                              <TableCell className='text-[13px] text-muted-foreground'>
                                {row.metricField}
                              </TableCell>
                              <TableCell>
                                {row.status && /unverified|missing|pending|freeze/i.test(row.status) ? (
                                  <Badge variant='outline' className='border-warn/50 text-warn'>
                                    {row.status}
                                  </Badge>
                                ) : (
                                  <span className='text-[13px] text-muted-foreground'>
                                    {row.status || '—'}
                                  </span>
                                )}
                              </TableCell>
                            </TableRow>
                          ))}
                        </TableBody>
                      </Table>
                    )}
                  </div>
                )}
              </>
            )}
          </div>
        </div>
      )}

      <Sheet open={Boolean(selectedRow)} onOpenChange={(o) => !o && setSelectedRow(null)}>
        <SheetContent className='w-full overflow-y-auto sm:max-w-lg'>
          {selectedRow && (
            <>
              <SheetHeader>
                <div className='flex flex-wrap items-center gap-2'>
                  <SheetTitle>{selectedRow.label}</SheetTitle>
                  <Badge variant='outline' className='border-warn/50 text-warn'>
                    {t('common.untrusted')}
                  </Badge>
                </div>
              </SheetHeader>
              <div className='mt-4 space-y-4 px-4 pb-6'>
                {externalUrl && (
                  <a
                    href={externalUrl}
                    target='_blank'
                    rel='noopener noreferrer'
                    className='inline-flex items-center gap-1.5 break-all text-[13px] text-info hover:underline'
                  >
                    <ExternalLink className='size-3.5 shrink-0' />
                    {externalUrl}
                  </a>
                )}
                <JsonTreeNode label={selectedRow.id} value={selectedRow.raw} depth={0} />
              </div>
            </>
          )}
        </SheetContent>
      </Sheet>
    </Main>
  )
}
