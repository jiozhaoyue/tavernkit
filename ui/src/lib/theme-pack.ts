import defaultDarkCss from '@/styles/themes/default-dark.css?raw'
import defaultLightCss from '@/styles/themes/default-light.css?raw'

export const THEME_PACK_STYLE_ID = 'tk-theme-pack'
export const THEME_PACK_STORAGE_KEY = 'tavernkit-custom-theme-pack-v1'
export const MAX_THEME_PACK_BYTES = 64 * 1024

export interface CustomThemePack {
  name: string
  css: string
  updatedAt: string
}

export interface SanitizedThemeResult {
  css: string
  warnings: string[]
  ruleCount: number
  declarationCount: number
  rejected: boolean
}

const ALLOWED_SELECTORS = [
  /^:root$/,
  /^:root\.dark$/,
  /^:root\.light$/,
  /^\.dark$/,
  /^\.light$/,
  /^\[data-tk-theme=['"]?(dark|light|custom)['"]?\]$/,
]

const DANGEROUS_VALUE_RE = /(?:expression\s*\(|javascript:|vbscript:|behavior\s*:|-moz-binding\s*:|url\s*\()/i

function isAllowedSelector(sel: string): boolean {
  const normalized = sel.trim().replace(/\s+/g, ' ')
  return ALLOWED_SELECTORS.some((re) => re.test(normalized))
}

function stripComments(raw: string): string {
  return raw.replace(/\/\*[\s\S]*?\*\//g, '')
}

// Keep RFC --tk-* aliases synchronized back to shadcn/ui tokens so themes authored
// against either variable set apply consistently across every component.
const TK_TO_SHADCN_ALIASES: Record<string, string> = {
  '--tk-bg': '--background',
  '--tk-surface': '--card',
  '--tk-surface-raised': '--popover',
  '--tk-border': '--border',
  '--tk-text': '--foreground',
  '--tk-text-muted': '--muted-foreground',
  '--tk-accent': '--sidebar-primary',
  '--tk-accent-soft': '--accent',
  '--tk-success': '--ok',
  '--tk-warning': '--warn',
  '--tk-danger': '--destructive',
  '--tk-radius-card': '--radius',
}

export function sanitizeThemeCss(raw: string): SanitizedThemeResult {
  const warnings: string[] = []
  if (typeof raw !== 'string') {
    return { css: '', warnings: ['Theme CSS must be text.'], ruleCount: 0, declarationCount: 0, rejected: true }
  }

  const byteLen = new TextEncoder().encode(raw).length
  if (byteLen > MAX_THEME_PACK_BYTES) {
    return {
      css: '',
      warnings: [`Theme CSS exceeds ${MAX_THEME_PACK_BYTES / 1024} KiB limit.`],
      ruleCount: 0,
      declarationCount: 0,
      rejected: true,
    }
  }

  // Defang embedded HTML tags (e.g. closing style or script markup) before parsing blocks.
  let cleaned = raw
  if (/<\s*\/?\s*style/i.test(cleaned)) {
    warnings.push('Removed embedded <style> tag markup.')
    cleaned = cleaned.replace(/<\s*\/?\s*style[^>]*>/gi, '')
  }
  if (/<script[\s\S]*?<\/script>/i.test(cleaned) || /<[a-z!/][^>]*>/i.test(cleaned)) {
    warnings.push('Removed embedded HTML markup.')
    cleaned = cleaned.replace(/<script[\s\S]*?<\/script>/gi, '').replace(/<[a-z!/][^>]*>/gi, '')
  }
  cleaned = stripComments(cleaned)

  // Remove @import and other top-level at-rules to guarantee offline zero-CDN isolation.
  cleaned = cleaned.replace(/@import\b[^;]*;?/gi, () => {
    warnings.push('Removed @import rule (external CSS imports are blocked).')
    return ''
  })

  const blocks: string[] = []
  let ruleCount = 0
  let declarationCount = 0
  const blockRe = /([^{}]+)\{([^{}]*)\}/g
  let match: RegExpExecArray | null

  while ((match = blockRe.exec(cleaned)) !== null) {
    const rawSelectors = match[1].replace(/<!--|-->/g, '').trim()
    const rawBody = match[2]
    if (!rawSelectors || rawSelectors.startsWith('@')) {
      warnings.push(`Skipped unsupported block "${rawSelectors.slice(0, 40)}".`)
      continue
    }

    const validSelectors = rawSelectors
      .split(',')
      .map((s) => s.trim())
      .filter((s) => {
        if (isAllowedSelector(s)) return true
        warnings.push(`Blocked selector "${s.slice(0, 48)}".`)
        return false
      })
    if (validSelectors.length === 0) continue

    const safeDecls: string[] = []
    const aliasDecls: string[] = []

    for (const part of rawBody.split(';')) {
      const idx = part.indexOf(':')
      if (idx === -1) continue
      const prop = part.slice(0, idx).trim()
      const val = part.slice(idx + 1).trim()
      if (!prop || !val) continue

      if (!/^--[a-zA-Z0-9-]+$/.test(prop)) {
        warnings.push(`Skipped non-variable property "${prop.slice(0, 40)}".`)
        continue
      }
      if (DANGEROUS_VALUE_RE.test(val) || /[<>\\]/.test(val)) {
        warnings.push(`Blocked unsafe value for "${prop}".`)
        continue
      }

      safeDecls.push(`  ${prop}: ${val};`)
      declarationCount += 1

      const shadcnAlias = TK_TO_SHADCN_ALIASES[prop]
      if (shadcnAlias && !rawBody.includes(`${shadcnAlias}:`)) {
        aliasDecls.push(`  ${shadcnAlias}: var(${prop});`)
      }
    }

    if (safeDecls.length === 0) continue
    blocks.push(`${validSelectors.join(',\n')} {\n${[...safeDecls, ...aliasDecls].join('\n')}\n}`)
    ruleCount += 1
  }

  return {
    css: blocks.join('\n\n'),
    warnings: [...new Set(warnings)],
    ruleCount,
    declarationCount,
    rejected: false,
  }
}

export function getDefaultThemeCss(resolvedTheme: 'dark' | 'light'): string {
  return resolvedTheme === 'dark' ? defaultDarkCss : defaultLightCss
}

export function loadCustomThemePack(): CustomThemePack | null {
  if (typeof window === 'undefined') return null
  try {
    const raw = window.localStorage.getItem(THEME_PACK_STORAGE_KEY)
    if (!raw) return null
    const parsed = JSON.parse(raw) as Partial<CustomThemePack>
    if (typeof parsed.css !== 'string' || typeof parsed.name !== 'string') return null
    return {
      name: parsed.name,
      css: parsed.css,
      updatedAt: typeof parsed.updatedAt === 'string' ? parsed.updatedAt : '',
    }
  } catch {
    return null
  }
}

export function saveCustomThemePack(pack: { name: string; css: string }): {
  saved: CustomThemePack | null
  result: SanitizedThemeResult
} {
  const result = sanitizeThemeCss(pack.css)
  if (result.rejected || result.declarationCount === 0) {
    return { saved: null, result }
  }
  const saved: CustomThemePack = {
    name: pack.name.trim() || 'custom-theme.css',
    css: result.css,
    updatedAt: new Date().toISOString(),
  }
  if (typeof window !== 'undefined') {
    try {
      window.localStorage.setItem(THEME_PACK_STORAGE_KEY, JSON.stringify(saved))
    } catch {
      // Storage quota errors fall back to session-only live application.
    }
  }
  return { saved, result }
}

export function clearCustomThemePack(): void {
  if (typeof window === 'undefined') return
  try {
    window.localStorage.removeItem(THEME_PACK_STORAGE_KEY)
  } catch {
    // Ignore storage access errors in restricted webviews.
  }
}

export function applyThemePack(
  resolvedTheme: 'dark' | 'light',
  customCss?: string | null,
): SanitizedThemeResult | null {
  if (typeof document === 'undefined') return null
  document.documentElement.setAttribute('data-tk-theme', resolvedTheme)

  let styleEl = document.getElementById(THEME_PACK_STYLE_ID) as HTMLStyleElement | null
  if (!styleEl) {
    styleEl = document.createElement('style')
    styleEl.id = THEME_PACK_STYLE_ID
    document.head.appendChild(styleEl)
  }

  if (customCss && customCss.trim()) {
    const result = sanitizeThemeCss(customCss)
    styleEl.textContent = result.rejected ? '' : result.css
    return result
  }

  styleEl.textContent = ''
  return null
}

export function triggerCssDownload(filename: string, content: string): void {
  const blob = new Blob([content], { type: 'text/css;charset=utf-8' })
  const url = URL.createObjectURL(blob)
  const link = document.createElement('a')
  link.href = url
  link.download = filename
  document.body.appendChild(link)
  link.click()
  document.body.removeChild(link)
  URL.revokeObjectURL(url)
}
