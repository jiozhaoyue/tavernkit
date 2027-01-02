import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import {
  MAX_THEME_PACK_BYTES,
  THEME_PACK_STORAGE_KEY,
  clearCustomThemePack,
  loadCustomThemePack,
  sanitizeThemeCss,
  saveCustomThemePack,
} from './theme-pack'

function createMemoryStorage(): Storage {
  const map = new Map<string, string>()
  return {
    get length() {
      return map.size
    },
    clear: () => map.clear(),
    getItem: (key) => map.get(key) ?? null,
    key: (index) => Array.from(map.keys())[index] ?? null,
    removeItem: (key) => {
      map.delete(key)
    },
    setItem: (key, value) => {
      map.set(key, String(value))
    },
  }
}

describe('theme-pack sanitizer and persistence', () => {
  beforeEach(() => {
    if (typeof window === 'undefined') {
      vi.stubGlobal('window', { localStorage: createMemoryStorage() })
    } else {
      window.localStorage.clear()
    }
  })

  afterEach(() => {
    vi.unstubAllGlobals()
  })

  it('strips @import, external url(), expression(), and </style tags', () => {
    const hostile = `
      @import url("https://evil.example/a.css");
      </style><script>alert(1)</script>
      :root {
        --background: oklch(0.2 0.01 260);
        --evil-url: url("https://evil.example/bg.png");
        --evil-expr: expression(alert(1));
        color: red;
      }
      body { display: none; }
    `
    const res = sanitizeThemeCss(hostile)
    expect(res.rejected).toBe(false)
    expect(res.css).toContain('--background: oklch(0.2 0.01 260);')
    expect(res.css).not.toContain('@import')
    expect(res.css).not.toContain('url(')
    expect(res.css).not.toContain('expression(')
    expect(res.css).not.toContain('</style')
    expect(res.css).not.toContain('color: red')
    expect(res.css).not.toContain('display: none')
    expect(res.warnings.length).toBeGreaterThanOrEqual(4)
  })

  it('bridges --tk-* semantic tokens to shadcn variables when not explicitly set', () => {
    const res = sanitizeThemeCss(`
      .dark {
        --tk-bg: #1c1d21;
        --tk-accent: #5e81ac;
      }
    `)
    expect(res.css).toContain('--tk-bg: #1c1d21;')
    expect(res.css).toContain('--background: var(--tk-bg);')
    expect(res.css).toContain('--sidebar-primary: var(--tk-accent);')
    expect(res.ruleCount).toBe(1)
    expect(res.declarationCount).toBe(2)
  })

  it('rejects oversized theme packs cleanly', () => {
    const oversized = `:root { --background: #111; } /* ${'a'.repeat(MAX_THEME_PACK_BYTES)} */`
    const res = sanitizeThemeCss(oversized)
    expect(res.rejected).toBe(true)
    expect(res.css).toBe('')
  })

  it('persists and clears custom theme packs in localStorage', () => {
    const { saved, result } = saveCustomThemePack({
      name: 'warm-slate.css',
      css: '.dark { --background: oklch(0.18 0.01 250); }',
    })
    expect(result.declarationCount).toBe(1)
    expect(saved?.name).toBe('warm-slate.css')
    expect(loadCustomThemePack()?.css).toContain('--background: oklch(0.18 0.01 250);')
    expect(window.localStorage.getItem(THEME_PACK_STORAGE_KEY)).toBeTruthy()

    clearCustomThemePack()
    expect(loadCustomThemePack()).toBeNull()
  })

  it('accepts multi-selector theme pack declarations cleanly', () => {
    const sample = `
      :root.dark,
      .dark,
      [data-tk-theme='dark'] {
        --background: oklch(0.165 0.004 260);
        --foreground: oklch(0.945 0.004 260);
        --tk-bg: var(--background);
        --tk-text: var(--foreground);
      }
    `
    const res = sanitizeThemeCss(sample)
    expect(res.rejected).toBe(false)
    expect(res.warnings).toEqual([])
    expect(res.ruleCount).toBe(1)
    expect(res.declarationCount).toBe(4)
  })
})
