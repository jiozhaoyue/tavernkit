import { z } from 'zod'
import {
  BranchDiffReportSchema,
  CheckReportSchema,
  DatasetMetaSchema,
  DatasetPayloadSchema,
  EntitySummarySchema,
  FileContentSchema,
  GitStatusSchema,
  GraphDataSchema,
  HealthSchema,
  LocksResponseSchema,
  ProjectSummarySchema,
  SearchHitSchema,
  SkillsReportSchema,
  TreeNodeSchema,
  WorkspaceManifestSchema,
  type CompileMode,
} from './types'

export class ApiError extends Error {
  status: number
  code?: string

  constructor(status: number, message: string, code?: string) {
    super(message)
    this.status = status
    this.code = code
  }
}

export interface ApiConfig {
  baseUrl: string
  token: string
  signal?: AbortSignal
}

function normalizeBase(url: string): string {
  return url.trim().replace(/\/+$/, '')
}

async function req<S extends z.ZodTypeAny>(
  cfg: ApiConfig,
  path: string,
  schema: S,
  init?: RequestInit,
): Promise<z.output<S>> {
  const headers: Record<string, string> = {
    Accept: 'application/json',
    ...(init?.body ? { 'Content-Type': 'application/json' } : {}),
  }
  const tok = cfg.token.trim()
  if (tok) headers.Authorization = `Bearer ${tok}`

  const res = await fetch(`${normalizeBase(cfg.baseUrl)}${path}`, {
    ...init,
    signal: cfg.signal ?? init?.signal,
    headers: { ...headers, ...(init?.headers as Record<string, string> | undefined) },
  })
  const text = await res.text()
  let parsed: unknown = null
  try {
    parsed = text ? JSON.parse(text) : null
  } catch {
    parsed = null
  }
  if (!res.ok) {
    const obj = parsed && typeof parsed === 'object' ? (parsed as Record<string, unknown>) : null
    const msg = typeof obj?.error === 'string' ? obj.error : `HTTP ${res.status}`
    const code = typeof obj?.code === 'string' ? obj.code : undefined
    throw new ApiError(res.status, msg, code)
  }
  return schema.parse(parsed)
}

// Covers all 29 HTTP method routes registered in crates/tavernkit-api/src/lib.rs.
export const api = {
  health: (cfg: ApiConfig) => req(cfg, '/api/v1/health', HealthSchema),
  openapi: (cfg: ApiConfig) => req(cfg, '/api/v1/openapi.json', z.record(z.string(), z.unknown())),
  workspace: (cfg: ApiConfig) => req(cfg, '/api/v1/workspace', WorkspaceManifestSchema),
  projects: (cfg: ApiConfig) => req(cfg, '/api/v1/projects', z.object({ projects: z.array(ProjectSummarySchema) })),
  branches: (cfg: ApiConfig, project: string) =>
    req(cfg, `/api/v1/projects/${encodeURIComponent(project)}/branches`, z.object({ project: z.string(), branches: z.array(z.string()) })),
  entities: (cfg: ApiConfig, project: string, branch: string) =>
    req(
      cfg,
      `/api/v1/projects/${encodeURIComponent(project)}/entities?${new URLSearchParams({ branch })}`,
      z.object({ project: z.string(), branch: z.string(), count: z.number(), entities: z.array(EntitySummarySchema) }),
    ),
  check: (cfg: ApiConfig, project: string) =>
    req(cfg, `/api/v1/projects/${encodeURIComponent(project)}/check`, CheckReportSchema),
  locks: (cfg: ApiConfig, project: string) =>
    req(cfg, `/api/v1/projects/${encodeURIComponent(project)}/locks`, LocksResponseSchema),
  build: (cfg: ApiConfig, project: string, branch: string, out: string, mode: CompileMode = 'layered') =>
    req(cfg, `/api/v1/projects/${encodeURIComponent(project)}/build`, z.record(z.string(), z.unknown()), {
      method: 'POST',
      body: JSON.stringify({ branch, out, mode }),
    }),
  diff: (cfg: ApiConfig, project: string, from: string, to: string) =>
    req(
      cfg,
      `/api/v1/projects/${encodeURIComponent(project)}/diff?${new URLSearchParams({ from, to })}`,
      BranchDiffReportSchema,
    ),
  exportPrompt: (
    cfg: ApiConfig,
    project: string,
    payload: { branch: string; out_dir?: string; filename?: string; only_layers?: string[]; exclude_layers?: string[]; title?: string },
  ) =>
    req(cfg, `/api/v1/projects/${encodeURIComponent(project)}/export-prompt`, z.record(z.string(), z.unknown()), {
      method: 'POST',
      body: JSON.stringify(payload),
    }),
  graph: (cfg: ApiConfig, project: string, branch: string) =>
    req(cfg, `/api/v1/projects/${encodeURIComponent(project)}/graph?${new URLSearchParams({ branch })}`, GraphDataSchema),
  getLiveBook: (cfg: ApiConfig, project: string, branch: string) =>
    req(
      cfg,
      `/api/v1/projects/${encodeURIComponent(project)}/live-book?${new URLSearchParams({ branch })}`,
      z.object({ branch: z.string(), content: z.string() }),
    ),
  putLiveBook: (cfg: ApiConfig, project: string, content: string) =>
    req(cfg, `/api/v1/projects/${encodeURIComponent(project)}/live-book`, z.record(z.string(), z.unknown()), {
      method: 'PUT',
      body: JSON.stringify({ content }),
    }),
  getQuickNotes: (cfg: ApiConfig, project: string) =>
    req(cfg, `/api/v1/projects/${encodeURIComponent(project)}/quick-notes`, z.object({ content: z.string() })),
  refreshQuickNotes: (cfg: ApiConfig, project: string) =>
    req(cfg, `/api/v1/projects/${encodeURIComponent(project)}/quick-notes/refresh`, z.record(z.string(), z.unknown()), {
      method: 'POST',
    }),
  captureNote: (cfg: ApiConfig, project: string, text: string) =>
    req(cfg, `/api/v1/projects/${encodeURIComponent(project)}/quick-notes/capture`, z.record(z.string(), z.unknown()), {
      method: 'POST',
      body: JSON.stringify({ text }),
    }),
  datasets: (cfg: ApiConfig) =>
    req(cfg, '/api/v1/datasets', z.object({ enabled: z.boolean(), datasets: z.array(DatasetMetaSchema) })),
  dataset: (cfg: ApiConfig, name: string) =>
    req(cfg, `/api/v1/datasets/${encodeURIComponent(name)}`, DatasetPayloadSchema),
  filesTree: (cfg: ApiConfig, path = '', depth = 1) =>
    req(
      cfg,
      `/api/v1/files/tree?${new URLSearchParams({ path, depth: String(depth) })}`,
      z.object({ path: z.string(), nodes: z.array(TreeNodeSchema) }),
    ),
  readFile: (cfg: ApiConfig, path: string) =>
    req(cfg, `/api/v1/files/content?${new URLSearchParams({ path })}`, FileContentSchema),
  writeFile: (cfg: ApiConfig, path: string, content: string, expectedSha256?: string) =>
    req(cfg, '/api/v1/files/content', z.object({ path: z.string(), size: z.number(), sha256: z.string() }), {
      method: 'PUT',
      body: JSON.stringify({ path, content, ...(expectedSha256 ? { expected_sha256: expectedSha256 } : {}) }),
    }),
  deleteFile: (cfg: ApiConfig, path: string) =>
    req(cfg, `/api/v1/files/content?${new URLSearchParams({ path })}`, z.record(z.string(), z.unknown()), {
      method: 'DELETE',
    }),
  mkdir: (cfg: ApiConfig, path: string) =>
    req(cfg, '/api/v1/files/mkdir', z.object({ path: z.string(), created: z.boolean() }), {
      method: 'POST',
      body: JSON.stringify({ path }),
    }),
  search: (cfg: ApiConfig, q: string, limit = 50) =>
    req(cfg, `/api/v1/search?${new URLSearchParams({ q, limit: String(limit) })}`, z.object({ hits: z.array(SearchHitSchema) })),
  rebuildIndex: (cfg: ApiConfig, project: string, branch: string) =>
    req(cfg, '/api/v1/index/rebuild', z.object({ project: z.string(), branch: z.string(), indexed: z.number() }), {
      method: 'POST',
      body: JSON.stringify({ project, branch }),
    }),
  skills: (cfg: ApiConfig, id?: string) =>
    req(cfg, `/api/v1/skills${id ? `?${new URLSearchParams({ id })}` : ''}`, SkillsReportSchema),
  skillsSync: (cfg: ApiConfig, id?: string) =>
    req(cfg, '/api/v1/skills/sync', SkillsReportSchema, { method: 'POST', body: JSON.stringify(id ? { id } : {}) }),
  skillsVerify: (cfg: ApiConfig, id?: string) =>
    req(cfg, '/api/v1/skills/verify', SkillsReportSchema, { method: 'POST', body: JSON.stringify(id ? { id } : {}) }),
  skillsUpdate: (cfg: ApiConfig, id?: string) =>
    req(cfg, '/api/v1/skills/update', SkillsReportSchema, { method: 'POST', body: JSON.stringify(id ? { id } : {}) }),
  gitStatus: (cfg: ApiConfig) => req(cfg, '/api/v1/git/status', GitStatusSchema),
  archive: (cfg: ApiConfig, remote: string, dryRun: boolean) =>
    req(cfg, '/api/v1/archive', z.record(z.string(), z.unknown()), {
      method: 'POST',
      body: JSON.stringify({ remote, dry_run: dryRun }),
    }),
}
