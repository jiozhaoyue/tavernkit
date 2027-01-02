import { createContext, useContext, useEffect, useState } from 'react'
import { getCookie, setCookie, removeCookie } from '@/lib/cookies'
import {
  applyThemePack,
  clearCustomThemePack,
  loadCustomThemePack,
  saveCustomThemePack,
  type CustomThemePack,
  type SanitizedThemeResult,
} from '@/lib/theme-pack'

type Theme = 'dark' | 'light' | 'system'
type ResolvedTheme = Exclude<Theme, 'system'>

const DEFAULT_THEME: Theme = 'dark'
const THEME_COOKIE_NAME = 'vite-ui-theme'
const THEME_COOKIE_MAX_AGE = 60 * 60 * 24 * 365 // 1 year
const DARK_SCHEME_QUERY = '(prefers-color-scheme: dark)'
const THEME_COLORS: Record<ResolvedTheme, string> = {
  dark: '#252629',
  light: '#f7f8fa',
}

function getSystemTheme(): ResolvedTheme {
  return window.matchMedia(DARK_SCHEME_QUERY).matches ? 'dark' : 'light'
}

type ThemeProviderProps = {
  children: React.ReactNode
  defaultTheme?: Theme
  storageKey?: string
}

type ThemeProviderState = {
  defaultTheme: Theme
  resolvedTheme: ResolvedTheme
  theme: Theme
  setTheme: (theme: Theme) => void
  resetTheme: () => void
  customPack: CustomThemePack | null
  previewCss: string | null
  lastPackResult: SanitizedThemeResult | null
  saveThemePack: (name: string, css: string) => SanitizedThemeResult
  resetThemePack: () => void
  setPreviewThemeCss: (css: string | null) => void
}

const initialState: ThemeProviderState = {
  defaultTheme: DEFAULT_THEME,
  resolvedTheme: 'dark',
  theme: DEFAULT_THEME,
  setTheme: () => null,
  resetTheme: () => null,
  customPack: null,
  previewCss: null,
  lastPackResult: null,
  saveThemePack: () => ({ css: '', warnings: [], ruleCount: 0, declarationCount: 0, rejected: false }),
  resetThemePack: () => null,
  setPreviewThemeCss: () => null,
}

const ThemeContext = createContext<ThemeProviderState>(initialState)

export function ThemeProvider({
  children,
  defaultTheme = DEFAULT_THEME,
  storageKey = THEME_COOKIE_NAME,
  ...props
}: ThemeProviderProps) {
  const [theme, _setTheme] = useState<Theme>(
    () => (getCookie(storageKey) as Theme) || defaultTheme
  )

  const [systemTheme, setSystemTheme] = useState<ResolvedTheme>(getSystemTheme)
  const [customPack, setCustomPack] = useState<CustomThemePack | null>(() => loadCustomThemePack())
  const [previewCss, setPreviewCss] = useState<string | null>(null)
  const [lastPackResult, setLastPackResult] = useState<SanitizedThemeResult | null>(null)

  const resolvedTheme: ResolvedTheme = theme === 'system' ? systemTheme : theme

  useEffect(() => {
    const mediaQuery = window.matchMedia(DARK_SCHEME_QUERY)
    const handleChange = (event: MediaQueryListEvent) =>
      setSystemTheme(event.matches ? 'dark' : 'light')

    mediaQuery.addEventListener('change', handleChange)
    return () => mediaQuery.removeEventListener('change', handleChange)
  }, [])

  useEffect(() => {
    const root = window.document.documentElement
    root.classList.remove('light', 'dark')
    root.classList.add(resolvedTheme)

    document
      .querySelector("meta[name='theme-color']")
      ?.setAttribute(
        'content',
        THEME_COLORS[resolvedTheme] ?? THEME_COLORS.dark
      )

    const activeCss = previewCss !== null ? previewCss : customPack?.css ?? null
    setLastPackResult(applyThemePack(resolvedTheme, activeCss))
  }, [resolvedTheme, customPack, previewCss])

  const setTheme = (theme: Theme) => {
    setCookie(storageKey, theme, THEME_COOKIE_MAX_AGE)
    _setTheme(theme)
  }

  const resetTheme = () => {
    removeCookie(storageKey)
    _setTheme(DEFAULT_THEME)
  }

  const handleSaveThemePack = (name: string, css: string): SanitizedThemeResult => {
    const { saved, result } = saveCustomThemePack({ name, css })
    setLastPackResult(result)
    if (saved) {
      setCustomPack(saved)
      setPreviewCss(null)
    }
    return result
  }

  const handleResetThemePack = () => {
    clearCustomThemePack()
    setCustomPack(null)
    setPreviewCss(null)
    setLastPackResult(null)
    setCookie(storageKey, DEFAULT_THEME, THEME_COOKIE_MAX_AGE)
    _setTheme(DEFAULT_THEME)
  }

  const contextValue: ThemeProviderState = {
    defaultTheme,
    resolvedTheme,
    resetTheme,
    theme,
    setTheme,
    customPack,
    previewCss,
    lastPackResult,
    saveThemePack: handleSaveThemePack,
    resetThemePack: handleResetThemePack,
    setPreviewThemeCss: setPreviewCss,
  }

  return (
    <ThemeContext value={contextValue} {...props}>
      {children}
    </ThemeContext>
  )
}

// eslint-disable-next-line react-refresh/only-export-components
export const useTheme = () => {
  const context = useContext(ThemeContext)

  if (!context) throw new Error('useTheme must be used within a ThemeProvider')

  return context
}
