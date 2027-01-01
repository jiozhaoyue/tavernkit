import { useEffect, useRef } from 'react'
import * as monaco from 'monaco-editor'
import { useTheme } from '@/context/theme-provider'

// Configure strictly local bundled Worker (zero external CDN).
let workerConfigured = false
function ensureMonacoEnv() {
  if (workerConfigured) return
  workerConfigured = true
  self.MonacoEnvironment = {
    getWorker() {
      return new Worker(
        new URL('../workers/monaco.worker.ts', import.meta.url),
        { type: 'module' },
      )
    },
  }
}

interface MonacoCodeEditorProps {
  value: string
  language: string
  readOnly?: boolean
  onChange: (value: string) => void
  onSave?: () => void
}

export default function MonacoCodeEditor({
  value,
  language,
  readOnly = false,
  onChange,
  onSave,
}: MonacoCodeEditorProps) {
  const containerRef = useRef<HTMLDivElement | null>(null)
  const editorRef = useRef<monaco.editor.IStandaloneCodeEditor | null>(null)
  const onChangeRef = useRef(onChange)
  const onSaveRef = useRef(onSave)
  onChangeRef.current = onChange
  onSaveRef.current = onSave
  const { resolvedTheme } = useTheme()

  useEffect(() => {
    ensureMonacoEnv()
    if (!containerRef.current) return
    const ed = monaco.editor.create(containerRef.current, {
      value,
      language,
      theme: resolvedTheme === 'dark' ? 'vs-dark' : 'vs',
      readOnly,
      automaticLayout: true,
      minimap: { enabled: false },
      fontSize: 13,
      fontFamily: "'JetBrains Mono', ui-monospace, monospace",
      wordWrap: 'on',
      scrollBeyondLastLine: false,
      lineNumbersMinChars: 3,
      padding: { top: 10, bottom: 10 },
    })
    ed.onDidChangeModelContent(() => {
      onChangeRef.current(ed.getValue())
    })
    ed.addCommand(monaco.KeyMod.CtrlCmd | monaco.KeyCode.KeyS, () => {
      onSaveRef.current?.()
    })
    editorRef.current = ed
    return () => {
      ed.dispose()
      editorRef.current = null
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [])

  useEffect(() => {
    const ed = editorRef.current
    if (!ed) return
    monaco.editor.setTheme(resolvedTheme === 'dark' ? 'vs-dark' : 'vs')
  }, [resolvedTheme])

  useEffect(() => {
    const ed = editorRef.current
    if (!ed) return
    ed.updateOptions({ readOnly })
    const model = ed.getModel()
    if (model) {
      monaco.editor.setModelLanguage(model, language)
    }
    if (ed.getValue() !== value) {
      ed.setValue(value)
    }
  }, [value, language, readOnly])

  return <div ref={containerRef} className='h-full min-h-[360px] w-full' />
}

interface MonacoDiffViewerProps {
  original: string
  modified: string
  language: string
}

export function MonacoDiffViewer({ original, modified, language }: MonacoDiffViewerProps) {
  const containerRef = useRef<HTMLDivElement | null>(null)
  const { resolvedTheme } = useTheme()

  useEffect(() => {
    ensureMonacoEnv()
    if (!containerRef.current) return
    const diff = monaco.editor.createDiffEditor(containerRef.current, {
      theme: resolvedTheme === 'dark' ? 'vs-dark' : 'vs',
      readOnly: true,
      automaticLayout: true,
      renderSideBySide: true,
      fontSize: 12,
      fontFamily: "'JetBrains Mono', ui-monospace, monospace",
    })
    const origModel = monaco.editor.createModel(original, language)
    const modModel = monaco.editor.createModel(modified, language)
    diff.setModel({ original: origModel, modified: modModel })
    return () => {
      diff.dispose()
      origModel.dispose()
      modModel.dispose()
    }
  }, [original, modified, language, resolvedTheme])

  return <div ref={containerRef} className='h-full min-h-[360px] w-full' />
}
