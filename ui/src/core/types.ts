import { z } from 'zod'

export type WorkbenchTab = 'entities' | 'files' | 'datasets' | 'topology'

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
  | { kind: 'conflict'; message: string }
  | { kind: 'error'; message: string }

export type PanelSelection =
  | { kind: 'closed' }
  | { kind: 'entity'; id: string }
  | { kind: 'file'; path: string }
  | { kind: 'datasetRow'; id: string }

export const HealthSchema = z.object({
  status: z.string(),
  service: z.string(),
  version: z.string(),
  auth_enabled: z.boolean(),
  read_only: z.boolean().optional().default(false),
  datasets_enabled: z.boolean().optional().default(false),
  ui_enabled: z.boolean().optional().default(false),
})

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

export const TreeNodeSchema: z.ZodType<TreeNode, z.ZodTypeDef, unknown> = z.lazy(() =>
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
    }).passthrough(),
  ),
  edges: z.array(
    z.object({
      from: z.string().optional(),
      to: z.string().optional(),
      source: z.string().optional(),
      target: z.string().optional(),
      kind: z.string().optional(),
      label: z.string().optional(),
    }).passthrough(),
  ),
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

export type Health = z.infer<typeof HealthSchema>
export type ProjectSummary = z.infer<typeof ProjectSummarySchema>
export type EntitySummary = z.infer<typeof EntitySummarySchema>
export type LockEntry = z.infer<typeof LockEntrySchema>
export type LockViolation = z.infer<typeof LockViolationSchema>
export type LocksResponse = z.infer<typeof LocksResponseSchema>
export type FileContent = z.infer<typeof FileContentSchema>
export type GraphData = z.infer<typeof GraphDataSchema>
export type DatasetMeta = z.infer<typeof DatasetMetaSchema>
export type DatasetPayload = z.infer<typeof DatasetPayloadSchema>

export function safeExternalHref(raw: string | undefined | null): string | null {
  if (!raw) return null
  try {
    const parsed = new URL(raw.trim())
    if (parsed.protocol === 'https:' || parsed.protocol === 'http:') {
      return parsed.toString()
    }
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

export interface NormalizedDatasetRow {
  id: string
  label: string
  category: string
  status: string
  coverage: number | null
  score: number | null
  raw: Record<string, unknown>
}

export function normalizeDatasetRows(data: unknown): {
  rows: NormalizedDatasetRow[]
  freezeActive: boolean
} {
  let rawItems: unknown[] = []
  let freezeActive = false

  if (Array.isArray(data)) {
    rawItems = data
  } else if (data && typeof data === 'object') {
    const obj = data as Record<string, unknown>
    if (obj.paradigm_freeze_active === true) freezeActive = true
    for (const key of ['nodes', 'items', 'rows', 'entries', 'channels']) {
      if (Array.isArray(obj[key])) {
        rawItems = obj[key] as unknown[]
        break
      }
    }
  }

  const rows: NormalizedDatasetRow[] = rawItems.slice(0, 500).map((item, idx) => {
    const rec = item && typeof item === 'object' ? (item as Record<string, unknown>) : { value: item }
    const id = String(rec.id ?? rec.channel_id ?? rec.name ?? `row-${idx + 1}`)
    const label = String(rec.label ?? rec.title ?? rec.name ?? id)
    const category = String(rec.category ?? rec.kind ?? rec.channel ?? rec.domain ?? '—')
    const status = String(rec.status ?? rec.verification_status ?? rec.audit_status ?? '')
    const covNum = Number(rec.coverage ?? rec.coverage_pct)
    const coverage = Number.isFinite(covNum) && rec.coverage !== undefined || (Number.isFinite(covNum) && rec.coverage_pct !== undefined)
      ? Math.max(0, Math.min(100, covNum <= 1 ? covNum * 100 : covNum))
      : null
    const scoreNum = Number(rec.score ?? rec.count ?? rec.total ?? rec.value)
    const score = (rec.score !== undefined || rec.count !== undefined || rec.total !== undefined || rec.value !== undefined) && Number.isFinite(scoreNum)
      ? scoreNum
      : null
    if (coverage !== null && coverage < 80) freezeActive = true
    return { id, label, category, status, coverage, score, raw: rec }
  })

  return { rows, freezeActive }
}
