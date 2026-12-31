<script setup lang="ts">
import { ExternalLink, Lock, X } from 'lucide-vue-next'
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { safeExternalHref } from '../core/types'
import { useWorkbenchStore } from '../stores/workbench'

const store = useWorkbenchStore()
const { t } = useI18n()

const entityLocks = computed(() => {
  if (!store.selectedEntity || store.locksState.kind !== 'populated') return []
  const sources = new Set(store.selectedEntity.sources)
  return store.locksState.data.ledger.locks.filter((l) =>
    [...sources].some((s) => s.endsWith(l.file)),
  )
})

function openSourceFile(rel: string) {
  store.tab = 'files'
  void store.loadTreeDir('')
  void store.openFile(rel)
}

function externalLinkOf(raw: Record<string, unknown>): string | null {
  return safeExternalHref(typeof raw.url === 'string' ? raw.url : typeof raw.ref === 'string' ? raw.ref : null)
}
</script>

<template>
  <aside
    class="flex h-full w-full max-w-[360px] shrink-0 flex-col border-l border-line bg-surface-panel"
  >
    <div class="flex h-9 items-center justify-between border-b border-line-subtle px-3">
      <span class="text-[11px] font-medium text-ink-faint">{{ t('inspector.title') }}</span>
      <button
        v-if="store.selection.kind !== 'closed'"
        type="button"
        class="rounded p-1 text-ink-faint hover:bg-surface-hover hover:text-ink"
        :aria-label="t('app.close')"
        @click="store.selection = { kind: 'closed' }"
      >
        <X class="h-3.5 w-3.5" />
      </button>
    </div>

    <div class="flex-1 overflow-y-auto p-3 text-xs">
      <div v-if="store.selection.kind === 'closed'" class="py-6 text-ink-muted">
        {{ t('inspector.empty') }}
      </div>

      <!-- Entity details -->
      <template v-else-if="store.selectedEntity">
        <div class="mb-3">
          <div class="text-sm font-medium text-ink">{{ store.selectedEntity.display_name }}</div>
          <div class="mt-0.5 font-mono text-[11px] text-ink-faint">
            {{ store.selectedEntity.domain }}/{{ store.selectedEntity.id }}
          </div>
        </div>

        <div class="mb-4">
          <div class="mb-1.5 text-[11px] text-ink-faint">{{ t('inspector.provenance') }}</div>
          <div class="space-y-1">
            <button
              v-for="src in store.selectedEntity.sources"
              :key="src"
              type="button"
              class="flex w-full items-center justify-between rounded px-2 py-1.5 text-left font-mono text-[11px] text-ink-muted hover:bg-surface-hover hover:text-ink"
              @click="openSourceFile(src)"
            >
              <span class="truncate">{{ src }}</span>
              <span class="ml-2 shrink-0 text-[10px] text-accent">{{ t('inspector.openFile') }}</span>
            </button>
          </div>
        </div>

        <div>
          <div class="mb-1.5 text-[11px] text-ink-faint">{{ t('inspector.locks') }}</div>
          <div v-if="!entityLocks.length" class="text-ink-muted">{{ t('inspector.noLocks') }}</div>
          <div v-for="lk in entityLocks" :key="lk.id" class="mb-1.5 flex items-start gap-2 rounded bg-surface px-2 py-1.5">
            <Lock class="mt-0.5 h-3.5 w-3.5 shrink-0 text-warn" />
            <div class="min-w-0">
              <div class="font-mono text-[11px] text-ink">{{ lk.id }}</div>
              <div class="truncate font-mono text-[10px] text-ink-faint">{{ lk.selector }}</div>
            </div>
          </div>
        </div>
      </template>

      <!-- File details -->
      <template v-else-if="store.selection.kind === 'file' && store.fileState.kind === 'populated'">
        <div class="mb-3">
          <div class="break-all font-mono text-xs text-ink">{{ store.fileState.data.path }}</div>
          <div class="mt-1 tabular-nums text-[11px] text-ink-faint">
            {{ store.fileState.data.size }} bytes
          </div>
        </div>
        <div class="space-y-2">
          <div>
            <div class="text-[11px] text-ink-faint">{{ t('inspector.sha256') }}</div>
            <div class="mt-0.5 break-all font-mono text-[11px] text-ink-muted">
              {{ store.fileState.data.sha256 }}
            </div>
          </div>
          <div>
            <div class="text-[11px] text-ink-faint">{{ t('table.status') }}</div>
            <div class="mt-0.5 font-mono text-[11px]" :class="store.fileState.data.readonly ? 'text-warn' : 'text-ink-muted'">
              {{ store.fileState.data.write_state }}
            </div>
          </div>
        </div>
      </template>

      <!-- Dataset row details -->
      <template v-else-if="store.selectedDatasetRow">
        <div class="mb-2 flex items-center justify-between gap-2">
          <div class="text-sm font-medium text-ink">{{ store.selectedDatasetRow.label }}</div>
          <span class="shrink-0 rounded bg-warn/15 px-1.5 py-0.5 text-[10px] text-warn">
            {{ t('inspector.untrusted') }}
          </span>
        </div>
        <div class="mb-3 font-mono text-[11px] text-ink-faint">{{ store.selectedDatasetRow.id }}</div>
        <a
          v-if="externalLinkOf(store.selectedDatasetRow.raw)"
          :href="externalLinkOf(store.selectedDatasetRow.raw)!"
          target="_blank"
          rel="noopener noreferrer"
          class="mb-3 inline-flex items-center gap-1 text-xs text-accent hover:underline"
        >
          <ExternalLink class="h-3 w-3" />
          {{ externalLinkOf(store.selectedDatasetRow.raw) }}
        </a>
        <pre class="overflow-x-auto rounded bg-surface p-2 font-mono text-[11px] text-ink-muted">{{ JSON.stringify(store.selectedDatasetRow.raw, null, 2) }}</pre>
      </template>
    </div>
  </aside>
</template>
