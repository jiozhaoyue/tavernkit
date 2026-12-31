<script setup lang="ts">
import { AlertTriangle, Menu, Settings, X } from 'lucide-vue-next'
import { computed, onMounted, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute, useRouter } from 'vue-router'
import DatasetsPane from './components/DatasetsPane.vue'
import EntitiesPane from './components/EntitiesPane.vue'
import FileEditorPane from './components/FileEditorPane.vue'
import InspectorPane from './components/InspectorPane.vue'
import SettingsDialog from './components/SettingsDialog.vue'
import SidebarPane from './components/SidebarPane.vue'
import TopologyView from './components/TopologyView.vue'
import type { WorkbenchTab } from './core/types'
import { useWorkbenchStore } from './stores/workbench'

const store = useWorkbenchStore()
const route = useRoute()
const router = useRouter()
const { t, locale } = useI18n()

const tabs: WorkbenchTab[] = ['entities', 'files', 'datasets', 'topology']

const topAnomaly = computed(() => {
  if (store.lockViolationCount > 0) {
    return t('app.lockViolations', { n: store.lockViolationCount })
  }
  if (store.health?.read_only) {
    return t('app.readOnlyMode')
  }
  if (store.projectsState.kind === 'error' && (store.projectsState.status === 401 || store.projectsState.status === 503)) {
    return t('app.authRequired')
  }
  return null
})

function toggleLocale() {
  locale.value = locale.value === 'zh-CN' ? 'en-US' : 'zh-CN'
}

function hydrateFromQuery() {
  const q = route.query
  if (typeof q.tab === 'string' && tabs.includes(q.tab as WorkbenchTab)) {
    store.tab = q.tab as WorkbenchTab
  }
  if (typeof q.project === 'string') store.activeProject = q.project
  if (typeof q.branch === 'string') store.activeBranch = q.branch
  if (typeof q.q === 'string') store.searchQuery = q.q
  if (typeof q.domain === 'string') store.domainFilter = q.domain
  if (typeof q.dataset === 'string') store.activeDatasetName = q.dataset
  if (typeof q.lang === 'string' && (q.lang === 'zh-CN' || q.lang === 'en-US')) {
    locale.value = q.lang
  }
  if (typeof q.sel === 'string' && q.sel.includes(':')) {
    const idx = q.sel.indexOf(':')
    const kind = q.sel.slice(0, idx)
    const val = q.sel.slice(idx + 1)
    if (kind === 'entity' || kind === 'file' || kind === 'datasetRow') {
      store.selection = kind === 'file' ? { kind: 'file', path: val } : { kind, id: val }
    }
  }
}

watch(
  () => [
    store.tab,
    store.activeProject,
    store.activeBranch,
    store.searchQuery,
    store.domainFilter,
    store.activeDatasetName,
    store.selection,
    locale.value,
  ],
  () => {
    const sel =
      store.selection.kind === 'closed'
        ? undefined
        : store.selection.kind === 'file'
          ? `file:${store.selection.path}`
          : `${store.selection.kind}:${store.selection.id}`
    void router.replace({
      query: {
        tab: store.tab,
        ...(store.activeProject ? { project: store.activeProject } : {}),
        ...(store.activeBranch !== 'main' ? { branch: store.activeBranch } : {}),
        ...(store.searchQuery ? { q: store.searchQuery } : {}),
        ...(store.domainFilter !== 'all' ? { domain: store.domainFilter } : {}),
        ...(store.activeDatasetName ? { dataset: store.activeDatasetName } : {}),
        ...(sel ? { sel } : {}),
        ...(locale.value !== 'zh-CN' ? { lang: locale.value } : {}),
      },
    })
  },
  { deep: true },
)

watch(
  () => route.query.tab,
  (qTab) => {
    if (typeof qTab === 'string' && tabs.includes(qTab as WorkbenchTab) && qTab !== store.tab) {
      void store.setTab(qTab as WorkbenchTab)
    }
  },
)

onMounted(async () => {
  hydrateFromQuery()
  await store.bootstrap()
})
</script>

<template>
  <div class="flex h-full flex-col bg-surface text-ink">
    <!-- Single 48px top bar -->
    <header class="flex h-12 shrink-0 items-center justify-between border-b border-line bg-surface-panel px-3">
      <div class="flex min-w-0 items-center gap-4">
        <button
          type="button"
          class="rounded p-1.5 text-ink-muted hover:bg-surface-hover hover:text-ink lg:hidden"
          :aria-label="t('app.menu')"
          @click="store.mobileNavOpen = !store.mobileNavOpen"
        >
          <X v-if="store.mobileNavOpen" class="h-4 w-4" />
          <Menu v-else class="h-4 w-4" />
        </button>
        <span class="shrink-0 font-mono text-sm font-medium tracking-tight text-ink">
          {{ t('app.brand') }}
        </span>
        <nav class="hidden h-12 items-center gap-1 sm:flex">
          <button
            v-for="item in tabs"
            :key="item"
            type="button"
            class="relative flex h-12 items-center px-2.5 text-xs transition-colors"
            :class="store.tab === item ? 'text-ink' : 'text-ink-muted hover:text-ink'"
            @click="store.setTab(item)"
          >
            {{ t(`tabs.${item}`) }}
            <span
              v-if="store.tab === item"
              class="absolute bottom-0 left-2 right-2 h-0.5 bg-accent"
            />
          </button>
        </nav>
      </div>

      <div class="flex shrink-0 items-center gap-2">
        <span
          v-if="topAnomaly"
          class="hidden items-center gap-1 rounded bg-warn/15 px-2 py-0.5 text-[11px] text-warn md:inline-flex"
        >
          <AlertTriangle class="h-3 w-3" />
          {{ topAnomaly }}
        </span>
        <button
          type="button"
          class="h-7 rounded border border-line px-2 text-[11px] text-ink-muted hover:bg-surface-hover hover:text-ink"
          @click="toggleLocale"
        >
          {{ t('app.langToggle') }}
        </button>
        <button
          type="button"
          class="inline-flex h-7 w-7 items-center justify-center rounded border border-line text-ink-muted hover:bg-surface-hover hover:text-ink"
          :aria-label="t('app.settings')"
          @click="store.settingsOpen = true"
        >
          <Settings class="h-3.5 w-3.5" />
        </button>
      </div>
    </header>

    <!-- Mobile nav sheet -->
    <div
      v-if="store.mobileNavOpen"
      class="fixed inset-0 top-12 z-40 flex bg-black/50 lg:hidden"
      @click.self="store.mobileNavOpen = false"
    >
      <div class="flex h-full flex-col bg-surface-panel">
        <div class="flex gap-1 border-b border-line p-2 sm:hidden">
          <button
            v-for="item in tabs"
            :key="item"
            type="button"
            class="rounded px-2 py-1 text-xs"
            :class="store.tab === item ? 'bg-surface-hover text-ink' : 'text-ink-muted'"
            @click="store.setTab(item)"
          >
            {{ t(`tabs.${item}`) }}
          </button>
        </div>
        <SidebarPane class="flex-1" />
      </div>
    </div>

    <!-- Main 3-pane workbench -->
    <main class="relative flex min-h-0 flex-1 overflow-hidden">
      <SidebarPane class="hidden lg:flex" />

      <EntitiesPane v-if="store.tab === 'entities'" />
      <FileEditorPane v-else-if="store.tab === 'files'" />
      <DatasetsPane v-else-if="store.tab === 'datasets'" />
      <TopologyView v-else />

      <InspectorPane class="hidden lg:flex" />

      <!-- Mobile/Tablet inspector drawer -->
      <div
        v-if="store.selection.kind !== 'closed'"
        class="fixed inset-0 top-12 z-30 flex justify-end bg-black/50 lg:hidden"
        @click.self="store.selection = { kind: 'closed' }"
      >
        <InspectorPane />
      </div>
    </main>

    <SettingsDialog />
  </div>
</template>
