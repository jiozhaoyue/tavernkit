import { describe, expect, it } from 'vitest'
import { deriveWriteState, normalizeDatasetRows, safeExternalHref } from '../src/core/types'
import { messages } from '../src/i18n'

function collectKeys(obj: Record<string, unknown>, prefix = ''): string[] {
  const keys: string[] = []
  for (const [k, v] of Object.entries(obj)) {
    const full = prefix ? `${prefix}.${k}` : k
    if (v && typeof v === 'object' && !Array.isArray(v)) {
      keys.push(...collectKeys(v as Record<string, unknown>, full))
    } else {
      keys.push(full)
    }
  }
  return keys.sort()
}

describe('security & state helpers', () => {
  it('allows only http/https external URLs', () => {
    expect(safeExternalHref('https://example.com/a')).toBe('https://example.com/a')
    expect(safeExternalHref('http://localhost:8080/')).toBe('http://localhost:8080/')
    expect(safeExternalHref('javascript:alert(1)')).toBeNull()
    expect(safeExternalHref('data:text/html,<script>alert(1)</script>')).toBeNull()
    expect(safeExternalHref('')).toBeNull()
    expect(safeExternalHref(null)).toBeNull()
  })

  it('derives explicit WriteState from backend flags', () => {
    expect(deriveWriteState('protected', true)).toEqual({ kind: 'protected', reason: 'protected' })
    expect(deriveWriteState('locked:L-001', false)).toEqual({ kind: 'locked', lockId: 'L-001' })
    expect(deriveWriteState('editable', false)).toEqual({ kind: 'idle' })
  })

  it('normalizes datasets and activates freeze banner under 80% coverage', () => {
    const res = normalizeDatasetRows({
      channels: [
        { channel_id: 'c1', name: 'General', coverage_pct: 62.5, count: 120, status: 'pending' },
        { channel_id: 'c2', name: 'Tools', coverage_pct: 91, count: 40, status: 'ok' },
      ],
    })
    expect(res.freezeActive).toBe(true)
    expect(res.rows).toHaveLength(2)
    expect(res.rows[0].coverage).toBe(62.5)
    expect(res.rows[1].score).toBe(40)
  })

  it('maintains 1:1 i18n key parity between zh-CN and en-US', () => {
    const zh = collectKeys(messages['zh-CN'] as unknown as Record<string, unknown>)
    const en = collectKeys(messages['en-US'] as unknown as Record<string, unknown>)
    expect(zh).toEqual(en)
  })
})
