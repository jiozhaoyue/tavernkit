<script setup lang="ts">
import {
  createColumnHelper,
  FlexRender,
  getCoreRowModel,
  getSortedRowModel,
  useVueTable,
  type SortingState,
} from '@tanstack/vue-table'
import { AlertTriangle, ArrowUpDown, HelpCircle, Search } from 'lucide-vue-next'
import { PopoverContent, PopoverPortal, PopoverRoot, PopoverTrigger } from 'reka-ui'
import { computed, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import type { NormalizedDatasetRow } from '../core/types'
import { useWorkbenchStore } from '../stores/workbench'

const store = useWorkbenchStore()
const { t } = useI18n()
const sorting = ref<SortingState>([])
const helper = createColumnHelper<NormalizedDatasetRow>()

const columns = computed(() => [
  helper.accessor('label', { header: t('table.name') }),
  helper.accessor('category', { header: t('table.category') }),
  helper.accessor('coverage', {
    header: t('table.coverage'),
    cell: (info) => (info.getValue() === null ? '—' : `${info.getValue()!.toFixed(1)}%`),
  }),
  helper.accessor('score', {
    header: t('table.score'),
    cell: (info) => (info.getValue() === null ? '—' : String(info.getValue())),
  }),
  helper.accessor('status', { header: t('table.status') }),
])

const table = useVueTable({
  get data() {
    return store.filteredDatasetRows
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
</script>

<template>
  <section class="flex h-full min-w-0 flex-1 flex-col bg-surface">
    <div
      v-if="store.normalizedDataset.freezeActive"
      class="flex h-9 shrink-0 items-center gap-2 border-b border-warn/30 bg-warn/10 px-3 text-xs text-warn"
    >
      <AlertTriangle class="h-3.5 w-3.5 shrink-0" />
      <span class="truncate">{{ t('app.freezeBanner') }}</span>
    </div>

    <div class="flex h-11 shrink-0 items-center gap-2 border-b border-line-subtle px-3">
      <div class="relative max-w-md flex-1">
        <Search class="pointer-events-none absolute left-2.5 top-1/2 h-3.5 w-3.5 -translate-y-1/2 text-ink-faint" />
        <input
          v-model="store.searchQuery"
          type="text"
          :placeholder="t('app.searchPlaceholder')"
          class="h-8 w-full rounded border border-line bg-surface-panel pl-8 pr-2 text-xs text-ink placeholder:text-ink-faint focus:border-accent focus:outline-none"
        />
      </div>
      <PopoverRoot>
        <PopoverTrigger
          type="button"
          class="inline-flex h-8 items-center gap-1 rounded border border-line bg-surface-panel px-2.5 text-xs text-ink-muted hover:bg-surface-hover hover:text-ink"
        >
          <HelpCircle class="h-3.5 w-3.5" />
          {{ t('inspector.methodology') }}
        </PopoverTrigger>
        <PopoverPortal>
          <PopoverContent
            class="z-50 max-w-xs rounded border border-line bg-surface-elevated p-3 text-xs text-ink shadow-lg"
            :side-offset="6"
          >
            {{ t('inspector.methodologyHint') }}
          </PopoverContent>
        </PopoverPortal>
      </PopoverRoot>
    </div>

    <div v-if="store.datasetPayloadState.kind === 'loading'" class="space-y-1.5 p-3">
      <div v-for="i in 8" :key="i" class="h-8 rounded bg-surface-panel" />
    </div>
    <div v-else-if="store.datasetPayloadState.kind === 'error'" class="flex flex-1 items-center justify-center p-6 text-xs text-danger">
      {{ store.datasetPayloadState.message }}
    </div>
    <div v-else-if="store.datasetPayloadState.kind !== 'populated'" class="flex flex-1 items-center justify-center p-6 text-xs text-ink-muted">
      {{ t('table.emptyDatasets') }}
    </div>
    <div v-else class="flex-1 overflow-auto">
      <table class="w-full border-collapse text-left text-[12px]">
        <thead class="sticky top-0 z-10 bg-surface-panel text-[11px] font-medium text-ink-faint">
          <tr v-for="hg in table.getHeaderGroups()" :key="hg.id" class="border-b border-line">
            <th
              v-for="header in hg.headers"
              :key="header.id"
              class="h-8 select-none whitespace-nowrap px-3"
              :class="header.id === 'coverage' || header.id === 'score' ? 'text-right' : ''"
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
            v-for="row in table.getRowModel().rows"
            :key="row.id"
            class="h-9 cursor-pointer border-b border-line-subtle transition-colors"
            :class="
              store.selection.kind === 'datasetRow' && store.selection.id === row.original.id
                ? 'bg-surface-hover text-ink'
                : 'text-ink-muted hover:bg-surface-panel hover:text-ink'
            "
            @click="store.selection = { kind: 'datasetRow', id: row.original.id }"
          >
            <td class="whitespace-nowrap px-3 text-ink">{{ row.original.label }}</td>
            <td class="whitespace-nowrap px-3">{{ row.original.category }}</td>
            <td class="whitespace-nowrap px-3 text-right tabular-nums">
              <span
                v-if="row.original.coverage !== null && row.original.coverage < 80"
                class="text-warn"
              >
                {{ row.original.coverage.toFixed(1) }}%
              </span>
              <span v-else-if="row.original.coverage !== null">{{ row.original.coverage.toFixed(1) }}%</span>
              <span v-else>—</span>
            </td>
            <td class="whitespace-nowrap px-3 text-right tabular-nums">
              {{ row.original.score === null ? '—' : row.original.score }}
            </td>
            <td class="whitespace-nowrap px-3">
              <span
                v-if="row.original.status && /unverified|missing|freeze|pending/i.test(row.original.status)"
                class="rounded bg-warn/15 px-1.5 py-0.5 text-[11px] text-warn"
              >
                {{ row.original.status }}
              </span>
            </td>
          </tr>
        </tbody>
      </table>
    </div>
  </section>
</template>
