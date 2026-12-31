import { defineStore } from 'pinia'
import { computed, ref } from 'vue'
import { api, ApiError } from '../core/api'
import {
  deriveWriteState,
  normalizeDatasetRows,
  type DatasetMeta,
  type DatasetPayload,
  type EntitySummary,
  type FileContent,
  type GraphData,
  type Health,
  type LoadState,
  type LocksResponse,
  type NormalizedDatasetRow,
  type PanelSelection,
  type ProjectSummary,
  type TreeNode,
  type WorkbenchTab,
  type WriteState,
} from '../core/types'

export const useWorkbenchStore = defineStore('workbench', () => {
  // Connection state: API base editable; token lives strictly in runtime memory.
  const apiBaseUrl = ref('')
  const apiToken = ref('')
  const health = ref<Health | null>(null)
  const settingsOpen = ref(false)
  const mobileNavOpen = ref(false)

  // URL-synced navigation state
  const tab = ref<WorkbenchTab>('entities')
  const activeProject = ref('')
  const activeBranch = ref('main')
  const searchQuery = ref('')
  const domainFilter = ref('all')
  const activeDatasetName = ref('')
  const topologyHops = ref(1)
  const topologyCenter = ref('')
  const selection = ref<PanelSelection>({ kind: 'closed' })

  // Explicit LoadState machines
  const projectsState = ref<LoadState<ProjectSummary[]>>({ kind: 'idle' })
  const entitiesState = ref<LoadState<EntitySummary[]>>({ kind: 'idle' })
  const locksState = ref<LoadState<LocksResponse>>({ kind: 'idle' })
  const graphState = ref<LoadState<GraphData>>({ kind: 'idle' })
  const treeState = ref<LoadState<TreeNode[]>>({ kind: 'idle' })
  const treeChildren = ref<Record<string, TreeNode[]>>({})
  const fileState = ref<LoadState<FileContent>>({ kind: 'idle' })
  const draftContent = ref('')
  const writeState = ref<WriteState>({ kind: 'idle' })
  const datasetsListState = ref<LoadState<DatasetMeta[]>>({ kind: 'idle' })
  const datasetPayloadState = ref<LoadState<DatasetPayload>>({ kind: 'idle' })

  const cfg = computed(() => ({
    baseUrl: apiBaseUrl.value,
    token: apiToken.value,
  }))

  const activeProjectSummary = computed(() => {
    if (projectsState.value.kind !== 'populated') return null
    return projectsState.value.data.find((p) => p.id === activeProject.value) ?? null
  })

  const filteredEntities = computed(() => {
    if (entitiesState.value.kind !== 'populated') return []
    const q = searchQuery.value.trim().toLowerCase()
    const dom = domainFilter.value
    return entitiesState.value.data.filter((e) => {
      if (dom !== 'all' && e.domain !== dom) return false
      if (!q) return true
      return (
        e.id.toLowerCase().includes(q) ||
        e.display_name.toLowerCase().includes(q) ||
        e.domain.toLowerCase().includes(q) ||
        e.sources.some((s) => s.toLowerCase().includes(q))
      )
    })
  })

  const entityDomains = computed(() => {
    if (entitiesState.value.kind !== 'populated') return []
    return [...new Set(entitiesState.value.data.map((e) => e.domain))].sort()
  })

  const normalizedDataset = computed<{ rows: NormalizedDatasetRow[]; freezeActive: boolean }>(() => {
    if (datasetPayloadState.value.kind !== 'populated') {
      return { rows: [], freezeActive: false }
    }
    return normalizeDatasetRows(datasetPayloadState.value.data.data)
  })

  const filteredDatasetRows = computed(() => {
    const q = searchQuery.value.trim().toLowerCase()
    const rows = normalizedDataset.value.rows
    if (!q) return rows
    return rows.filter(
      (r) =>
        r.id.toLowerCase().includes(q) ||
        r.label.toLowerCase().includes(q) ||
        r.category.toLowerCase().includes(q) ||
        r.status.toLowerCase().includes(q),
    )
  })

  const lockViolationCount = computed(() =>
    locksState.value.kind === 'populated' ? locksState.value.data.violations.length : 0,
  )

  const selectedEntity = computed(() => {
    if (selection.value.kind !== 'entity' || entitiesState.value.kind !== 'populated') return null
    const id = selection.value.id
    return entitiesState.value.data.find((e) => e.id === id) ?? null
  })

  const selectedDatasetRow = computed(() => {
    if (selection.value.kind !== 'datasetRow') return null
    const id = selection.value.id
    return normalizedDataset.value.rows.find((r) => r.id === id) ?? null
  })

  function toErrorState(err: unknown): { kind: 'error'; message: string; status?: number } {
    if (err instanceof ApiError) {
      if (err.status === 401 || err.status === 503) {
        settingsOpen.value = true
      }
      return { kind: 'error', message: err.message, status: err.status }
    }
    return { kind: 'error', message: err instanceof Error ? err.message : String(err) }
  }

  async function bootstrap() {
    try {
      health.value = await api.health(cfg.value)
    } catch {
      health.value = null
    }
    await Promise.all([loadProjects(), loadDatasetsList()])
    if (tab.value === 'files') {
      await loadTreeDir('')
      if (selection.value.kind === 'file') {
        await openFile(selection.value.path)
      }
    } else if (tab.value === 'datasets' && activeDatasetName.value) {
      await loadDataset(activeDatasetName.value)
    }
  }

  async function loadProjects() {
    projectsState.value = { kind: 'loading' }
    try {
      const res = await api.projects(cfg.value)
      if (!res.projects.length) {
        projectsState.value = { kind: 'empty', reason: 'no_projects' }
        return
      }
      projectsState.value = { kind: 'populated', data: res.projects }
      const match = res.projects.find((p) => p.id === activeProject.value)
      const picked = match ?? res.projects.find((p) => p.has_project_yaml) ?? res.projects[0]
      activeProject.value = picked.id
      if (picked.branches.length && !picked.branches.includes(activeBranch.value)) {
        activeBranch.value = picked.branches.includes('main') ? 'main' : picked.branches[0]
      }
      if (picked.has_project_yaml) {
        await Promise.all([loadEntities(), loadLocks(), tab.value === 'topology' ? loadGraph() : Promise.resolve()])
      }
    } catch (err) {
      projectsState.value = toErrorState(err)
    }
  }

  async function loadEntities() {
    if (!activeProject.value) return
    entitiesState.value = { kind: 'loading' }
    try {
      const res = await api.entities(cfg.value, activeProject.value, activeBranch.value)
      entitiesState.value = res.entities.length
        ? { kind: 'populated', data: res.entities }
        : { kind: 'empty', reason: 'empty_entities' }
    } catch (err) {
      entitiesState.value = toErrorState(err)
    }
  }

  async function loadLocks() {
    if (!activeProject.value) return
    locksState.value = { kind: 'loading' }
    try {
      const res = await api.locks(cfg.value, activeProject.value)
      locksState.value = { kind: 'populated', data: res }
    } catch (err) {
      locksState.value = toErrorState(err)
    }
  }

  async function loadGraph() {
    if (!activeProject.value) return
    graphState.value = { kind: 'loading' }
    try {
      const res = await api.graph(cfg.value, activeProject.value, activeBranch.value)
      graphState.value = res.nodes.length
        ? { kind: 'populated', data: res }
        : { kind: 'empty', reason: 'empty_graph' }
      if (!topologyCenter.value && res.nodes.length) {
        topologyCenter.value = res.nodes[0].id
      }
    } catch (err) {
      graphState.value = toErrorState(err)
    }
  }

  async function loadTreeDir(path: string) {
    if (!path) {
      treeState.value = { kind: 'loading' }
    }
    try {
      const res = await api.tree(cfg.value, path, 1)
      if (!path) {
        treeState.value = res.nodes.length
          ? { kind: 'populated', data: res.nodes }
          : { kind: 'empty', reason: 'empty_tree' }
      } else {
        treeChildren.value = { ...treeChildren.value, [path]: res.nodes }
      }
    } catch (err) {
      if (!path) treeState.value = toErrorState(err)
    }
  }

  async function openFile(path: string) {
    selection.value = { kind: 'file', path }
    fileState.value = { kind: 'loading' }
    try {
      const fc = await api.readFile(cfg.value, path)
      fileState.value = { kind: 'populated', data: fc }
      draftContent.value = fc.content
      writeState.value = health.value?.read_only
        ? { kind: 'protected', reason: 'read_only' }
        : deriveWriteState(fc.write_state, fc.readonly)
    } catch (err) {
      fileState.value = toErrorState(err)
      writeState.value = { kind: 'idle' }
    }
  }

  async function saveActiveFile() {
    if (fileState.value.kind !== 'populated') return
    if (writeState.value.kind === 'protected' || writeState.value.kind === 'locked' || writeState.value.kind === 'saving') {
      return
    }
    const target = fileState.value.data
    writeState.value = { kind: 'saving' }
    try {
      const res = await api.writeFile(cfg.value, target.path, draftContent.value, target.sha256)
      fileState.value = {
        kind: 'populated',
        data: { ...target, content: draftContent.value, size: res.size, sha256: res.sha256 },
      }
      writeState.value = { kind: 'saved', sha256: res.sha256 }
    } catch (err) {
      if (err instanceof ApiError && err.status === 409) {
        writeState.value = { kind: 'conflict', message: err.message }
      } else if (err instanceof ApiError) {
        writeState.value = { kind: 'error', message: err.message }
      } else {
        writeState.value = { kind: 'error', message: String(err) }
      }
    }
  }

  async function loadDatasetsList() {
    datasetsListState.value = { kind: 'loading' }
    try {
      const res = await api.datasets(cfg.value)
      if (!res.enabled || !res.datasets.length) {
        datasetsListState.value = { kind: 'empty', reason: 'no_datasets' }
        return
      }
      datasetsListState.value = { kind: 'populated', data: res.datasets }
      if (!activeDatasetName.value || !res.datasets.some((d) => d.name === activeDatasetName.value)) {
        activeDatasetName.value = res.datasets[0].name
      }
    } catch (err) {
      datasetsListState.value = toErrorState(err)
    }
  }

  async function loadDataset(name: string) {
    activeDatasetName.value = name
    datasetPayloadState.value = { kind: 'loading' }
    try {
      const res = await api.dataset(cfg.value, name)
      datasetPayloadState.value = { kind: 'populated', data: res }
    } catch (err) {
      datasetPayloadState.value = toErrorState(err)
    }
  }

  async function selectProject(id: string) {
    activeProject.value = id
    selection.value = { kind: 'closed' }
    const proj = activeProjectSummary.value
    if (proj && proj.branches.length && !proj.branches.includes(activeBranch.value)) {
      activeBranch.value = proj.branches.includes('main') ? 'main' : proj.branches[0]
    }
    if (proj?.has_project_yaml) {
      await Promise.all([loadEntities(), loadLocks(), tab.value === 'topology' ? loadGraph() : Promise.resolve()])
    } else {
      entitiesState.value = { kind: 'empty', reason: 'no_project_yaml' }
      locksState.value = { kind: 'empty', reason: 'no_project_yaml' }
    }
  }

  async function setTab(next: WorkbenchTab) {
    tab.value = next
    mobileNavOpen.value = false
    if (next === 'files' && treeState.value.kind === 'idle') {
      await loadTreeDir('')
    } else if (next === 'datasets' && activeDatasetName.value && datasetPayloadState.value.kind === 'idle') {
      await loadDataset(activeDatasetName.value)
    } else if (next === 'topology' && graphState.value.kind === 'idle') {
      await loadGraph()
    }
  }

  function updateDraft(val: string) {
    draftContent.value = val
    if (fileState.value.kind === 'populated') {
      if (writeState.value.kind === 'protected' || writeState.value.kind === 'locked') return
      writeState.value = val === fileState.value.data.content ? { kind: 'idle' } : { kind: 'dirty' }
    }
  }

  return {
    apiBaseUrl,
    apiToken,
    health,
    settingsOpen,
    mobileNavOpen,
    tab,
    activeProject,
    activeBranch,
    searchQuery,
    domainFilter,
    activeDatasetName,
    topologyHops,
    topologyCenter,
    selection,
    projectsState,
    entitiesState,
    locksState,
    graphState,
    treeState,
    treeChildren,
    fileState,
    draftContent,
    writeState,
    datasetsListState,
    datasetPayloadState,
    activeProjectSummary,
    filteredEntities,
    entityDomains,
    normalizedDataset,
    filteredDatasetRows,
    lockViolationCount,
    selectedEntity,
    selectedDatasetRow,
    bootstrap,
    loadProjects,
    loadEntities,
    loadLocks,
    loadGraph,
    loadTreeDir,
    openFile,
    saveActiveFile,
    loadDatasetsList,
    loadDataset,
    selectProject,
    setTab,
    updateDraft,
  }
})
