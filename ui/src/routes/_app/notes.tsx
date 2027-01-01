import { useMemo, useState } from 'react'
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { createFileRoute, useNavigate } from '@tanstack/react-router'
import { CheckSquare, ExternalLink, RefreshCw, Send, ShieldAlert, Square } from 'lucide-react'
import { toast } from 'sonner'
import { api } from '@/lib/api'
import { useApiCfg, useT, useWorkbenchStore } from '@/stores/workbench-store'
import { Alert, AlertDescription } from '@/components/ui/alert'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card'
import { Input } from '@/components/ui/input'
import { Skeleton } from '@/components/ui/skeleton'
import { Main } from '@/components/layout/main'

export const Route = createFileRoute('/_app/notes')({
  component: NotesPage,
})

interface NoteItem {
  lineIndex: number
  kind: 'todo' | 'bullet' | 'subheading' | 'quote' | 'text'
  checked: boolean
  text: string
}

interface NoteSection {
  title: string
  items: NoteItem[]
}

function parseQuickNotes(markdown: string): NoteSection[] {
  const lines = markdown.replace(/\r\n/g, '\n').split('\n')
  const sections: NoteSection[] = []
  let current: NoteSection = { title: 'QUICK_NOTES', items: [] }

  lines.forEach((rawLine, lineIndex) => {
    const trimmed = rawLine.trim()
    if (trimmed.startsWith('## ')) {
      if (current.items.length > 0 || sections.length > 0) {
        sections.push(current)
      }
      current = { title: trimmed.slice(3).trim() || '—', items: [] }
      return
    }
    if (trimmed.startsWith('# ') && lineIndex === 0) {
      current.title = trimmed.slice(2).trim() || 'QUICK_NOTES'
      return
    }
    if (!trimmed || trimmed.startsWith('<!--')) return

    const todoMatch = trimmed.match(/^-\s*\[([ xX])\]\s*(.*)$/)
    if (todoMatch) {
      current.items.push({
        lineIndex,
        kind: 'todo',
        checked: todoMatch[1].toLowerCase() === 'x',
        text: todoMatch[2].trim(),
      })
      return
    }
    if (trimmed.startsWith('### ')) {
      current.items.push({
        lineIndex,
        kind: 'subheading',
        checked: false,
        text: trimmed.slice(4).trim(),
      })
      return
    }
    if (trimmed.startsWith('> ')) {
      current.items.push({
        lineIndex,
        kind: 'quote',
        checked: false,
        text: trimmed.slice(2).trim(),
      })
      return
    }
    if (trimmed.startsWith('- ') || trimmed.startsWith('* ')) {
      current.items.push({
        lineIndex,
        kind: 'bullet',
        checked: false,
        text: trimmed.slice(2).trim(),
      })
      return
    }
    current.items.push({
      lineIndex,
      kind: 'text',
      checked: false,
      text: trimmed,
    })
  })

  if (current.items.length > 0 || sections.length === 0) {
    sections.push(current)
  }
  return sections.filter((s) => s.title !== 'QUICK_NOTES' || s.items.length > 0)
}

function NotesPage() {
  const t = useT()
  const cfg = useApiCfg()
  const qc = useQueryClient()
  const navigate = useNavigate()
  const activeProject = useWorkbenchStore((s) => s.activeProject)
  const setPendingOpenFile = useWorkbenchStore((s) => s.setPendingOpenFile)
  const [text, setText] = useState('')

  const healthQ = useQuery({ queryKey: ['health', cfg.baseUrl, cfg.token], queryFn: () => api.health(cfg) })
  const projectsQ = useQuery({ queryKey: ['projects', cfg.baseUrl, cfg.token], queryFn: () => api.projects(cfg) })
  const notesQ = useQuery({
    queryKey: ['quick-notes', cfg.baseUrl, cfg.token, activeProject],
    queryFn: () => api.getQuickNotes(cfg, activeProject),
    enabled: Boolean(activeProject),
  })

  const readOnly = Boolean(healthQ.data?.read_only)
  const projectInfo = projectsQ.data?.projects.find((p) => p.id === activeProject)
  const notesRelPath = projectInfo
    ? [projectInfo.path, projectInfo.project_subpath, 'QUICK_NOTES.md'].filter(Boolean).join('/')
    : ''

  const sections = useMemo(() => parseQuickNotes(notesQ.data?.content ?? ''), [notesQ.data?.content])

  const refreshMut = useMutation({
    mutationFn: () => api.refreshQuickNotes(cfg, activeProject),
    onSuccess: () => {
      toast.success(t('notes.refreshed'))
      void qc.invalidateQueries({ queryKey: ['quick-notes'] })
    },
    onError: (err) => toast.error(err instanceof Error ? err.message : String(err)),
  })

  const captureMut = useMutation({
    mutationFn: () => api.captureNote(cfg, activeProject, text),
    onSuccess: () => {
      setText('')
      toast.success(t('notes.captured'))
      void qc.invalidateQueries({ queryKey: ['quick-notes'] })
    },
    onError: (err) => toast.error(err instanceof Error ? err.message : String(err)),
  })

  const toggleTodoMut = useMutation({
    mutationFn: async ({ lineIndex, nextChecked }: { lineIndex: number; nextChecked: boolean }) => {
      if (!notesRelPath) throw new Error('QUICK_NOTES.md path unavailable')
      const file = await api.readFile(cfg, notesRelPath)
      const lines = file.content.replace(/\r\n/g, '\n').split('\n')
      if (lineIndex < 0 || lineIndex >= lines.length) {
        throw new Error('line out of range')
      }
      lines[lineIndex] = lines[lineIndex].replace(
        /^(\s*-\s*\[)([ xX])(\])/,
        `$1${nextChecked ? 'x' : ' '}$3`,
      )
      await api.writeFile(cfg, notesRelPath, lines.join('\n'), file.sha256)
    },
    onSuccess: () => {
      toast.success(t('notes.todoUpdated'))
      void qc.invalidateQueries({ queryKey: ['quick-notes'] })
    },
    onError: (err) => toast.error(err instanceof Error ? err.message : String(err)),
  })

  function openInEditor() {
    if (!notesRelPath) return
    setPendingOpenFile(notesRelPath)
    void navigate({ to: '/files' })
  }

  return (
    <Main className='space-y-4 p-4 md:p-6'>
      <div className='flex flex-wrap items-center justify-between gap-2'>
        <div className='min-w-0'>
          <h1 className='text-2xl font-semibold tracking-tight'>{t('notes.title')}</h1>
          <p className='mt-0.5 truncate text-[13px] text-muted-foreground tabular-nums'>
            {activeProject || '—'} · {t('notes.sectionsCount', { n: sections.length })}
          </p>
        </div>
        <div className='flex flex-wrap gap-2'>
          <Button
            size='sm'
            variant='outline'
            disabled={!notesRelPath}
            onClick={openInEditor}
          >
            <ExternalLink className='size-4' />
            {t('notes.openEditor')}
          </Button>
          <Button
            size='sm'
            variant='outline'
            disabled={readOnly || !activeProject || refreshMut.isPending}
            onClick={() => refreshMut.mutate()}
          >
            <RefreshCw className='size-4' />
            {t('notes.refreshSkeleton')}
          </Button>
        </div>
      </div>

      {readOnly && (
        <Alert>
          <ShieldAlert className='size-4' />
          <AlertDescription className='text-[13px]'>{t('files.readOnlyNotice')}</AlertDescription>
        </Alert>
      )}

      <Card>
        <CardHeader>
          <CardTitle className='text-base'>{t('notes.captureLabel')}</CardTitle>
        </CardHeader>
        <CardContent>
          <form
            className='flex flex-col gap-2 sm:flex-row'
            onSubmit={(e) => {
              e.preventDefault()
              if (text.trim() && activeProject && !readOnly) captureMut.mutate()
            }}
          >
            <Input
              value={text}
              onChange={(e) => setText(e.target.value)}
              placeholder={t('notes.capturePlaceholder')}
              disabled={readOnly || !activeProject}
              className='flex-1'
            />
            <Button
              type='submit'
              disabled={readOnly || !text.trim() || !activeProject || captureMut.isPending}
            >
              <Send className='size-4' />
              {t('notes.captureSubmit')}
            </Button>
          </form>
        </CardContent>
      </Card>

      {notesQ.isLoading ? (
        <div className='space-y-3'>
          <Skeleton className='h-28 w-full' />
          <Skeleton className='h-28 w-full' />
        </div>
      ) : notesQ.isError ? (
        <div className='rounded-lg border border-destructive/40 p-6 text-[13px] text-destructive'>
          {notesQ.error instanceof Error ? notesQ.error.message : t('errors.network')}
        </div>
      ) : sections.length === 0 ? (
        <div className='rounded-lg border border-border p-10 text-center text-[13px] text-muted-foreground'>
          {t('common.empty')}
        </div>
      ) : (
        <div className='grid gap-3 lg:grid-cols-2'>
          {sections.map((sec, idx) => (
            <Card key={`${sec.title}-${idx}`} className='min-w-0'>
              <CardHeader className='flex flex-row items-center justify-between gap-2 pb-2'>
                <CardTitle className='truncate text-base'>{sec.title}</CardTitle>
                <Badge variant='secondary' className='shrink-0 tabular-nums'>
                  {t('notes.itemsCount', { n: sec.items.length })}
                </Badge>
              </CardHeader>
              <CardContent>
                {sec.items.length === 0 ? (
                  <p className='text-[13px] text-muted-foreground'>{t('notes.sectionEmpty')}</p>
                ) : (
                  <ul className='space-y-2'>
                    {sec.items.map((item) => (
                      <li key={item.lineIndex} className='min-w-0'>
                        {item.kind === 'todo' ? (
                          <button
                            type='button'
                            role='checkbox'
                            aria-checked={item.checked}
                            disabled={readOnly || !notesRelPath || toggleTodoMut.isPending}
                            onClick={() =>
                              toggleTodoMut.mutate({
                                lineIndex: item.lineIndex,
                                nextChecked: !item.checked,
                              })
                            }
                            className='flex w-full items-start gap-2 rounded-md border border-border/70 px-2.5 py-2 text-start text-[13px] transition-colors hover:bg-accent/40 disabled:cursor-not-allowed disabled:opacity-60'
                          >
                            {item.checked ? (
                              <CheckSquare className='mt-0.5 size-4 shrink-0 text-ok' />
                            ) : (
                              <Square className='mt-0.5 size-4 shrink-0 text-muted-foreground' />
                            )}
                            <span
                              className={`min-w-0 flex-1 break-words ${
                                item.checked ? 'text-muted-foreground line-through' : ''
                              }`}
                            >
                              {item.text}
                            </span>
                          </button>
                        ) : item.kind === 'subheading' ? (
                          <div className='pt-1 text-[13px] font-semibold text-foreground'>
                            {item.text}
                          </div>
                        ) : item.kind === 'quote' ? (
                          <div className='rounded-e-md border-s-2 border-border bg-muted/20 px-3 py-1.5 text-[13px] text-muted-foreground break-words'>
                            {item.text}
                          </div>
                        ) : (
                          <div className='flex items-start gap-2 rounded-md bg-muted/25 px-2.5 py-1.5 text-[13px]'>
                            {item.kind === 'bullet' && (
                              <span className='mt-1.5 size-1.5 shrink-0 rounded-full bg-muted-foreground' />
                            )}
                            <span className='min-w-0 flex-1 break-words text-foreground/90'>
                              {item.text}
                            </span>
                          </div>
                        )}
                      </li>
                    ))}
                  </ul>
                )}
              </CardContent>
            </Card>
          ))}
        </div>
      )}
    </Main>
  )
}
