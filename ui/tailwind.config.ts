import type { Config } from 'tailwindcss'

export default {
  darkMode: 'class',
  content: ['./index.html', './src/**/*.{vue,ts}'],
  theme: {
    extend: {
      colors: {
        surface: {
          DEFAULT: '#0f1115',
          panel: '#15181f',
          elevated: '#1c202a',
          hover: '#222734',
        },
        line: {
          DEFAULT: '#282e3c',
          subtle: '#1e232e',
        },
        ink: {
          DEFAULT: '#e6e9f0',
          muted: '#9ba3b4',
          faint: '#6b7385',
        },
        accent: {
          DEFAULT: '#5b8cff',
          hover: '#4a7bef',
        },
        warn: '#e09f3e',
        danger: '#e05a5a',
      },
      fontFamily: {
        sans: ['Inter', 'system-ui', '-apple-system', 'PingFang SC', 'Noto Sans CJK SC', 'sans-serif'],
        mono: ['JetBrains Mono', 'ui-monospace', 'SFMono-Regular', 'Menlo', 'monospace'],
      },
    },
  },
  plugins: [],
} satisfies Config
