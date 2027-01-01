import { describe, expect, it } from 'vitest'
import { messages } from './i18n'
import {
  deriveWriteState,
  hashTopology,
  isGitWorkspaceDirty,
  normalizeDatasetAudit,
  safeExternalHref,
  SkillsReportSchema,
  totalGitDirtyCount,
} from './types'

function leafKeys(obj: Record<string, unknown>, prefix = ''): string[] {
  const out: string[] = []
  for (const [k, v] of Object.entries(obj)) {
    const p = prefix ? `${prefix}.${k}` : k
    if (v && typeof v === 'object' && !Array.isArray(v)) {
      out.push(...leafKeys(v as Record<string, unknown>, p))
    } else {
      out.push(p)
    }
  }
  return out.sort()
}

describe('tavernkit workbench core helpers', () => {
  it('enforces 1:1 zh-CN and en-US i18n key parity', () => {
    expect(leafKeys(messages['zh-CN'])).toEqual(leafKeys(messages['en-US']))
  })

  it('allows only http/https external links', () => {
    expect(safeExternalHref('https://example.com/a')).toBe('https://example.com/a')
    expect(safeExternalHref('http://127.0.0.1:7788/api')).toBe('http://127.0.0.1:7788/api')
    expect(safeExternalHref('javascript:alert(1)')).toBeNull()
    expect(safeExternalHref('data:text/html,hi')).toBeNull()
    expect(safeExternalHref('')).toBeNull()
  })

  it('derives explicit WriteState values', () => {
    expect(deriveWriteState('protected', true)).toEqual({ kind: 'protected', reason: 'protected' })
    expect(deriveWriteState('locked:L-42', false)).toEqual({ kind: 'locked', lockId: 'L-42' })
    expect(deriveWriteState('editable', false)).toEqual({ kind: 'idle' })
  })

  it('keeps dataset metric units and denominators strictly separated', () => {
    const res = normalizeDatasetAudit({
      channels: [
        { channel_id: 'c1', name: 'Plugins', coverage_pct: 48.2, total_threads: 147, github_stars: 174, status: 'pending' },
        { channel_id: 'c2', name: 'Themes', coverage_pct: 91.0, total_threads: 72, reaction_count: 238, status: 'ok' },
      ],
    })
    expect(res.freezeActive).toBe(true)
    expect(res.rows[0].metricField).toBe('github_stars')
    expect(res.rows[0].metricValue).toBe(174)
    expect(res.rows[0].denominator).toBe('147')
    expect(res.rows[1].metricField).toBe('reaction_count')
    expect(res.rows[1].metricValue).toBe(238)
  })

  it('produces deterministic topology hashes for layout caching', () => {
    expect(hashTopology(['a', 'b'], ['a->b'])).toBe(hashTopology(['a', 'b'], ['a->b']))
    expect(hashTopology(['a', 'b'], ['a->b'])).not.toBe(hashTopology(['a', 'c'], ['a->c']))
  })

  it('computes real git workspace dirty state from dirty_count fields', () => {
    const clean = {
      root: { name: 'root', path: '.', branch: 'main', head: 'abc', dirty_count: 0, dirty_files: [] },
      submodules: [{ name: 'sub', path: 'Lorebooks/sub', branch: 'main', head: 'def', dirty_count: 0, dirty_files: [] }],
    }
    const dirtySub = {
      root: { name: 'root', path: '.', branch: 'main', head: 'abc', dirty_count: 0, dirty_files: [] },
      submodules: [{ name: 'sub', path: 'Lorebooks/sub', branch: 'main', head: 'def', dirty_count: 3, dirty_files: ['M a', 'M b', 'M c'] }],
    }
    expect(isGitWorkspaceDirty(clean)).toBe(false)
    expect(totalGitDirtyCount(clean)).toBe(0)
    expect(isGitWorkspaceDirty(dirtySub)).toBe(true)
    expect(totalGitDirtyCount(dirtySub)).toBe(3)
  })

  it('parses strict SkillsRunReport payloads matching backend skills.rs', () => {
    const parsed = SkillsReportSchema.parse({
      action: 'status',
      workspace_root: '/tmp/ws',
      ok: true,
      sources: [
        {
          id: 'example-skills',
          repo_dir: '/tmp/example-skills',
          remote: 'https://example.com/skills.git',
          head: 'abcdef123456',
          language: 'zh-CN',
          upstream_skills: ['skill-a'],
          targets: [{ kind: 'codex_skills', path: '.agents/skills', ok: true, detail: 'matched=1/1' }],
          ok: true,
        },
      ],
    })
    expect(parsed.sources[0].targets[0].ok).toBe(true)
    expect(parsed.sources[0].head).toBe('abcdef123456')
  })
})
