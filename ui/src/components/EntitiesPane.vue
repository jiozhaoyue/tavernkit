<script setup lang="ts">
import {
  createColumnHelper,
  FlexRender,
  getCoreRowModel,
  getSortedRowModel,
  useVueTable,
  type SortingState,
} from '@tanstack/vue-table'
import { ArrowUpDown, Search } from 'lucide-vue-next'
import { computed, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import type { EntitySummary } from '../core/types'
import { useWorkbenchStore } from '../stores/workbench'

const store = useWorkbenchStore()
const { t } = useI18n()
const sorting = ref<SortingState>([])
const visibleLimit = ref(100)

const helper = createColumnHelper<EntitySummary>()

const columns = computed(() => [
  helper.accessor('display_name', {
    header: t('table.name'),
    cell: (info) => info.getValue(),
  }),
  helper.accessor('id', {
    header: t('table.id'),
    cell: (info) => info.getValue(),
  }),
  helper.accessor('domain', {
    header: t('table.domain'),
    cell: (info) => info.getValue(),
  }),
  helper.accessor((row) => row.sources.length, {
    id: 'sources',
    header: t('table.sources'),
    cell: (info) => String(info.getValue()),
  }),
])

const visibleData = computed(() => store.filteredEntities.slice(0, visibleLimit.value))

const table = useVueTable({
  get data() {
    return visibleData.value
  },
  get columns() {
    return columns.value
  },
  state: {
    get sorting() {
      return sorting.value
    },
  },
  onSortingChange: (updater) => {
    sorting.value = typeof updater === 'function' ? updater(sorting.value) : updater
  },
  getCoreRowModel: getCoreRowModel(),
  getSortedRowModel: getSortedRowModel(),
})

function onKeyNav(e: KeyboardEvent, idx: number) {
  const rows = table.getRowModel().rows
  if (e.key === 'ArrowDown' && idx + 1 < rows.length) {
    e.preventDefault()
    store.selection = { kind: 'entity', id: rows[idx + 1].original.id }
  } else if (e.key === 'ArrowUp' && idx > 0) {
    e.preventDefault()
    store.selection = { kind: 'entity', id: rows[idx - 1].original.id }
  }
}
</script>

<template>
  <section class="flex h-full min-w-0 flex-1 flex-col bg-surface">
    <!-- Filter bar -->
    <div class="flex h-11 shrink-0 items-center gap-2 border-b border-line-subtle px-3">
      <div class="relative flex-1 max-w-md">
        <Search class="pointer-events-none absolute left-2.5 top-1/2 h-3.5 w-3.5 -translate-y-1/2 text-ink-faint" />
        <input
          v-model="store.searchQuery"
          type="text"
          :placeholder="t('app.searchPlaceholder')"
          class="h-8 w-full rounded border border-line bg-surface-panel pl-8 pr-2 text-xs text-ink placeholder:text-ink-faint focus:border-accent focus:outline-none"
        />
      </div>
      <select
        v-model="store.domainFilter"
        class="h-8 rounded border border-line bg-surface-panel px-2 text-xs text-ink focus:border-accent focus:outline-none"
      >
        <option value="all">{{ t('app.allDomains') }}</option>
        <option v-for="d in store.entityDomains" :key="d" :value="d">{{ d }}</option>
      </select>
    </div>

    <!-- Loading skeleton -->
    <div v-if="store.entitiesState.kind === 'loading'" class="space-y-1.5 p-3">
      <div v-for="i in 10" :key="i" class="h-8 rounded bg-surface-panel" />
    </div>

    <!-- Error state -->
    <div v-else-if="store.entitiesState.kind === 'error'" class="flex flex-1 flex-col items-center justify-center gap-3 p-6 text-center">
      <p class="text-xs text-danger">{{ store.entitiesState.message }}</p>
      <button
        type="button"
        class="h-8 rounded border border-line bg-surface-panel px-3 text-xs text-ink hover:bg-surface-hover"
        @click="store.loadEntities()"
      >
        {{ t('app.retry') }}
      </button>
    </div>

    <!-- Empty state -->
    <div
      v-else-if="store.entitiesState.kind === 'empty' || !store.filteredEntities.length"
      class="flex flex-1 items-center justify-center p-6 text-xs text-ink-muted"
    >
      {{ t('table.emptyEntities') }}
    </div>

    <!-- Data table -->
    <div v-else class="flex-1 overflow-auto">
      <table class="w-full border-collapse text-left text-[12px]">
        <thead class="sticky top-0 z-10 bg-surface-panel text-[11px] font-medium text-ink-faint">
          <tr v-for="hg in table.getHeaderGroups()" :key="hg.id" class="border-b border-line">
            <th
              v-for="header in hg.headers"
              :key="header.id"
              class="h-8 select-none whitespace-nowrap px-3"
              :class="header.id === 'sources' ? 'text-right' : ''"
            >
              <button
                type="button"
                class="inline-flex items-center gap-1 hover:text-ink"
                @click="header.column.getToggleSortingHandler()?.($event)"
              >
                <FlexRender :render="header.column.columnDef.header" :props="header.getContext()" />
                <ArrowUpDown class="h-3 w-3 opacity-60" />
              </button>
            </th>
          </tr>
        </thead>
        <tbody>
          <tr
            v-for="(row, idx) in table.getRowModel().rows"
            :key="row.id"
            tabindex="0"
            class="h-9 cursor-pointer border-b border-line-subtle transition-colors focus:outline-none focus:ring-1 focus:ring-inset focus:ring-accent"
            :class="
              store.selection.kind === 'entity' && store.selection.id === row.original.id
                ? 'bg-surface-hover text-ink'
                : 'text-ink-muted hover:bg-surface-panel hover:text-ink'
            "
            @click="store.selection = { kind: 'entity', id: row.original.id }"
            @keydown="onKeyNav($event, idx)"
          >
            <td
              v-for="cell in row.getVisibleCells()"
              :key="cell.id"
              class="whitespace-nowrap px-3"
              :class="{
                'text-ink': cell.column.id === 'display_name',
                'font-mono text-[11px]': cell.column.id === 'id',
                'text-right tabular-nums': cell.column.id === 'sources',
              }"
            >
              <FlexRender :render="cell.column.columnDef.cell" :props="cell.getContext()" />
            </td>
          </tr>
        </tbody>
      </table>
      <div v-if="store.filteredEntities.length > visibleLimit" class="border-t border-line-subtle p-2 text-center">
        <button
          type="button"
          class="h-7 rounded border border-line px-3 text-xs text-ink-muted hover:bg-surface-panel hover:text-ink"
          @click="visibleLimit += 100"
        >
          {{ t('app.showMore') }}
        </button>
      </div>
    </div>
  </section>
</template>
