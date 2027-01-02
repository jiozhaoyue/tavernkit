// Zero-dependency SillyTavern / Luker `--SmartTheme*` host injection & native JSON import helper.
// Mirrors @tavern-kit/core/theme-contract so standalone ui/dist keeps zero cross-repo build coupling.

export const HOST_THEME_STYLE_ID = 'tk-host-theme'

export const SMART_THEME_VARS = [
  '--SmartThemeBodyColor',
  '--SmartThemeEmColor',
  '--SmartThemeUnderlineColor',
  '--SmartThemeQuoteColor',
  '--SmartThemeBlurTintColor',
  '--SmartThemeChatTintColor',
  '--SmartThemeUserMesBlurTintColor',
  '--SmartThemeBotMesBlurTintColor',
  '--SmartThemeShadowColor',
  '--SmartThemeBorderColor',
  '--SmartThemeBlurStrength',
] as const

const ST_THEME_JSON_TO_CSS_VAR: Record<string, string> = {
  main_text_color: '--SmartThemeBodyColor',
  italics_text_color: '--SmartThemeEmColor',
  underline_text_color: '--SmartThemeUnderlineColor',
  quote_text_color: '--SmartThemeQuoteColor',
  blur_tint_color: '--SmartThemeBlurTintColor',
  chat_tint_color: '--SmartThemeChatTintColor',
  user_mes_blur_tint_color: '--SmartThemeUserMesBlurTintColor',
  bot_mes_blur_tint_color: '--SmartThemeBotMesBlurTintColor',
  shadow_color: '--SmartThemeShadowColor',
  border_color: '--SmartThemeBorderColor',
}

const DANGEROUS_VALUE_RE = /(?:expression\s*\(|javascript:|vbscript:|behavior\s*:|-moz-binding\s*:|url\s*\()/i
const SAFE_COLOR_OR_LENGTH_RE = /^[a-zA-Z0-9#(),.%\s+\-/*]+$/

function isSafeTokenValue(val: unknown): val is string {
  if (typeof val !== 'string') return false
  const trimmed = val.trim()
  if (!trimmed || trimmed.length > 160) return false
  if (DANGEROUS_VALUE_RE.test(trimmed) || /[<>\\;{}]/.test(trimmed)) return false
  return SAFE_COLOR_OR_LENGTH_RE.test(trimmed)
}

export function filterSafeSmartTheme(raw: Record<string, unknown> | null | undefined): Record<string, string> {
  const out: Record<string, string> = {}
  if (!raw || typeof raw !== 'object') return out
  for (const key of SMART_THEME_VARS) {
    const val = raw[key]
    if (isSafeTokenValue(val)) out[key] = val.trim()
  }
  return out
}

export function buildSmartThemeCss(raw: Record<string, unknown> | null | undefined): string {
  const safe = filterSafeSmartTheme(raw)
  const keys = Object.keys(safe)
  if (keys.length === 0) return ''

  const lines = keys.map((k) => `  ${k}: ${safe[k]};`)
  if (safe['--SmartThemeBlurTintColor']) {
    lines.push('  --tk-bg: var(--SmartThemeBlurTintColor);')
    lines.push('  --tk-surface: color-mix(in srgb, var(--SmartThemeBlurTintColor) 92%, var(--SmartThemeBodyColor, #e0e0d8) 8%);')
    lines.push('  --tk-surface-raised: color-mix(in srgb, var(--SmartThemeBlurTintColor) 86%, var(--SmartThemeBodyColor, #e0e0d8) 14%);')
    lines.push('  --background: var(--tk-bg);')
    lines.push('  --card: var(--tk-surface);')
    lines.push('  --popover: var(--tk-surface-raised);')
    lines.push('  --sidebar: color-mix(in srgb, var(--SmartThemeBlurTintColor) 96%, black 4%);')
    lines.push('  --muted: color-mix(in srgb, var(--SmartThemeBlurTintColor) 88%, var(--SmartThemeBodyColor, #e0e0d8) 12%);')
    lines.push('  --secondary: color-mix(in srgb, var(--SmartThemeBlurTintColor) 86%, var(--SmartThemeBodyColor, #e0e0d8) 14%);')
  }
  if (safe['--SmartThemeBodyColor']) {
    lines.push('  --tk-text: var(--SmartThemeBodyColor);')
    lines.push('  --tk-text-muted: color-mix(in srgb, var(--SmartThemeBodyColor) 68%, transparent);')
    lines.push('  --foreground: var(--tk-text);')
    lines.push('  --card-foreground: var(--tk-text);')
    lines.push('  --popover-foreground: var(--tk-text);')
    lines.push('  --sidebar-foreground: var(--tk-text);')
    lines.push('  --secondary-foreground: var(--tk-text);')
    lines.push('  --accent-foreground: var(--tk-text);')
    lines.push('  --muted-foreground: var(--tk-text-muted);')
  }
  if (safe['--SmartThemeQuoteColor']) {
    lines.push('  --tk-accent: var(--SmartThemeQuoteColor);')
    lines.push('  --tk-accent-soft: color-mix(in srgb, var(--SmartThemeQuoteColor) 18%, transparent);')
    lines.push('  --sidebar-primary: var(--tk-accent);')
    lines.push('  --accent: var(--tk-accent-soft);')
  }
  if (safe['--SmartThemeBorderColor']) {
    lines.push('  --tk-border: color-mix(in srgb, var(--SmartThemeBodyColor, #e0e0d8) 14%, var(--SmartThemeBorderColor));')
    lines.push('  --border: var(--tk-border);')
    lines.push('  --sidebar-border: var(--tk-border);')
  }

  return `:root {\n${lines.join('\n')}\n}`
}

export function applyHostSmartTheme(vars: Record<string, unknown> | null | undefined): Record<string, string> {
  if (typeof document === 'undefined' || !document.head) return {}
  const safe = filterSafeSmartTheme(vars)
  let el = document.getElementById(HOST_THEME_STYLE_ID) as HTMLStyleElement | null
  if (!el) {
    el = document.createElement('style')
    el.id = HOST_THEME_STYLE_ID
    document.head.appendChild(el)
  }
  el.textContent = buildSmartThemeCss(safe)
  return safe
}

export function parseStThemeJsonToCss(rawJson: string): {
  name: string
  css: string
  warnings: string[]
  rejected: boolean
} {
  const warnings: string[] = []
  let obj: unknown
  try {
    obj = JSON.parse(rawJson)
  } catch {
    return { name: '', css: '', warnings: ['Invalid JSON syntax.'], rejected: true }
  }
  if (!obj || typeof obj !== 'object' || Array.isArray(obj)) {
    return { name: '', css: '', warnings: ['Theme JSON must be an object.'], rejected: true }
  }
  const rec = obj as Record<string, unknown>
  const vars: Record<string, string> = {}
  for (const [jsonKey, cssVar] of Object.entries(ST_THEME_JSON_TO_CSS_VAR)) {
    const val = rec[jsonKey]
    if (val === undefined || val === null || val === '') continue
    if (isSafeTokenValue(val)) vars[cssVar] = val.trim()
    else warnings.push(`Skipped unsafe value for "${jsonKey}".`)
  }
  if (typeof rec.blur_strength === 'number' && Number.isFinite(rec.blur_strength) && rec.blur_strength >= 0 && rec.blur_strength <= 100) {
    vars['--SmartThemeBlurStrength'] = `${rec.blur_strength}px`
  }
  const name = typeof rec.name === 'string' && rec.name.trim() ? rec.name.trim().slice(0, 80) : 'st-theme.json'
  const css = buildSmartThemeCss(vars)
  return { name, css, warnings, rejected: !css }
}
