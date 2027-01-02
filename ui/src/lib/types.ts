import { z } from 'zod'

export type LoadState<T> =
  | { kind: 'idle' }
  | { kind: 'loading' }
  | { kind: 'populated'; data: T }
  | { kind: 'empty'; reason: string }
  | { kind: 'error'; message: string; status?: number }

export type WriteState =
  | { kind: 'idle' }
  | { kind: 'protected'; reason: string }
  | { kind: 'locked'; lockId: string }
  | { kind: 'dirty' }
  | { kind: 'saving' }
  | { kind: 'saved'; sha256: string }
  | { kind: 'conflict'; message: string; remoteContent?: string; remoteSha256?: string }
  | { kind: 'error'; message: string }

export const HealthSchema = z.object({
  status: z.string(),
  service: z.string(),
  version: z.string(),
  auth_enabled: z.boolean(),
  read_only: z.boolean().optional().default(false),
  datasets_enabled: z.boolean().optional().default(false),
  ui_enabled: z.boolean().optional().default(false),
})

export const WorkspaceNodeSchema = z.object({
  id: z.string(),
  path: z.string(),
  project_subpath: z.string().nullable().optional(),
  kind: z.string().nullable().optional(),
  rating: z.string().nullable().optional(),
  git: z.boolean().nullable().optional(),
  depends_on: z.array(z.string()).optional().default([]),
}).passthrough()

export const WorkspaceManifestSchema = z.object({
  workspace: z.string().optional().default('workspace'),
  nodes: z.array(WorkspaceNodeSchema).optional().default([]),
  archive_remotes: z.record(z.string(), z.unknown()).optional().default({}),
  skills_sources: z.array(z.unknown()).optional().default([]),
}).passthrough()

export const ProjectSummarySchema = z.object({
  id: z.string(),
  path: z.string(),
  project_subpath: z.string().nullable().optional(),
  kind: z.string().nullable().optional(),
  rating: z.string().nullable().optional(),
  git: z.boolean().nullable().optional(),
  depends_on: z.array(z.string()).optional().default([]),
  has_project_yaml: z.boolean(),
  branches: z.array(z.string()),
})

export const EntitySummarySchema = z.object({
  id: z.string(),
  domain: z.string(),
  display_name: z.string(),
  sources: z.array(z.string()),
})

export const CheckIssueSchema = z.object({
  code: z.string().optional().default('check'),
  level: z.string().optional().default('error'),
  message: z.string(),
  file: z.string().nullable().optional(),
}).passthrough()

export const CheckReportSchema = z.object({
  errors: z.array(z.union([z.string(), CheckIssueSchema])).optional().default([]),
  warnings: z.array(z.union([z.string(), CheckIssueSchema])).optional().default([]),
  entity_count: z.number().optional(),
  branch_count: z.number().optional(),
}).passthrough()

export const LockEntrySchema = z.object({
  id: z.string(),
  file: z.string(),
  kind: z.string(),
  selector: z.string(),
  sha256: z.string(),
  status: z.string(),
  reason: z.string().optional().default(''),
  updated_at: z.string().optional().default(''),
})

export const LockViolationSchema = z.object({
  id: z.string(),
  file: z.string(),
  selector: z.string(),
  message: z.string(),
})

export const LocksResponseSchema = z.object({
  project: z.string(),
  ledger: z.object({
    version: z.number(),
    locks: z.array(LockEntrySchema),
  }),
  violations: z.array(LockViolationSchema),
})

export interface TreeNode {
  name: string
  path: string
  is_dir: boolean
  size: number
  readonly: boolean
  write_state: string
  children?: TreeNode[]
}

export const TreeNodeSchema: z.ZodType<TreeNode> = z.lazy(() =>
  z.object({
    name: z.string(),
    path: z.string(),
    is_dir: z.boolean(),
    size: z.number(),
    readonly: z.boolean(),
    write_state: z.string().optional().default('editable'),
    children: z.array(TreeNodeSchema).optional(),
  }),
)

export const FileContentSchema = z.object({
  path: z.string(),
  content: z.string(),
  size: z.number(),
  sha256: z.string(),
  readonly: z.boolean(),
  write_state: z.string().optional().default('editable'),
})

export const GraphDataSchema = z.object({
  nodes: z.array(
    z.object({
      id: z.string(),
      label: z.string().optional(),
      kind: z.string().optional(),
      domain: z.string().optional(),
      stage: z.union([z.number(), z.string()]).optional(),
    }).passthrough(),
  ).optional().default([]),
  edges: z.array(
    z.object({
      from: z.string().optional(),
      to: z.string().optional(),
      source: z.string().optional(),
      target: z.string().optional(),
      kind: z.string().optional(),
      label: z.string().optional(),
    }).passthrough(),
  ).optional().default([]),
}).passthrough()

export const DatasetMetaSchema = z.object({
  name: z.string(),
  filename: z.string(),
  size_bytes: z.number(),
  modified_at: z.string().nullable().optional(),
  sha256: z.string(),
  untrusted_source: z.boolean().optional().default(true),
})

export const DatasetPayloadSchema = z.object({
  name: z.string(),
  size_bytes: z.number(),
  modified_at: z.string().nullable().optional(),
  sha256: z.string(),
  untrusted_source: z.boolean().optional().default(true),
  data: z.unknown(),
})

export const SearchHitSchema = z.object({
  path: z.string().optional(),
  file: z.string().optional(),
  entity_id: z.string().optional(),
  domain: z.string().optional(),
  title: z.string().optional(),
  snippet: z.string().optional(),
}).passthrough()

export const SkillTargetReportSchema = z.object({
  kind: z.string(),
  path: z.string(),
  ok: z.boolean(),
  detail: z.string().optional().default(''),
})

export const SkillSourceReportSchema = z.object({
  id: z.string(),
  repo_dir: z.string().optional().default(''),
  remote: z.string().nullable().optional(),
  head: z.string().optional().default(''),
  language: z.string().optional().default(''),
  upstream_skills: z.array(z.string()).optional().default([]),
  targets: z.array(SkillTargetReportSchema).optional().default([]),
  ok: z.boolean(),
})

export const SkillsReportSchema = z.object({
  action: z.string().optional(),
  workspace_root: z.string().optional().default(''),
  ok: z.boolean().optional().default(true),
  sources: z.array(SkillSourceReportSchema).optional().default([]),
})

export type SkillTargetReport = z.infer<typeof SkillTargetReportSchema>
export type SkillSourceReport = z.infer<typeof SkillSourceReportSchema>

export const GitRepoStatusSchema = z.object({
  name: z.string(),
  path: z.string(),
  branch: z.string(),
  head: z.string(),
  dirty_count: z.number().int().nonnegative().default(0),
  dirty_files: z.array(z.string()).default([]),
}).passthrough()

export const GitStatusSchema = z.object({
  root: GitRepoStatusSchema.optional(),
  submodules: z.array(GitRepoStatusSchema).optional().default([]),
}).passthrough()

export function isGitWorkspaceDirty(status: GitStatusReport | undefined): boolean {
  if (!status) return false
  if ((status.root?.dirty_count ?? 0) > 0) return true
  return status.submodules.some((s) => s.dirty_count > 0)
}

export function totalGitDirtyCount(status: GitStatusReport | undefined): number {
  if (!status) return 0
  return (status.root?.dirty_count ?? 0) + status.submodules.reduce((acc, s) => acc + s.dirty_count, 0)
}

export const CompileModeSchema = z.enum(['layered', 'merged'])

export const BranchDiffItemSchema = z.object({
  key: z.string(),
  display_name: z.string(),
  sources: z.array(z.string()).optional().default([]),
})

export const BranchDiffReportSchema = z.object({
  from: z.string(),
  to: z.string(),
  added_count: z.number(),
  removed_count: z.number(),
  changed_count: z.number(),
  added: z.array(BranchDiffItemSchema).optional().default([]),
  removed: z.array(BranchDiffItemSchema).optional().default([]),
  changed: z.array(BranchDiffItemSchema).optional().default([]),
})

export type CompileMode = z.infer<typeof CompileModeSchema>
export type BranchDiffItem = z.infer<typeof BranchDiffItemSchema>
export type BranchDiffReport = z.infer<typeof BranchDiffReportSchema>

export type Health = z.infer<typeof HealthSchema>
export type WorkspaceManifest = z.infer<typeof WorkspaceManifestSchema>
export type ProjectSummary = z.infer<typeof ProjectSummarySchema>
export type EntitySummary = z.infer<typeof EntitySummarySchema>
export type CheckReport = z.infer<typeof CheckReportSchema>
export type LocksResponse = z.infer<typeof LocksResponseSchema>
export type FileContent = z.infer<typeof FileContentSchema>
export type GraphData = z.infer<typeof GraphDataSchema>
export type DatasetMeta = z.infer<typeof DatasetMetaSchema>
export type DatasetPayload = z.infer<typeof DatasetPayloadSchema>
export type SearchHit = z.infer<typeof SearchHitSchema>
export type SkillsReport = z.infer<typeof SkillsReportSchema>
export type GitStatusReport = z.infer<typeof GitStatusSchema>

export function safeExternalHref(raw: string | undefined | null): string | null {
  if (!raw) return null
  try {
    const parsed = new URL(raw.trim())
    if (parsed.protocol === 'https:' || parsed.protocol === 'http:') return parsed.toString()
    return null
  } catch {
    return null
  }
}

export function deriveWriteState(writeStateLabel: string, readonly: boolean): WriteState {
  if (readonly || writeStateLabel === 'protected') {
    return { kind: 'protected', reason: 'protected' }
  }
  if (writeStateLabel.startsWith('locked:')) {
    return { kind: 'locked', lockId: writeStateLabel.slice('locked:'.length) }
  }
  return { kind: 'idle' }
}

export interface DatasetAuditRow {
  id: string
  label: string
  category: string
  coveragePct: number | null
  denominator: string
  metricValue: number | null
  metricField: string
  status: string
  raw: Record<string, unknown>
}

// Keep units and denominators strictly separated (anti-pattern AP-10 eliminated).
export function normalizeDatasetAudit(data: unknown): {
  rows: DatasetAuditRow[]
  freezeActive: boolean
} {
  let rawItems: unknown[] = []
  let freezeActive = false

  if (Array.isArray(data)) {
    rawItems = data
  } else if (data && typeof data === 'object') {
    const obj = data as Record<string, unknown>
    if (obj.paradigm_freeze_active === true) freezeActive = true
    for (const key of ['channels', 'nodes', 'items', 'rows', 'entries']) {
      if (Array.isArray(obj[key])) {
        rawItems = obj[key] as unknown[]
        break
      }
    }
  }

  const rows: DatasetAuditRow[] = rawItems.slice(0, 500).map((item, idx) => {
    const rec = item && typeof item === 'object' ? (item as Record<string, unknown>) : { value: item }
    const hasViolationShape = typeof rec.code === 'string' && typeof rec.gate === 'string'
    const id = String(
      rec.id ??
        rec.channel_id ??
        rec.name ??
        (hasViolationShape ? `${String(rec.target ?? 'item')}:${String(rec.code)}:${idx + 1}` : `row-${idx + 1}`),
    )
    const label = String(
      rec.label ?? rec.title ?? rec.name ?? (hasViolationShape ? String(rec.code) : id),
    )
    const category = String(rec.category ?? rec.kind ?? rec.channel ?? rec.domain ?? rec.gate ?? '—')
    const status = String(
      rec.status ?? rec.verification_status ?? rec.audit_status ?? (hasViolationShape ? String(rec.target ?? 'violation') : ''),
    )

    const rawCov = rec.coverage_pct ?? rec.coverage
    const covNum = typeof rawCov === 'number' ? rawCov : typeof rawCov === 'string' && rawCov.trim() !== '' ? Number(rawCov) : NaN
    const coveragePct = Number.isFinite(covNum)
      ? Math.max(0, Math.min(100, rec.coverage_pct !== undefined || covNum > 1 ? covNum : covNum * 100))
      : null
    if (coveragePct !== null && coveragePct < 80) freezeActive = true

    const denom = rec.denominator ?? rec.sample_size ?? rec.total_threads ?? rec.card_audit_denominator
    const denominator = denom !== undefined && denom !== null && String(denom) !== '' ? String(denom) : '—'

    let metricField = '—'
    let metricValue: number | null = null
    for (const field of ['github_stars', 'reaction_count', 'thread_count', 'count', 'score', 'value']) {
      if (typeof rec[field] === 'number' && Number.isFinite(rec[field] as number)) {
        metricField = field
        metricValue = rec[field] as number
        break
      }
    }

    return { id, label, category, coveragePct, denominator, metricValue, metricField, status, raw: rec }
  })

  return { rows, freezeActive }
}

export function hashTopology(nodes: string[], edges: string[]): string {
  const src = `${nodes.join(',')}|${edges.join(',')}`
  let h = 2166136261
  for (let i = 0; i < src.length; i++) {
    h ^= src.charCodeAt(i)
    h = Math.imul(h, 16777619)
  }
  return (h >>> 0).toString(16)
}
