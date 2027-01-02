import { useRef, useState } from 'react'
import { useQueryClient } from '@tanstack/react-query'
import { createFileRoute } from '@tanstack/react-router'
import { Download, Eye, Palette, Plus, RotateCcw, Trash2, Upload } from 'lucide-react'
import { toast } from 'sonner'
import { useTheme } from '@/context/theme-provider'
import { isEmbedded, type HostKind } from '@/lib/host-bridge'
import { getDefaultThemeCss, triggerCssDownload } from '@/lib/theme-pack'
import { useT, useWorkbenchStore } from '@/stores/workbench-store'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card'
import { Input } from '@/components/ui/input'
import { Label } from '@/components/ui/label'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select'
import { Textarea } from '@/components/ui/textarea'
import { PasswordInput } from '@/components/password-input'
import { Main } from '@/components/layout/main'

export const Route = createFileRoute('/_app/settings')({
  component: SettingsPage,
})

const HOST_KINDS: HostKind[] = [
  'standalone',
  'tauri',
  'vscode-sidebar',
  'vscode-tab',
  'st-extension',
  'helper-script',
  'userscript',
  'browser-extension',
  'simulator',
]

function SettingsPage() {
  const t = useT()
  const qc = useQueryClient()
  const {
    theme,
    setTheme,
    customPack,
    previewCss,
    lastPackResult,
    saveThemePack,
    resetThemePack,
    setPreviewThemeCss,
  } = useTheme()
  const apiBaseUrl = useWorkbenchStore((s) => s.apiBaseUrl)
  const apiEndpoints = useWorkbenchStore((s) => s.apiEndpoints)
  const apiToken = useWorkbenchStore((s) => s.apiToken)
  const locale = useWorkbenchStore((s) => s.locale)
  const hostContext = useWorkbenchStore((s) => s.hostContext)
  const setApiBaseUrl = useWorkbenchStore((s) => s.setApiBaseUrl)
  const addApiEndpoint = useWorkbenchStore((s) => s.addApiEndpoint)
  const removeApiEndpoint = useWorkbenchStore((s) => s.removeApiEndpoint)
  const setApiToken = useWorkbenchStore((s) => s.setApiToken)
  const resetConnection = useWorkbenchStore((s) => s.resetConnection)
  const setLocale = useWorkbenchStore((s) => s.setLocale)
  const setHostContext = useWorkbenchStore((s) => s.setHostContext)

  const [baseDraft, setBaseDraft] = useState(apiBaseUrl)
  const [newEndpoint, setNewEndpoint] = useState('')
  const [tokenDraft, setTokenDraft] = useState(apiToken)
  const [simHost, setSimHost] = useState<HostKind>(hostContext.host)
  const [simLayout, setSimLayout] = useState<'full' | 'compact'>(hostContext.layout ?? 'full')
  const [simCharacter, setSimCharacter] = useState(hostContext.character ?? '')
  const [packName, setPackName] = useState(customPack?.name ?? '')
  const [packCss, setPackCss] = useState(customPack?.css ?? '')
  const fileInputRef = useRef<HTMLInputElement | null>(null)

  async function handleImportCssFile(file: File | null) {
    if (!file) return
    const text = await file.text()
    setPackName(file.name)
    setPackCss(text)
    setPreviewThemeCss(text)
  }

  function handleSavePack() {
    const res = saveThemePack(packName || 'custom-theme.css', packCss)
    if (res.rejected || res.declarationCount === 0) {
      toast.error(t('settings.themePackInvalid'))
      return
    }
    if (res.warnings.length > 0) {
      toast.warning(t('settings.themePackWarnings', { n: res.warnings.length }))
    }
    toast.success(t('settings.themePackSaved'))
  }

  function handleResetPack() {
    resetThemePack()
    setPackName('')
    setPackCss('')
    toast.success(t('settings.themePackResetDone'))
  }

  function applyConn() {
    setApiBaseUrl(baseDraft)
    setApiToken(tokenDraft)
    if (baseDraft.trim()) addApiEndpoint(baseDraft.trim())
    void qc.invalidateQueries()
    toast.success(t('ops.actionDone'))
  }

  function handleAddEndpoint() {
    const val = newEndpoint.trim()
    if (!val) return
    addApiEndpoint(val)
    setNewEndpoint('')
    toast.success(t('ops.actionDone'))
  }

  return (
    <Main className='space-y-4 p-4 md:p-6'>
      <h1 className='text-2xl font-semibold tracking-tight'>{t('settings.title')}</h1>

      <div className='grid gap-4 lg:grid-cols-2'>
        <Card className='min-w-0'>
          <CardHeader>
            <CardTitle className='text-base'>{t('settings.connectionTitle')}</CardTitle>
          </CardHeader>
          <CardContent className='space-y-4'>
            <div className='space-y-1.5'>
              <Label htmlFor='settings-base-url'>{t('settings.baseUrl')}</Label>
              <Input
                id='settings-base-url'
                value={baseDraft}
                onChange={(e) => setBaseDraft(e.target.value)}
                placeholder={t('settings.endpointPlaceholder')}
                className='text-[13px]'
              />
            </div>

            <div className='space-y-2'>
              <Label>{t('settings.endpointList')}</Label>
              <div className='space-y-1.5'>
                {apiEndpoints.map((ep) => {
                  const isActive = ep === apiBaseUrl
                  return (
                    <div
                      key={ep || '__same_origin__'}
                      className={`flex items-center justify-between gap-2 rounded-md border px-2.5 py-1.5 text-[13px] ${
                        isActive ? 'border-ring bg-accent/40' : 'border-border'
                      }`}
                    >
                      <span className='min-w-0 flex-1 truncate'>
                        {ep || t('settings.sameOrigin')}
                      </span>
                      <div className='flex shrink-0 items-center gap-1'>
                        {isActive ? (
                          <Badge variant='secondary' className='text-xs'>
                            {t('settings.active')}
                          </Badge>
                        ) : (
                          <Button
                            size='sm'
                            variant='ghost'
                            className='h-7 px-2 text-xs'
                            onClick={() => {
                              setBaseDraft(ep)
                              setApiBaseUrl(ep)
                              void qc.invalidateQueries()
                            }}
                          >
                            {t('settings.useEndpoint')}
                          </Button>
                        )}
                        {ep && (
                          <Button
                            size='icon'
                            variant='ghost'
                            className='size-7 text-muted-foreground hover:text-destructive'
                            aria-label={`${t('settings.removeEndpoint')} ${ep}`}
                            onClick={() => {
                              removeApiEndpoint(ep)
                              if (baseDraft === ep) setBaseDraft('')
                            }}
                          >
                            <Trash2 className='size-3.5' />
                          </Button>
                        )}
                      </div>
                    </div>
                  )
                })}
              </div>
              <div className='flex gap-2'>
                <Input
                  value={newEndpoint}
                  onChange={(e) => setNewEndpoint(e.target.value)}
                  placeholder={t('settings.endpointPlaceholder')}
                  className='text-[13px]'
                />
                <Button size='sm' variant='outline' onClick={handleAddEndpoint} disabled={!newEndpoint.trim()}>
                  <Plus className='size-4' />
                  {t('settings.addEndpoint')}
                </Button>
              </div>
            </div>

            <div className='space-y-1.5'>
              <Label htmlFor='settings-token'>{t('settings.token')}</Label>
              <PasswordInput
                id='settings-token'
                value={tokenDraft}
                onChange={(e) => setTokenDraft(e.target.value)}
                autoComplete='off'
                className='text-[13px]'
              />
            </div>
            <div className='flex flex-wrap gap-2'>
              <Button onClick={applyConn}>{t('common.apply')}</Button>
              <Button
                variant='outline'
                onClick={() => {
                  setBaseDraft('')
                  setTokenDraft('')
                  resetConnection()
                  void qc.invalidateQueries()
                }}
              >
                {t('common.resetDefault')}
              </Button>
            </div>
          </CardContent>
        </Card>

        <div className='min-w-0 space-y-4'>
          <Card>
            <CardHeader>
              <CardTitle className='text-base'>
                {t('settings.localeTitle')} & {t('settings.themeTitle')}
              </CardTitle>
            </CardHeader>
            <CardContent className='flex flex-wrap gap-2'>
              <Button
                size='sm'
                variant={locale === 'zh-CN' ? 'default' : 'outline'}
                onClick={() => setLocale('zh-CN')}
              >
                简体中文
              </Button>
              <Button
                size='sm'
                variant={locale === 'en-US' ? 'default' : 'outline'}
                onClick={() => setLocale('en-US')}
              >
                English
              </Button>
              <div className='mx-1 hidden h-8 w-px bg-border sm:block' />
              <Button
                size='sm'
                variant={theme === 'dark' ? 'default' : 'outline'}
                onClick={() => setTheme('dark')}
              >
                {t('common.themeDark')}
              </Button>
              <Button
                size='sm'
                variant={theme === 'light' ? 'default' : 'outline'}
                onClick={() => setTheme('light')}
              >
                {t('common.themeLight')}
              </Button>
              <Button
                size='sm'
                variant={theme === 'system' ? 'default' : 'outline'}
                onClick={() => setTheme('system')}
              >
                {t('common.themeSystem')}
              </Button>
            </CardContent>
          </Card>

          <Card>
            <CardHeader>
              <div className='flex flex-wrap items-center justify-between gap-2'>
                <CardTitle className='text-base'>{t('settings.bridgeTitle')}</CardTitle>
                <Badge variant='outline'>
                  {isEmbedded() ? t('settings.bridgeEmbedded') : t('settings.bridgeStandalone')}
                </Badge>
              </div>
              <CardDescription className='text-[13px]'>{t('settings.bridgeDesc')}</CardDescription>
            </CardHeader>
            <CardContent className='space-y-3'>
              <div className='grid gap-3 sm:grid-cols-2'>
                <div className='space-y-1.5'>
                  <Label htmlFor='sim-host'>{t('settings.hostType')}</Label>
                  <Select value={simHost} onValueChange={(v) => setSimHost(v as HostKind)}>
                    <SelectTrigger id='sim-host' className='text-[13px]'>
                      <SelectValue />
                    </SelectTrigger>
                    <SelectContent>
                      {HOST_KINDS.map((hk) => (
                        <SelectItem key={hk} value={hk} className='text-[13px]'>
                          {hk}
                        </SelectItem>
                      ))}
                    </SelectContent>
                  </Select>
                </div>
                <div className='space-y-1.5'>
                  <Label htmlFor='sim-layout'>{t('settings.layoutMode')}</Label>
                  <Select
                    value={simLayout}
                    onValueChange={(v) => setSimLayout(v as 'full' | 'compact')}
                  >
                    <SelectTrigger id='sim-layout' className='text-[13px]'>
                      <SelectValue />
                    </SelectTrigger>
                    <SelectContent>
                      <SelectItem value='full' className='text-[13px]'>
                        {t('settings.layoutFull')}
                      </SelectItem>
                      <SelectItem value='compact' className='text-[13px]'>
                        {t('settings.layoutCompact')}
                      </SelectItem>
                    </SelectContent>
                  </Select>
                </div>
              </div>
              <div className='space-y-1.5'>
                <Label htmlFor='sim-char'>{t('settings.characterLabel')}</Label>
                <Input
                  id='sim-char'
                  value={simCharacter}
                  onChange={(e) => setSimCharacter(e.target.value)}
                  className='text-[13px]'
                />
              </div>
              <div className='flex flex-wrap items-center justify-between gap-2 pt-1'>
                <div className='flex flex-wrap items-center gap-1.5 text-[13px] text-muted-foreground'>
                  <span>{t('settings.currentContext')}:</span>
                  <Badge variant='secondary'>{hostContext.host}</Badge>
                  <Badge variant='outline'>{hostContext.layout ?? 'full'}</Badge>
                </div>
                <Button
                  size='sm'
                  variant='outline'
                  onClick={() => {
                    setHostContext({
                      host: simHost,
                      layout: simLayout,
                      character: simCharacter.trim() || undefined,
                    })
                    toast.success(t('ops.actionDone'))
                  }}
                >
                  {t('settings.bridgeSend')}
                </Button>
              </div>
            </CardContent>
          </Card>
        </div>
      </div>

      <Card>
        <CardHeader>
          <div className='flex flex-wrap items-center justify-between gap-2'>
            <CardTitle className='flex items-center gap-2 text-base'>
              <Palette className='size-4 text-info' />
              {t('settings.themePackTitle')}
            </CardTitle>
            <Badge variant={customPack ? 'default' : 'secondary'}>
              {t('settings.themePackActive')}: {customPack ? customPack.name : t('settings.themePackBuiltIn')}
            </Badge>
          </div>
          <CardDescription className='text-[13px]'>{t('settings.themePackDesc')}</CardDescription>
        </CardHeader>
        <CardContent className='space-y-4'>
          <div className='grid gap-3 md:grid-cols-2'>
            <div className='space-y-1.5'>
              <Label htmlFor='theme-pack-name'>{t('settings.themePackName')}</Label>
              <Input
                id='theme-pack-name'
                value={packName}
                onChange={(e) => setPackName(e.target.value)}
                placeholder='warm-slate.css'
                className='text-[13px]'
              />
            </div>
            <div className='flex flex-wrap items-end gap-2'>
              <input
                ref={fileInputRef}
                type='file'
                accept='.css,text/css'
                className='hidden'
                onChange={(e) => {
                  const f = e.target.files?.[0] ?? null
                  void handleImportCssFile(f)
                  e.currentTarget.value = ''
                }}
              />
              <Button size='sm' variant='outline' onClick={() => fileInputRef.current?.click()}>
                <Upload className='size-4' />
                {t('settings.themePackImportFile')}
              </Button>
              <Button
                size='sm'
                variant='outline'
                onClick={() => triggerCssDownload('tavernkit-default-dark.css', getDefaultThemeCss('dark'))}
              >
                <Download className='size-4' />
                {t('settings.themePackExportDark')}
              </Button>
            </div>
          </div>

          <div className='space-y-1.5'>
            <Label htmlFor='theme-pack-css'>{t('settings.themePackCss')}</Label>
            <Textarea
              id='theme-pack-css'
              rows={7}
              value={packCss}
              onChange={(e) => setPackCss(e.target.value)}
              placeholder={t('settings.themePackPlaceholder')}
              className='text-[13px]'
            />
          </div>

          {lastPackResult && lastPackResult.warnings.length > 0 && (
            <div className='rounded-md border border-warn/40 bg-warn/10 px-3 py-2 text-[13px] text-warn'>
              {t('settings.themePackWarnings', { n: lastPackResult.warnings.length })}
            </div>
          )}

          <div className='flex flex-wrap items-center gap-2'>
            <Button size='sm' onClick={handleSavePack} disabled={!packCss.trim()}>
              {t('settings.themePackApplySave')}
            </Button>
            {previewCss !== null ? (
              <Button size='sm' variant='secondary' onClick={() => setPreviewThemeCss(null)}>
                {t('settings.themePackCancelPreview')}
              </Button>
            ) : (
              <Button
                size='sm'
                variant='outline'
                disabled={!packCss.trim()}
                onClick={() => setPreviewThemeCss(packCss)}
              >
                <Eye className='size-4' />
                {t('settings.themePackPreview')}
              </Button>
            )}
            <Button size='sm' variant='ghost' onClick={handleResetPack}>
              <RotateCcw className='size-4' />
              {t('settings.themePackReset')}
            </Button>
          </div>
        </CardContent>
      </Card>
    </Main>
  )
}
