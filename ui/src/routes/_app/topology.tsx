import { lazy, Suspense, useEffect, useMemo, useRef, useState } from 'react'
import { useQuery } from '@tanstack/react-query'
import { createFileRoute, Link } from '@tanstack/react-router'
import { GitBranch, Loader2, Maximize2, X } from 'lucide-react'
import { api } from '@/lib/api'
import { hashTopology } from '@/lib/types'
import { useApiCfg, useT, useWorkbenchStore } from '@/stores/workbench-store'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Label } from '@/components/ui/label'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select'
import { Sheet, SheetContent, SheetHeader, SheetTitle } from '@/components/ui/sheet'
import { Skeleton } from '@/components/ui/skeleton'
import { Tabs, TabsList, TabsTrigger } from '@/components/ui/tabs'
import type { FlowEdge, FlowNode } from '@/components/topology-canvas'
import { Main } from '@/components/layout/main'

const TopologyCanvasLazy = lazy(() => import('@/components/topology-canvas'))

export const Route = createFileRoute('/_app/topology')({
  component: TopologyPage,
})

type LayerKey = 'L1' | 'L2' | 'L3' | 'L4'
type LayoutDir = 'LR' | 'TB'

const layoutCache = new Map<string, Record<string, { x: number; y: number }>>()

function accentColorForKind(kind?: string): string {
  switch (kind) {
    case 'work':
    case 'character':
    case 'characters':
      return 'var(--info)'
    case 'shared':
    case 'location':
    case 'locations':
      return 'var(--ok)'
    case 'module':
    case 'event':
    case 'events':
    case 'arc':
      return 'var(--warn)'
    case 'oc':
    case 'relation':
    case 'relations':
      return 'var(--chart-4)'
    case 'branch':
      return 'var(--primary)'
    default:
      return 'var(--border)'
  }
}

function nodeWidthForLabel(label: string): number {
  return Math.max(196, Math.min(340, label.length * 9 + 48))
}

function fallbackGridPos(idx: number, dir: LayoutDir): { x: number; y: number } {
  const cols = dir === 'LR' ? 3 : 4
  return { x: (idx % cols) * 260, y: Math.floor(idx / cols) * 92 }
}

function TopologyPage() {
  const t = useT()
  const cfg = useApiCfg()
  const activeProject = useWorkbenchStore((s) => s.activeProject)
  const activeBranch = useWorkbenchStore((s) => s.activeBranch)

  const [layer, setLayer] = useState<LayerKey>('L1')
  const [direction, setDirection] = useState<LayoutDir>('LR')
  const [focusId, setFocusId] = useState('')
  const [hops, setHops] = useState('1')
  const [stageLimit, setStageLimit] = useState(0)
  const [positions, setPositions] = useState<Record<string, { x: number; y: number }>>({})
  const [layoutBusy, setLayoutBusy] = useState(false)
  const [cacheHit, setCacheHit] = useState(false)
  const [selectedNode, setSelectedNode] = useState<FlowNode | null>(null)
  const [fitTick, setFitTick] = useState(0)
  const workerRef = useRef<Worker | null>(null)
  const reqSeqRef = useRef(0)

  const workspaceQ = useQuery({
    queryKey: ['workspace', cfg.baseUrl, cfg.token],
    queryFn: () => api.workspace(cfg),
  })
  const projectsQ = useQuery({
    queryKey: ['projects', cfg.baseUrl, cfg.token],
    queryFn: () => api.projects(cfg),
  })
  const graphQ = useQuery({
    queryKey: ['graph', cfg.baseUrl, cfg.token, activeProject, activeBranch],
    queryFn: () => api.graph(cfg, activeProject, activeBranch),
    enabled: Boolean(activeProject) && (layer === 'L3' || layer === 'L4'),
  })

  const scoped = useMemo(() => {
    const rawNodes: Array<{ id: string; label: string; kind?: string; domain?: string; stage: number }> = []
    const rawEdges: FlowEdge[] = []

    if (layer === 'L1') {
      const wsNodes = workspaceQ.data?.nodes ?? []
      wsNodes.forEach((n, idx) => {
        rawNodes.push({
          id: n.id,
          label: n.id,
          kind: n.kind ?? 'node',
          domain: n.rating ?? 'sfw',
          stage: idx + 1,
        })
        for (const dep of n.depends_on ?? []) {
          rawEdges.push({ id: `${n.id}->${dep}`, source: n.id, target: dep, label: 'depends_on' })
        }
      })
    } else if (layer === 'L2') {
      const projs = projectsQ.data?.projects ?? []
      const active = projs.find((p) => p.id === activeProject)
      if (active) {
        rawNodes.push({
          id: active.id,
          label: active.id,
          kind: active.kind ?? 'work',
          domain: active.rating ?? 'sfw',
          stage: 1,
        })
        active.depends_on.forEach((d, i) => {
          rawNodes.push({ id: `dep:${d}`, label: d, kind: 'shared', stage: 2 + i })
          rawEdges.push({ id: `${active.id}->${d}`, source: active.id, target: `dep:${d}`, label: 'depends_on' })
        })
        active.branches.forEach((b, i) => {
          rawNodes.push({ id: `br:${b}`, label: b, kind: 'branch', stage: 2 + i })
          rawEdges.push({ id: `${active.id}->br:${b}`, source: active.id, target: `br:${b}`, label: 'branch' })
        })
      }
    } else if (layer === 'L3') {
      const projs = projectsQ.data?.projects ?? []
      const active = projs.find((p) => p.id === activeProject)
      const brs = active?.branches ?? []
      brs.forEach((b, idx) => {
        rawNodes.push({ id: b, label: b, kind: 'branch', stage: idx + 1 })
        if (idx > 0) {
          rawEdges.push({ id: `${brs[0]}->${b}`, source: brs[0], target: b, label: 'branch' })
        }
      })
      const gNodes = graphQ.data?.nodes ?? []
      gNodes
        .filter((n) => n.kind === 'arc' || n.kind === 'event' || n.domain === 'events')
        .forEach((n, idx) => {
          const st = typeof n.stage === 'number' ? n.stage : idx + 1
          rawNodes.push({ id: n.id, label: n.label ?? n.id, kind: n.kind ?? 'event', domain: n.domain, stage: st })
        })
    } else {
      const gNodes = graphQ.data?.nodes ?? []
      const gEdges = (graphQ.data?.edges ?? [])
        .map((e, i) => ({
          id: `${e.source ?? e.from}-${e.target ?? e.to}-${i}`,
          source: String(e.source ?? e.from ?? ''),
          target: String(e.target ?? e.to ?? ''),
          label: e.label ?? e.kind,
        }))
        .filter((e) => e.source && e.target)

      if (gNodes.length > 0) {
        const center = focusId && gNodes.some((n) => n.id === focusId) ? focusId : gNodes[0].id
        const keep = new Set<string>([center])
        let frontier = [center]
        const maxHops = Number(hops) || 1
        for (let h = 0; h < maxHops; h++) {
          const next: string[] = []
          for (const e of gEdges) {
            if (frontier.includes(e.source) && !keep.has(e.target)) {
              keep.add(e.target)
              next.push(e.target)
            }
            if (frontier.includes(e.target) && !keep.has(e.source)) {
              keep.add(e.source)
              next.push(e.source)
            }
          }
          frontier = next
        }
        gNodes
          .filter((n) => keep.has(n.id))
          .forEach((n, i) => {
            const st = typeof n.stage === 'number' ? n.stage : i + 1
            rawNodes.push({ id: n.id, label: n.label ?? n.id, kind: n.kind, domain: n.domain, stage: st })
          })
        for (const e of gEdges) {
          if (keep.has(e.source) && keep.has(e.target)) rawEdges.push(e)
        }
      }
    }

    const maxStage = rawNodes.reduce((m, n) => Math.max(m, n.stage), 0)
    const stagedNodes = stageLimit > 0 ? rawNodes.filter((n) => n.stage <= stageLimit) : rawNodes
    const ids = new Set(stagedNodes.map((n) => n.id))
    const stagedEdges = rawEdges.filter((e) => ids.has(e.source) && ids.has(e.target))
    return { nodes: stagedNodes, edges: stagedEdges, maxStage }
  }, [layer, workspaceQ.data, projectsQ.data, graphQ.data, activeProject, focusId, hops, stageLimit])

  useEffect(() => {
    const nodeIds = scoped.nodes.map((n) => n.id)
    if (!nodeIds.length) {
      setPositions({})
      return
    }
    const edgeKeys = scoped.edges.map((e) => `${e.source}->${e.target}`)
    const hash = `${layer}:${direction}:${hashTopology(nodeIds, edgeKeys)}`
    const cached = layoutCache.get(hash)
    if (cached) {
      setPositions(cached)
      setCacheHit(true)
      setLayoutBusy(false)
      setFitTick((v) => v + 1)
      return
    }

    setCacheHit(false)
    setLayoutBusy(true)
    if (!workerRef.current) {
      workerRef.current = new Worker(new URL('../../workers/elk.worker.ts', import.meta.url), {
        type: 'module',
      })
    }
    const worker = workerRef.current
    const seq = ++reqSeqRef.current
    worker.onmessage = (
      ev: MessageEvent<{ id: number; ok: boolean; positions?: Record<string, { x: number; y: number }> }>,
    ) => {
      if (ev.data.id !== seq) return
      setLayoutBusy(false)
      if (ev.data.ok && ev.data.positions) {
        layoutCache.set(hash, ev.data.positions)
        setPositions(ev.data.positions)
        setFitTick((v) => v + 1)
      }
    }
    worker.postMessage({
      id: seq,
      direction: direction === 'LR' ? 'RIGHT' : 'DOWN',
      nodes: scoped.nodes.map((n) => ({ id: n.id, width: nodeWidthForLabel(n.label), height: 48 })),
      edges: scoped.edges.map((e) => ({ id: e.id, source: e.source, target: e.target })),
    })
  }, [layer, direction, scoped])

  useEffect(() => {
    return () => {
      workerRef.current?.terminate()
      workerRef.current = null
    }
  }, [])

  const flowNodes: FlowNode[] = useMemo(() => {
    return scoped.nodes.map((n, idx) => ({
      id: n.id,
      position: positions[n.id] ?? fallbackGridPos(idx, direction),
      data: { label: n.label, kind: n.kind, domain: n.domain, stage: n.stage },
      style: {
        background: 'var(--card)',
        color: 'var(--foreground)',
        border: '1px solid var(--border)',
        borderLeftWidth: '3px',
        borderLeftColor: accentColorForKind(n.kind),
        borderRadius: '8px',
        fontSize: '13px',
        fontWeight: 500,
        padding: '8px 14px',
        width: `${nodeWidthForLabel(n.label)}px`,
        textAlign: 'center',
      },
    }))
  }, [scoped.nodes, positions, direction])

  const allGraphNodes = graphQ.data?.nodes ?? []
  const selectedEdges = useMemo(() => {
    if (!selectedNode) return []
    return scoped.edges.filter(
      (e) => e.source === selectedNode.id || e.target === selectedNode.id,
    )
  }, [scoped.edges, selectedNode])

  const fitSignal = `${layer}:${direction}:${fitTick}`

  return (
    <Main fixed className='flex min-h-0 flex-1 flex-col gap-3 p-4'>
      <div className='flex flex-wrap items-center justify-between gap-2'>
        <div className='flex min-w-0 items-center gap-2'>
          <GitBranch className='size-5 shrink-0 text-info' />
          <h1 className='truncate text-lg font-semibold'>{t('topology.title')}</h1>
          {layoutBusy && (
            <Badge variant='secondary' className='gap-1'>
              <Loader2 className='size-3 animate-spin' />
              {t('topology.layoutRunning')}
            </Badge>
          )}
          {cacheHit && !layoutBusy && <Badge variant='outline'>{t('topology.cached')}</Badge>}
        </div>
        <div className='flex items-center gap-2 text-[13px] text-muted-foreground tabular-nums'>
          <span>{t('topology.nodesCount', { n: flowNodes.length })}</span>
          <span>·</span>
          <span>{t('topology.edgesCount', { n: scoped.edges.length })}</span>
        </div>
      </div>

      <div className='flex min-w-0 flex-wrap items-center gap-2 rounded-lg border border-border bg-card px-3 py-2'>
        <Tabs
          value={layer}
          onValueChange={(v) => {
            setLayer(v as LayerKey)
            setStageLimit(0)
            setSelectedNode(null)
          }}
        >
          <TabsList className='h-8'>
            <TabsTrigger value='L1' className='px-2.5 text-xs'>
              <span className='sm:hidden'>L1</span>
              <span className='hidden sm:inline'>{t('topology.layerL1')}</span>
            </TabsTrigger>
            <TabsTrigger value='L2' className='px-2.5 text-xs'>
              <span className='sm:hidden'>L2</span>
              <span className='hidden sm:inline'>{t('topology.layerL2')}</span>
            </TabsTrigger>
            <TabsTrigger value='L3' className='px-2.5 text-xs'>
              <span className='sm:hidden'>L3</span>
              <span className='hidden sm:inline'>{t('topology.layerL3')}</span>
            </TabsTrigger>
            <TabsTrigger value='L4' className='px-2.5 text-xs'>
              <span className='sm:hidden'>L4</span>
              <span className='hidden sm:inline'>{t('topology.layerL4')}</span>
            </TabsTrigger>
          </TabsList>
        </Tabs>

        <Button
          size='sm'
          variant='outline'
          className='h-8 text-xs'
          onClick={() => setDirection((d) => (d === 'LR' ? 'TB' : 'LR'))}
        >
          {direction === 'LR' ? t('topology.dirLR') : t('topology.dirTB')}
        </Button>

        <Button
          size='sm'
          variant='ghost'
          className='h-8 text-xs'
          onClick={() => setFitTick((v) => v + 1)}
        >
          <Maximize2 className='size-3.5' />
          {t('topology.fitView')}
        </Button>

        {layer === 'L4' && allGraphNodes.length > 0 && (
          <>
            <Select value={focusId || allGraphNodes[0].id} onValueChange={setFocusId}>
              <SelectTrigger size='sm' className='w-40 text-[13px]' aria-label={t('topology.focusNode')}>
                <SelectValue placeholder={t('topology.focusNode')} />
              </SelectTrigger>
              <SelectContent>
                {allGraphNodes.map((n) => (
                  <SelectItem key={n.id} value={n.id} className='text-[13px]'>
                    {n.label ?? n.id}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
            <Select value={hops} onValueChange={setHops}>
              <SelectTrigger size='sm' className='w-24 text-[13px]' aria-label={t('topology.hops')}>
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                <SelectItem value='1'>1 hop</SelectItem>
                <SelectItem value='2'>2 hops</SelectItem>
                <SelectItem value='3'>3 hops</SelectItem>
              </SelectContent>
            </Select>
          </>
        )}

        {scoped.maxStage > 1 && (
          <div className='ms-auto flex min-w-[180px] items-center gap-2'>
            <Label htmlFor='stage-slider' className='shrink-0 text-xs text-muted-foreground tabular-nums'>
              {stageLimit === 0 ? t('topology.allStages') : t('topology.stageN', { n: stageLimit })}
            </Label>
            <input
              id='stage-slider'
              type='range'
              min={0}
              max={scoped.maxStage}
              value={stageLimit}
              onChange={(e) => setStageLimit(Number(e.target.value))}
              className='w-24 accent-primary sm:w-28'
            />
          </div>
        )}
      </div>

      <div className='flex min-h-0 flex-1 gap-3'>
        <div className='relative min-h-[380px] min-w-0 flex-1 overflow-hidden rounded-lg border border-border bg-background'>
          {flowNodes.length === 0 ? (
            <div className='flex h-full items-center justify-center p-8 text-[13px] text-muted-foreground'>
              {t('topology.empty')}
            </div>
          ) : (
            <Suspense fallback={<Skeleton className='h-full w-full' />}>
              <TopologyCanvasLazy
                nodes={flowNodes}
                edges={scoped.edges}
                direction={direction}
                fitSignal={fitSignal}
                onNodeSelect={setSelectedNode}
              />
            </Suspense>
          )}
        </div>

        {selectedNode && (
          <aside className='hidden w-72 shrink-0 flex-col overflow-y-auto rounded-lg border border-border bg-card p-4 lg:flex'>
            <div className='flex items-start justify-between gap-2'>
              <h2 className='truncate text-sm font-semibold'>{selectedNode.data.label}</h2>
              <Button
                size='icon'
                variant='ghost'
                className='size-6 shrink-0'
                onClick={() => setSelectedNode(null)}
                aria-label={t('common.close')}
              >
                <X className='size-3.5' />
              </Button>
            </div>
            <div className='mt-3 space-y-2 text-[13px]'>
              <div className='flex justify-between gap-2'>
                <span className='text-muted-foreground'>{t('entities.id')}</span>
                <span className='truncate font-medium'>{selectedNode.id}</span>
              </div>
              {selectedNode.data.kind && (
                <div className='flex justify-between gap-2'>
                  <span className='text-muted-foreground'>{t('entities.domain')}</span>
                  <Badge variant='secondary'>{selectedNode.data.kind}</Badge>
                </div>
              )}
              {selectedNode.data.domain && (
                <div className='flex justify-between gap-2'>
                  <span className='text-muted-foreground'>scope</span>
                  <span className='truncate'>{selectedNode.data.domain}</span>
                </div>
              )}
              {selectedNode.data.stage !== undefined && (
                <div className='flex justify-between gap-2'>
                  <span className='text-muted-foreground'>{t('topology.timeline')}</span>
                  <span className='tabular-nums'>{selectedNode.data.stage}</span>
                </div>
              )}
            </div>
            {selectedEdges.length > 0 && (
              <div className='mt-4 border-t border-border pt-3'>
                <div className='mb-2 text-xs font-medium text-muted-foreground'>
                  {t('topology.edgesCount', { n: selectedEdges.length })}
                </div>
                <ul className='space-y-1.5 text-xs'>
                  {selectedEdges.map((e) => (
                    <li key={e.id} className='rounded border border-border/70 px-2 py-1 text-muted-foreground'>
                      {e.source} → {e.target}
                    </li>
                  ))}
                </ul>
              </div>
            )}
            <Button asChild size='sm' variant='secondary' className='mt-4 w-full'>
              <Link to='/entities'>{t('overview.openEntities')}</Link>
            </Button>
          </aside>
        )}
      </div>

      <Sheet open={Boolean(selectedNode)} onOpenChange={(o) => !o && setSelectedNode(null)}>
        <SheetContent className='w-full sm:max-w-sm lg:hidden'>
          {selectedNode && (
            <>
              <SheetHeader>
                <SheetTitle>{selectedNode.data.label}</SheetTitle>
              </SheetHeader>
              <div className='mt-4 space-y-2.5 px-4 text-[13px]'>
                <div className='text-muted-foreground'>
                  {t('entities.id')}: <span className='text-foreground'>{selectedNode.id}</span>
                </div>
                {selectedNode.data.kind && <div>{selectedNode.data.kind}</div>}
                {selectedNode.data.domain && <div>{selectedNode.data.domain}</div>}
                {selectedNode.data.stage !== undefined && (
                  <div className='tabular-nums'>
                    {t('topology.stageN', { n: selectedNode.data.stage })}
                  </div>
                )}
                <Button asChild size='sm' variant='secondary' className='mt-3 w-full'>
                  <Link to='/entities'>{t('overview.openEntities')}</Link>
                </Button>
              </div>
            </>
          )}
        </SheetContent>
      </Sheet>
    </Main>
  )
}
