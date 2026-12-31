<script setup lang="ts">
import { ChevronDown, ChevronRight, Database, FileText, Folder, Lock } from 'lucide-vue-next'
import { ref } from 'vue'
import { useI18n } from 'vue-i18n'
import type { TreeNode } from '../core/types'
import { useWorkbenchStore } from '../stores/workbench'

const store = useWorkbenchStore()
const { t } = useI18n()
const expandedDirs = ref<Record<string, boolean>>({})

async function toggleDir(node: TreeNode) {
  const next = !expandedDirs.value[node.path]
  expandedDirs.value = { ...expandedDirs.value, [node.path]: next }
  if (next && !store.treeChildren[node.path]) {
    await store.loadTreeDir(node.path)
  }
}

function flatTree(nodes: TreeNode[], depth = 0): Array<{ node: TreeNode; depth: number }> {
  const out: Array<{ node: TreeNode; depth: number }> = []
  for (const n of nodes) {
    out.push({ node: n, depth })
    if (n.is_dir && expandedDirs.value[n.path] && store.treeChildren[n.path]) {
      out.push(...flatTree(store.treeChildren[n.path], depth + 1))
    }
  }
  return out
}
</script>

<template>
  <aside class="flex h-full w-[220px] shrink-0 flex-col border-r border-line bg-surface-panel">
    <!-- Units & Branch section -->
    <template v-if="store.tab === 'entities' || store.tab === 'topology'">
      <div class="flex h-9 items-center justify-between border-b border-line-subtle px-3 text-[11px] font-medium text-ink-faint">
        <span>{{ t('sidebar.projects') }}</span>
      </div>
      <div class="flex-1 overflow-y-auto py-1">
        <div v-if="store.projectsState.kind === 'loading'" class="space-y-2 px-3 py-2">
          <div v-for="i in 5" :key="i" class="h-6 rounded bg-surface-elevated" />
        </div>
        <div v-else-if="store.projectsState.kind === 'empty'" class="px-3 py-4 text-xs text-ink-muted">
          {{ t('sidebar.noProjects') }}
        </div>
        <div v-else-if="store.projectsState.kind === 'error'" class="px-3 py-3 text-xs text-danger">
          {{ store.projectsState.message }}
        </div>
        <button
          v-for="proj in store.projectsState.kind === 'populated' ? store.projectsState.data : []"
          :key="proj.id"
          type="button"
          class="flex h-8 w-full items-center justify-between px-3 text-left text-[12px] transition-colors"
          :class="
            proj.id === store.activeProject
              ? 'bg-surface-hover text-ink'
              : 'text-ink-muted hover:bg-surface-elevated hover:text-ink'
          "
          @click="store.selectProject(proj.id)"
        >
          <span class="truncate font-mono">{{ proj.id }}</span>
          <span
            v-if="proj.rating === 'nsfw'"
            class="ml-1 shrink-0 rounded bg-warn/15 px-1.5 py-0.5 text-[10px] text-warn"
          >
            NSFW
          </span>
        </button>
      </div>
      <div
        v-if="store.activeProjectSummary && store.activeProjectSummary.branches.length"
        class="border-t border-line-subtle p-3"
      >
        <label class="mb-1 block text-[11px] text-ink-faint" for="branch-select">
          {{ t('sidebar.branch') }}
        </label>
        <select
          id="branch-select"
          v-model="store.activeBranch"
          class="h-8 w-full rounded border border-line bg-surface px-2 text-xs text-ink focus:border-accent focus:outline-none"
          @change="store.tab === 'topology' ? store.loadGraph() : store.loadEntities()"
        >
          <option v-for="b in store.activeProjectSummary.branches" :key="b" :value="b">
            {{ b }}
          </option>
        </select>
      </div>
    </template>

    <!-- Lazy File Tree -->
    <template v-else-if="store.tab === 'files'">
      <div class="flex h-9 items-center border-b border-line-subtle px-3 text-[11px] font-medium text-ink-faint">
        {{ t('sidebar.filesRoot') }}
      </div>
      <div class="flex-1 overflow-y-auto py-1">
        <div v-if="store.treeState.kind === 'loading'" class="space-y-2 px-3 py-2">
          <div v-for="i in 6" :key="i" class="h-5 rounded bg-surface-elevated" />
        </div>
        <div v-else-if="store.treeState.kind === 'error'" class="px-3 py-3 text-xs text-danger">
          {{ store.treeState.message }}
        </div>
        <button
          v-for="item in store.treeState.kind === 'populated' ? flatTree(store.treeState.data) : []"
          :key="item.node.path"
          type="button"
          class="flex h-7 w-full items-center gap-1.5 pr-2 text-left text-[12px] transition-colors"
          :class="
            store.selection.kind === 'file' && store.selection.path === item.node.path
              ? 'bg-surface-hover text-ink'
              : 'text-ink-muted hover:bg-surface-elevated hover:text-ink'
          "
          :style="{ paddingLeft: `${10 + item.depth * 14}px` }"
          @click="item.node.is_dir ? toggleDir(item.node) : store.openFile(item.node.path)"
        >
          <template v-if="item.node.is_dir">
            <ChevronDown v-if="expandedDirs[item.node.path]" class="h-3.5 w-3.5 shrink-0 text-ink-faint" />
            <ChevronRight v-else class="h-3.5 w-3.5 shrink-0 text-ink-faint" />
            <Folder class="h-3.5 w-3.5 shrink-0 text-ink-muted" />
          </template>
          <template v-else>
            <span class="w-3.5 shrink-0" />
            <FileText class="h-3.5 w-3.5 shrink-0 text-ink-faint" />
          </template>
          <span class="truncate">{{ item.node.name }}</span>
          <Lock
            v-if="item.node.readonly || item.node.write_state.startsWith('locked:')"
            class="ml-auto h-3 w-3 shrink-0 text-warn"
          />
        </button>
      </div>
    </template>

    <!-- Datasets sidebar -->
    <template v-else>
      <div class="flex h-9 items-center border-b border-line-subtle px-3 text-[11px] font-medium text-ink-faint">
        {{ t('sidebar.datasets') }}
      </div>
      <div class="flex-1 overflow-y-auto py-1">
        <div v-if="store.datasetsListState.kind === 'loading'" class="space-y-2 px-3 py-2">
          <div v-for="i in 3" :key="i" class="h-8 rounded bg-surface-elevated" />
        </div>
        <div v-else-if="store.datasetsListState.kind === 'empty'" class="px-3 py-4 text-xs text-ink-muted">
          {{ t('sidebar.noDatasets') }}
        </div>
        <div v-else-if="store.datasetsListState.kind === 'error'" class="px-3 py-3 text-xs text-danger">
          {{ store.datasetsListState.message }}
        </div>
        <button
          v-for="ds in store.datasetsListState.kind === 'populated' ? store.datasetsListState.data : []"
          :key="ds.name"
          type="button"
          class="flex w-full items-center gap-2 px-3 py-2 text-left text-[12px] transition-colors"
          :class="
            ds.name === store.activeDatasetName
              ? 'bg-surface-hover text-ink'
              : 'text-ink-muted hover:bg-surface-elevated hover:text-ink'
          "
          @click="store.loadDataset(ds.name)"
        >
          <Database class="h-3.5 w-3.5 shrink-0 text-ink-faint" />
          <div class="min-w-0 flex-1">
            <div class="truncate font-mono">{{ ds.name }}</div>
            <div class="tabular-nums text-[11px] text-ink-faint">
              {{ (ds.size_bytes / 1024).toFixed(1) }} KiB
            </div>
          </div>
        </button>
      </div>
    </template>
  </aside>
</template>
