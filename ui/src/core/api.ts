import { z } from 'zod'
import {
  DatasetMetaSchema,
  DatasetPayloadSchema,
  EntitySummarySchema,
  FileContentSchema,
  GraphDataSchema,
  HealthSchema,
  LocksResponseSchema,
  ProjectSummarySchema,
  TreeNodeSchema,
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

export interface ApiClientConfig {
  baseUrl: string
  token: string
}

function normalizeBase(baseUrl: string): string {
  return baseUrl.trim().replace(/\/+$/, '')
}

async function requestJson<S extends z.ZodTypeAny>(
  cfg: ApiClientConfig,
  path: string,
  schema: S,
  init?: RequestInit,
): Promise<z.output<S>> {
  const headers: Record<string, string> = {
    Accept: 'application/json',
    ...(init?.body ? { 'Content-Type': 'application/json' } : {}),
  }
  const tok = cfg.token.trim()
  if (tok) {
    headers.Authorization = `Bearer ${tok}`
  }
  const res = await fetch(`${normalizeBase(cfg.baseUrl)}${path}`, {
    ...init,
    headers: { ...headers, ...(init?.headers ?? {}) },
  })
  const text = await res.text()
  let parsed: unknown = null
  try {
    parsed = text ? JSON.parse(text) : null
  } catch {
    parsed = null
  }
  if (!res.ok) {
    const errObj = parsed && typeof parsed === 'object' ? (parsed as Record<string, unknown>) : null
    const msg = typeof errObj?.error === 'string' ? errObj.error : `HTTP ${res.status}`
    const code = typeof errObj?.code === 'string' ? errObj.code : undefined
    throw new ApiError(res.status, msg, code)
  }
  return schema.parse(parsed)
}

export const api = {
  health(cfg: ApiClientConfig) {
    return requestJson(cfg, '/api/v1/health', HealthSchema)
  },
  projects(cfg: ApiClientConfig) {
    return requestJson(cfg, '/api/v1/projects', z.object({ projects: z.array(ProjectSummarySchema) }))
  },
  entities(cfg: ApiClientConfig, project: string, branch: string) {
    const q = new URLSearchParams({ branch }).toString()
    return requestJson(
      cfg,
      `/api/v1/projects/${encodeURIComponent(project)}/entities?${q}`,
      z.object({
        project: z.string(),
        branch: z.string(),
        count: z.number(),
        entities: z.array(EntitySummarySchema),
      }),
    )
  },
  locks(cfg: ApiClientConfig, project: string) {
    return requestJson(cfg, `/api/v1/projects/${encodeURIComponent(project)}/locks`, LocksResponseSchema)
  },
  graph(cfg: ApiClientConfig, project: string, branch: string) {
    const q = new URLSearchParams({ branch }).toString()
    return requestJson(cfg, `/api/v1/projects/${encodeURIComponent(project)}/graph?${q}`, GraphDataSchema)
  },
  tree(cfg: ApiClientConfig, path = '', depth = 1) {
    const q = new URLSearchParams({ path, depth: String(depth) }).toString()
    return requestJson(
      cfg,
      `/api/v1/files/tree?${q}`,
      z.object({ path: z.string(), nodes: z.array(TreeNodeSchema) }),
    )
  },
  readFile(cfg: ApiClientConfig, path: string) {
    const q = new URLSearchParams({ path }).toString()
    return requestJson(cfg, `/api/v1/files/content?${q}`, FileContentSchema)
  },
  writeFile(cfg: ApiClientConfig, path: string, content: string, expectedSha256?: string) {
    return requestJson(
      cfg,
      '/api/v1/files/content',
      z.object({ path: z.string(), size: z.number(), sha256: z.string() }),
      {
        method: 'PUT',
        body: JSON.stringify({
          path,
          content,
          ...(expectedSha256 ? { expected_sha256: expectedSha256 } : {}),
        }),
      },
    )
  },
  datasets(cfg: ApiClientConfig) {
    return requestJson(
      cfg,
      '/api/v1/datasets',
      z.object({ enabled: z.boolean(), datasets: z.array(DatasetMetaSchema) }),
    )
  },
  dataset(cfg: ApiClientConfig, name: string) {
    return requestJson(cfg, `/api/v1/datasets/${encodeURIComponent(name)}`, DatasetPayloadSchema)
  },
}
