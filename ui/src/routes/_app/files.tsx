import { lazy, Suspense, useCallback, useEffect, useState } from 'react'
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { createFileRoute } from '@tanstack/react-router'
import {
  ArrowLeft,
  ChevronDown,
  ChevronRight,
  Copy,
  Download,
  FilePlus2,
  FileText,
  Folder,
  FolderPlus,
  Hammer,
  Lock,
  Save,
  Trash2,
} from 'lucide-react'
import { toast } from 'sonner'
import { api, ApiError } from '@/lib/api'
import {
  deriveWriteState,
  type CompileMode,
  type FileContent,
  type TreeNode,
  type WriteState,
} from '@/lib/types'
import { useApiCfg, useT, useWorkbenchStore } from '@/stores/workbench-store'
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import {
  Dialog,
  DialogContent,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@/components/ui/dialog'
import { Input } from '@/components/ui/input'
import { Label } from '@/components/ui/label'
import { ScrollArea } from '@/components/ui/scroll-area'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select'
import { Skeleton } from '@/components/ui/skeleton'
import { Tabs, TabsList, TabsTrigger } from '@/components/ui/tabs'
import { ConfirmDialog } from '@/components/confirm-dialog'
import { Main } from '@/components/layout/main'
import { detectMonacoLang } from '@/lib/monaco-lang'

const MonacoCodeEditor = lazy(() => import('@/components/monaco-code-editor'))
const MonacoDiffViewer = lazy(() =>
  import('@/components/monaco-code-editor').then((m) => ({ default: m.MonacoDiffViewer })),
)

export const Route = createFileRoute('/_app/files')({
  component: FilesPage,
})

function FilesPage() {
  const t = useT()
  const cfg = useApiCfg()
  const qc = useQueryClient()
  const activeProject = useWorkbenchStore((s) => s.activeProject)
  const activeBranch = useWorkbenchStore((s) => s.activeBranch)
  const pendingOpenFile = useWorkbenchStore((s) => s.pendingOpenFile)
  const setPendingOpenFile = useWorkbenchStore((s) => s.setPendingOpenFile)

  const [mode, setMode] = useState<'files' | 'live-book'>('files')
  const [hideNoise, setHideNoise] = useState(true)
  const [expanded, setExpanded] = useState<Record<string, boolean>>({})
  const [childrenMap, setChildrenMap] = useState<Record<string, TreeNode[]>>({})
  const [activeFile, setActiveFile] = useState<FileContent | null>(null)
  const [draft, setDraft] = useState('')
  const [writeState, setWriteState] = useState<WriteState>({ kind: 'idle' })
  const [mobileShowEditor, setMobileShowEditor] = useState(false)

  // Dialog states
  const [mkdirOpen, setMkdirOpen] = useState(false)
  const [mkdirPath, setMkdirPath] = useState('')
  const [newFileOpen, setNewFileOpen] = useState(false)
  const [newFilePath, setNewFilePath] = useState('')
  const [deleteOpen, setDeleteOpen] = useState(false)
  const [exportOpen, setExportOpen] = useState(false)
  const [exportExclude, setExportExclude] = useState('')
  const [exportOnly, setExportOnly] = useState('')
  const [buildOutDir, setBuildOutDir] = useState('.runtime/ui-builds/out')
  const [buildMode, setBuildMode] = useState<CompileMode>('layered')
  const [buildOpen, setBuildOpen] = useState(false)
  const [pendingSwitchPath, setPendingSwitchPath] = useState<string | null>(null)

  const healthQ = useQuery({
    queryKey: ['health', cfg.baseUrl, cfg.token],
    queryFn: () => api.health(cfg),
  })
  const projectsQ = useQuery({
    queryKey: ['projects', cfg.baseUrl, cfg.token],
    queryFn: () => api.projects(cfg),
  })
  const serverReadOnly = Boolean(healthQ.data?.read_only)

  const rootTreeQ = useQuery({
    queryKey: ['files-tree', cfg.baseUrl, cfg.token, ''],
    queryFn: () => api.filesTree(cfg, '', 1),
  })

  const liveBookQ = useQuery({
    queryKey: ['live-book', cfg.baseUrl, cfg.token, activeProject, activeBranch],
    queryFn: () => api.getLiveBook(cfg, activeProject, activeBranch),
    enabled: mode === 'live-book' && Boolean(activeProject),
  })

  useEffect(() => {
    if (mode === 'live-book' && liveBookQ.data) {
      setDraft(liveBookQ.data.content)
      setWriteState({ kind: 'idle' })
      setMobileShowEditor(true)
    }
  }, [mode, liveBookQ.data])

  const loadFileNow = useCallback(
    async (relPath: string) => {
      try {
        const fc = await api.readFile(cfg, relPath)
        setMode('files')
        setActiveFile(fc)
        setDraft(fc.content)
        setWriteState(deriveWriteState(fc.write_state, fc.readonly))
        setMobileShowEditor(true)
      } catch (err) {
        toast.error(err instanceof Error ? err.message : String(err))
      }
    },
    [cfg],
  )

  useEffect(() => {
    if (pendingOpenFile) {
      const target = pendingOpenFile
      setPendingOpenFile(null)
      void loadFileNow(target)
    }
  }, [pendingOpenFile, setPendingOpenFile, loadFileNow])

  // Guard browser unload when dirty.
  useEffect(() => {
    const onBeforeUnload = (e: BeforeUnloadEvent) => {
      if (writeState.kind === 'dirty') {
        e.preventDefault()
      }
    }
    window.addEventListener('beforeunload', onBeforeUnload)
    return () => window.removeEventListener('beforeunload', onBeforeUnload)
  }, [writeState.kind])

  function requestOpenFile(relPath: string) {
    if (writeState.kind === 'dirty') {
      setPendingSwitchPath(relPath)
      return
    }
    void loadFileNow(relPath)
  }

  async function toggleDir(node: TreeNode) {
    const next = !expanded[node.path]
    setExpanded((prev) => ({ ...prev, [node.path]: next }))
    if (next && !childrenMap[node.path]) {
      try {
        const res = await api.filesTree(cfg, node.path, 1)
        setChildrenMap((prev) => ({ ...prev, [node.path]: res.nodes }))
      } catch (err) {
        toast.error(err instanceof Error ? err.message : String(err))
      }
    }
  }

  const saveMut = useMutation({
    mutationFn: async (overrideSha?: string) => {
      if (mode === 'live-book') {
        await api.putLiveBook(cfg, activeProject, draft)
        return { kind: 'live-book' as const }
      }
      if (!activeFile) throw new Error('no active file')
      const res = await api.writeFile(cfg, activeFile.path, draft, overrideSha ?? activeFile.sha256)
      return { kind: 'file' as const, res }
    },
    onMutate: () => setWriteState({ kind: 'saving' }),
    onSuccess: (out) => {
      if (out.kind === 'live-book') {
        setWriteState({ kind: 'saved', sha256: '' })
        toast.success(t('files.liveBookSaved'))
        void qc.invalidateQueries({ queryKey: ['entities'] })
        return
      }
      if (activeFile) {
        setActiveFile({ ...activeFile, content: draft, size: out.res.size, sha256: out.res.sha256 })
      }
      setWriteState({ kind: 'saved', sha256: out.res.sha256 })
      toast.success(t('common.saved'))
    },
    onError: async (err) => {
      if (err instanceof ApiError && err.status === 409 && activeFile && mode === 'files') {
        try {
          const latest = await api.readFile(cfg, activeFile.path)
          setWriteState({
            kind: 'conflict',
            message: err.message,
            remoteContent: latest.content,
            remoteSha256: latest.sha256,
          })
          return
        } catch {
          // fallback below
        }
      }
      setWriteState({ kind: 'error', message: err instanceof Error ? err.message : String(err) })
      toast.error(err instanceof Error ? err.message : String(err))
    },
  })

  const mkdirMut = useMutation({
    mutationFn: () => api.mkdir(cfg, mkdirPath.trim()),
    onSuccess: () => {
      setMkdirOpen(false)
      setMkdirPath('')
      toast.success(t('files.created'))
      void qc.invalidateQueries({ queryKey: ['files-tree'] })
    },
    onError: (err) => toast.error(err instanceof Error ? err.message : String(err)),
  })

  const newFileMut = useMutation({
    mutationFn: () => api.writeFile(cfg, newFilePath.trim(), ''),
    onSuccess: (res) => {
      setNewFileOpen(false)
      const created = res.path
      setNewFilePath('')
      toast.success(t('files.created'))
      void qc.invalidateQueries({ queryKey: ['files-tree'] })
      void loadFileNow(created)
    },
    onError: (err) => toast.error(err instanceof Error ? err.message : String(err)),
  })

  const deleteMut = useMutation({
    mutationFn: () => api.deleteFile(cfg, activeFile!.path),
    onSuccess: () => {
      setDeleteOpen(false)
      setActiveFile(null)
      setDraft('')
      setWriteState({ kind: 'idle' })
      setMobileShowEditor(false)
      toast.success(t('files.trashed'))
      void qc.invalidateQueries({ queryKey: ['files-tree'] })
    },
    onError: (err) => toast.error(err instanceof Error ? err.message : String(err)),
  })

  const buildMut = useMutation({
    mutationFn: () => api.build(cfg, activeProject, activeBranch, buildOutDir.trim(), buildMode),
    onSuccess: (res) => {
      setBuildOpen(false)
      toast.success(t('overview.buildDone', { dir: String(res.out_dir ?? buildOutDir) }))
    },
    onError: (err) => toast.error(err instanceof Error ? err.message : String(err)),
  })

  const exportMut = useMutation({
    mutationFn: () =>
      api.exportPrompt(cfg, activeProject, {
        branch: activeBranch,
        exclude_layers: exportExclude.split(',').map((s) => s.trim()).filter(Boolean),
        only_layers: exportOnly.split(',').map((s) => s.trim()).filter(Boolean),
      }),
    onSuccess: (res) => {
      setExportOpen(false)
      toast.success(String(res.out_file ?? t('ops.actionDone')))
    },
    onError: (err) => toast.error(err instanceof Error ? err.message : String(err)),
  })

  const NOISE_NAMES = new Set([
    '.agents',
    '.claude',
    '.opencode',
    '.trellis',
    '.runtime',
    '.git',
    '.github',
    '.history',
    '.obsidian',
    '.fdignore',
    '.rgignore',
    '.ignore',
    'dist',
    'build',
    'node_modules',
    '__pycache__',
  ])

  function filterNodes(nodes: TreeNode[]): TreeNode[] {
    if (!hideNoise) return nodes
    return nodes.filter((n) => !NOISE_NAMES.has(n.name))
  }

  async function focusCurrentProject() {
    const proj = projectsQ.data?.projects.find((p) => p.id === activeProject)
    if (!proj) return
    const segs = proj.path.split('/').filter(Boolean)
    let cur = ''
    for (const seg of segs) {
      cur = cur ? `${cur}/${seg}` : seg
      setExpanded((prev) => ({ ...prev, [cur]: true }))
      if (!childrenMap[cur]) {
        try {
          const res = await api.filesTree(cfg, cur, 1)
          setChildrenMap((prev) => ({ ...prev, [cur]: res.nodes }))
        } catch {
          break
        }
      }
    }
    setMobileShowEditor(false)
  }

  function renderTree(nodes: TreeNode[], depth = 0): React.ReactNode {
    return filterNodes(nodes).map((node) => {
      const isOpen = Boolean(expanded[node.path])
      const isSelected = mode === 'files' && activeFile?.path === node.path
      return (
        <div key={node.path}>
          <button
            type='button'
            onClick={() => (node.is_dir ? void toggleDir(node) : requestOpenFile(node.path))}
            style={{ paddingInlineStart: `${10 + depth * 14}px` }}
            className={`flex h-8 w-full items-center gap-1.5 pe-2 text-start text-[13px] transition-colors hover:bg-accent ${
              isSelected ? 'bg-accent font-medium text-accent-foreground' : 'text-muted-foreground hover:text-foreground'
            }`}
          >
            {node.is_dir ? (
              <>
                {isOpen ? <ChevronDown className='size-3.5 shrink-0' /> : <ChevronRight className='size-3.5 shrink-0' />}
                <Folder className='size-3.5 shrink-0 text-info' />
              </>
            ) : (
              <>
                <span className='w-3.5 shrink-0' />
                <FileText className='size-3.5 shrink-0' />
              </>
            )}
            <span className='truncate'>{node.name}</span>
            {(node.readonly || node.write_state.startsWith('locked:') || serverReadOnly) && (
              <Lock className='ms-auto size-3 shrink-0 text-warn' />
            )}
          </button>
          {node.is_dir && isOpen && childrenMap[node.path] && renderTree(childrenMap[node.path], depth + 1)}
        </div>
      )
    })
  }

  const editable =
    !serverReadOnly &&
    (mode === 'live-book' ||
      (writeState.kind !== 'protected' && writeState.kind !== 'locked' && writeState.kind !== 'saving'))

  return (
    <Main fixed className='flex min-h-0 flex-1 flex-col p-0'>
      {/* Toolbar */}
      <div className='flex flex-wrap items-center justify-between gap-2 border-b border-border bg-card px-4 py-2'>
        <div className='flex items-center gap-2'>
          {mobileShowEditor && (
            <Button
              size='sm'
              variant='ghost'
              className='md:hidden'
              onClick={() => setMobileShowEditor(false)}
            >
              <ArrowLeft className='size-4' />
              {t('common.back')}
            </Button>
          )}
          <Tabs value={mode} onValueChange={(v) => setMode(v as 'files' | 'live-book')}>
            <TabsList className='h-8'>
              <TabsTrigger value='files' className='text-xs'>
                {t('files.modeFiles')}
              </TabsTrigger>
              <TabsTrigger value='live-book' className='text-xs' disabled={!activeProject}>
                {t('files.modeLiveBook')}
              </TabsTrigger>
            </TabsList>
          </Tabs>
        </div>

        <div className='flex flex-wrap items-center gap-1.5'>
          <Button size='sm' variant='ghost' className='h-8 px-2 text-xs' onClick={() => setHideNoise((v) => !v)}>
            {hideNoise ? t('files.showAll') : t('files.hideNoise')}
          </Button>
          <Button size='sm' variant='outline' disabled={!activeProject} onClick={() => void focusCurrentProject()}>
            {t('files.focusProject')}
          </Button>
          <Button size='sm' variant='outline' disabled={serverReadOnly} onClick={() => setNewFileOpen(true)}>
            <FilePlus2 className='size-3.5' />
            <span className='hidden sm:inline'>{t('files.newFile')}</span>
          </Button>
          <Button size='sm' variant='outline' disabled={serverReadOnly} onClick={() => setMkdirOpen(true)}>
            <FolderPlus className='size-3.5' />
            <span className='hidden sm:inline'>{t('files.newFolder')}</span>
          </Button>
          <Button size='sm' variant='outline' disabled={!activeProject || serverReadOnly} onClick={() => setBuildOpen(true)}>
            <Hammer className='size-3.5' />
            <span className='hidden lg:inline'>{t('files.buildBranch')}</span>
          </Button>
          <Button size='sm' variant='outline' disabled={!activeProject || serverReadOnly} onClick={() => setExportOpen(true)}>
            <Download className='size-3.5' />
            <span className='hidden lg:inline'>{t('files.exportPrompt')}</span>
          </Button>
        </div>
      </div>

      {/* Responsive split: mobile shows tree OR editor (never dead blank pane!) */}
      <div className='flex min-h-0 flex-1 overflow-hidden'>
        <aside
          className={`flex w-full shrink-0 flex-col border-e border-border bg-sidebar md:w-72 ${
            mobileShowEditor ? 'hidden md:flex' : 'flex'
          }`}
        >
          <ScrollArea className='flex-1 py-1'>
            {rootTreeQ.isLoading ? (
              <div className='space-y-1.5 p-3'>
                {Array.from({ length: 8 }).map((_, i) => (
                  <Skeleton key={i} className='h-6 w-full' />
                ))}
              </div>
            ) : (
              renderTree(rootTreeQ.data?.nodes ?? [])
            )}
          </ScrollArea>
        </aside>

        <section
          className={`flex min-w-0 flex-1 flex-col bg-background ${
            !mobileShowEditor ? 'hidden md:flex' : 'flex'
          }`}
        >
          {mode === 'files' && !activeFile ? (
            <div className='flex flex-1 flex-col items-center justify-center gap-3 p-8 text-center text-sm text-muted-foreground'>
              <FolderTreeEmptyIcon />
              <p>{t('files.emptySelect')}</p>
            </div>
          ) : (
            <>
              <div className='flex flex-wrap items-center justify-between gap-2 border-b border-border px-4 py-2'>
                <div className='flex min-w-0 items-center gap-2'>
                  <span
                    className='truncate text-[13px] font-medium'
                    title={mode === 'live-book' ? `${activeProject} (${activeBranch})` : activeFile?.path}
                  >
                    {mode === 'live-book'
                      ? `${activeProject} · ${t('files.liveBookLabel')} (${activeBranch})`
                      : activeFile?.path.split('/').pop()}
                  </span>
                  {mode === 'files' && activeFile && (
                    <Button
                      size='icon'
                      variant='ghost'
                      className='size-6 shrink-0 text-muted-foreground hover:text-foreground'
                      title={`${t('files.copyPath')}: ${activeFile.path}`}
                      aria-label={t('files.copyPath')}
                      onClick={() => {
                        void navigator.clipboard.writeText(activeFile.path).then(
                          () => toast.success(t('files.copiedPath')),
                          () => toast.error(activeFile.path),
                        )
                      }}
                    >
                      <Copy className='size-3.5' />
                    </Button>
                  )}
                  {serverReadOnly && (
                    <Badge variant='outline' className='border-warn/50 text-warn'>
                      <Lock className='size-3' />
                      {t('common.readOnly')}
                    </Badge>
                  )}
                  {!serverReadOnly && writeState.kind === 'protected' && (
                    <Badge variant='outline' className='border-warn/50 text-warn'>
                      <Lock className='size-3' />
                      {t('files.protected')}
                    </Badge>
                  )}
                  {writeState.kind === 'locked' && (
                    <Badge variant='outline' className='border-warn/50 text-warn'>
                      <Lock className='size-3' />
                      {writeState.lockId}
                    </Badge>
                  )}
                  {writeState.kind === 'dirty' && (
                    <Badge variant='secondary'>{t('files.dirty')}</Badge>
                  )}
                </div>

                <div className='flex items-center gap-1.5'>
                  {mode === 'files' && activeFile && editable && (
                    <Button size='sm' variant='outline' onClick={() => setDeleteOpen(true)}>
                      <Trash2 className='size-3.5 text-destructive' />
                    </Button>
                  )}
                  <Button
                    size='sm'
                    disabled={!editable || saveMut.isPending}
                    onClick={() => saveMut.mutate(undefined)}
                  >
                    <Save className='size-3.5' />
                    {saveMut.isPending ? t('common.saving') : t('common.save')}
                  </Button>
                </div>
              </div>

              {writeState.kind === 'conflict' && writeState.remoteContent !== undefined ? (
                <div className='flex min-h-0 flex-1 flex-col'>
                  <Alert variant='destructive' className='rounded-none border-x-0 border-t-0'>
                    <AlertTitle>{t('files.conflictTitle')}</AlertTitle>
                    <AlertDescription className='mt-2 flex flex-wrap gap-2'>
                      <Button
                        size='sm'
                        variant='outline'
                        onClick={() => {
                          if (!activeFile) return
                          setActiveFile({
                            ...activeFile,
                            content: writeState.remoteContent!,
                            sha256: writeState.remoteSha256!,
                          })
                          setDraft(writeState.remoteContent!)
                          setWriteState({ kind: 'idle' })
                        }}
                      >
                        {t('files.conflictAcceptRemote')}
                      </Button>
                      <Button
                        size='sm'
                        variant='destructive'
                        onClick={() => saveMut.mutate(writeState.remoteSha256)}
                      >
                        {t('files.conflictForceSave')}
                      </Button>
                    </AlertDescription>
                  </Alert>
                  <div className='min-h-0 flex-1'>
                    <Suspense fallback={<Skeleton className='h-full w-full' />}>
                      <MonacoDiffViewer
                        original={writeState.remoteContent}
                        modified={draft}
                        language={detectMonacoLang(activeFile?.path ?? 'file.yaml')}
                      />
                    </Suspense>
                  </div>
                </div>
              ) : (
                <div className='min-h-0 flex-1'>
                  <Suspense fallback={<Skeleton className='h-full w-full' />}>
                    <MonacoCodeEditor
                      value={draft}
                      language={mode === 'live-book' ? 'markdown' : detectMonacoLang(activeFile?.path ?? 'file.txt')}
                      readOnly={!editable}
                      onChange={(val) => {
                        setDraft(val)
                        const base = mode === 'live-book' ? liveBookQ.data?.content : activeFile?.content
                        if (editable && val !== base) setWriteState({ kind: 'dirty' })
                        else if (editable) setWriteState({ kind: 'idle' })
                      }}
                      onSave={() => {
                        if (editable) saveMut.mutate(undefined)
                      }}
                    />
                  </Suspense>
                </div>
              )}

              {mode === 'files' && activeFile && (
                <div className='flex flex-wrap items-center justify-between gap-2 border-t border-border bg-card px-4 py-1.5 text-[13px] text-muted-foreground'>
                  <span className='truncate'>
                    {t('files.sha256')}: <span className='font-mono'>{activeFile.sha256.slice(0, 16)}</span>
                  </span>
                  <span className='tabular-nums'>
                    {activeFile.size} B · {serverReadOnly ? t('common.readOnly') : activeFile.write_state}
                  </span>
                </div>
              )}
            </>
          )}
        </section>
      </div>

      {/* Dialogs */}
      <Dialog open={mkdirOpen} onOpenChange={setMkdirOpen}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle>{t('files.newFolder')}</DialogTitle>
          </DialogHeader>
          <Input
            value={mkdirPath}
            onChange={(e) => setMkdirPath(e.target.value)}
            placeholder={t('files.folderPlaceholder')}
            className='text-[13px]'
          />
          <DialogFooter>
            <Button variant='outline' onClick={() => setMkdirOpen(false)}>{t('common.cancel')}</Button>
            <Button disabled={!mkdirPath.trim() || mkdirMut.isPending} onClick={() => mkdirMut.mutate()}>
              {t('common.create')}
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>

      <Dialog open={newFileOpen} onOpenChange={setNewFileOpen}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle>{t('files.newFile')}</DialogTitle>
          </DialogHeader>
          <Input
            value={newFilePath}
            onChange={(e) => setNewFilePath(e.target.value)}
            placeholder={t('files.filePlaceholder')}
            className='text-[13px]'
          />
          <DialogFooter>
            <Button variant='outline' onClick={() => setNewFileOpen(false)}>{t('common.cancel')}</Button>
            <Button disabled={!newFilePath.trim() || newFileMut.isPending} onClick={() => newFileMut.mutate()}>
              {t('common.create')}
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>

      <Dialog open={buildOpen} onOpenChange={setBuildOpen}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle>{t('files.buildBranch')}</DialogTitle>
          </DialogHeader>
          <div className='space-y-3'>
            <div className='space-y-1.5'>
              <Label>{t('files.outDir')}</Label>
              <Input value={buildOutDir} onChange={(e) => setBuildOutDir(e.target.value)} className='text-[13px]' />
            </div>
            <div className='space-y-1.5'>
              <Label htmlFor='files-build-mode'>{t('files.buildMode')}</Label>
              <Select value={buildMode} onValueChange={(v) => setBuildMode(v as CompileMode)}>
                <SelectTrigger id='files-build-mode' className='text-[13px]'>
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value='layered' className='text-[13px]'>
                    {t('files.buildLayered')}
                  </SelectItem>
                  <SelectItem value='merged' className='text-[13px]'>
                    {t('files.buildMerged')}
                  </SelectItem>
                </SelectContent>
              </Select>
            </div>
          </div>
          <DialogFooter>
            <Button variant='outline' onClick={() => setBuildOpen(false)}>{t('common.cancel')}</Button>
            <Button disabled={!buildOutDir.trim() || buildMut.isPending} onClick={() => buildMut.mutate()}>
              {t('common.run')}
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>

      <Dialog open={exportOpen} onOpenChange={setExportOpen}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle>{t('files.exportPrompt')}</DialogTitle>
          </DialogHeader>
          <div className='space-y-3'>
            <div className='space-y-1'>
              <Label>{t('files.onlyLayers')}</Label>
              <Input value={exportOnly} onChange={(e) => setExportOnly(e.target.value)} className='text-[13px]' />
            </div>
            <div className='space-y-1'>
              <Label>{t('files.excludeLayers')}</Label>
              <Input value={exportExclude} onChange={(e) => setExportExclude(e.target.value)} className='text-[13px]' />
            </div>
          </div>
          <DialogFooter>
            <Button variant='outline' onClick={() => setExportOpen(false)}>{t('common.cancel')}</Button>
            <Button disabled={exportMut.isPending} onClick={() => exportMut.mutate()}>
              {t('common.run')}
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>

      <ConfirmDialog
        open={deleteOpen}
        onOpenChange={setDeleteOpen}
        title={t('common.delete')}
        desc={t('files.deleteConfirm')}
        destructive
        confirmText={t('common.delete')}
        handleConfirm={() => deleteMut.mutate()}
      />

      <ConfirmDialog
        open={Boolean(pendingSwitchPath)}
        onOpenChange={(o) => !o && setPendingSwitchPath(null)}
        title={t('files.dirty')}
        desc={t('files.unsavedLeave')}
        destructive
        confirmText={t('common.confirm')}
        handleConfirm={() => {
          const next = pendingSwitchPath
          setPendingSwitchPath(null)
          if (next) void loadFileNow(next)
        }}
      />
    </Main>
  )
}

function FolderTreeEmptyIcon() {
  return <FileText className='size-8 opacity-40' />
}
