<script setup lang="ts">
import { Lock, Save } from 'lucide-vue-next'
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { useWorkbenchStore } from '../stores/workbench'

const store = useWorkbenchStore()
const { t } = useI18n()

const isEditable = computed(() => {
  const k = store.writeState.kind
  return k !== 'protected' && k !== 'locked' && k !== 'saving'
})

const statusNotice = computed(() => {
  switch (store.writeState.kind) {
    case 'protected':
      return { text: t('app.protected'), cls: 'text-warn' }
    case 'locked':
      return { text: `${t('app.locked')}: ${store.writeState.lockId}`, cls: 'text-warn' }
    case 'conflict':
      return { text: t('app.conflict'), cls: 'text-danger' }
    case 'error':
      return { text: store.writeState.message, cls: 'text-danger' }
    case 'saved':
      return { text: t('app.saved'), cls: 'text-ink-muted' }
    default:
      return null
  }
})
</script>

<template>
  <section class="flex h-full min-w-0 flex-1 flex-col bg-surface">
    <div v-if="store.fileState.kind === 'loading'" class="space-y-2 p-4">
      <div class="h-6 w-1/3 rounded bg-surface-panel" />
      <div class="h-64 rounded bg-surface-panel" />
    </div>

    <div v-else-if="store.fileState.kind === 'error'" class="flex flex-1 flex-col items-center justify-center gap-3 p-6">
      <p class="text-xs text-danger">{{ store.fileState.message }}</p>
    </div>

    <div v-else-if="store.fileState.kind !== 'populated'" class="flex flex-1 items-center justify-center p-6 text-xs text-ink-muted">
      {{ t('table.emptyFile') }}
    </div>

    <template v-else>
      <div class="flex h-11 shrink-0 items-center justify-between gap-2 border-b border-line-subtle px-3">
        <div class="flex min-w-0 items-center gap-2">
          <span class="truncate font-mono text-xs text-ink">{{ store.fileState.data.path }}</span>
          <span v-if="statusNotice" class="inline-flex shrink-0 items-center gap-1 text-[11px]" :class="statusNotice.cls">
            <Lock v-if="store.writeState.kind === 'protected' || store.writeState.kind === 'locked'" class="h-3 w-3" />
            {{ statusNotice.text }}
          </span>
        </div>
        <button
          v-if="isEditable"
          type="button"
          class="inline-flex h-7 shrink-0 items-center gap-1.5 rounded bg-accent px-2.5 text-xs font-medium text-white hover:bg-accent-hover disabled:opacity-40"
          :disabled="store.writeState.kind !== 'dirty' && store.writeState.kind !== 'conflict'"
          @click="store.saveActiveFile()"
        >
          <Save class="h-3.5 w-3.5" />
          {{ store.writeState.kind === 'saving' ? t('app.saving') : t('app.save') }}
        </button>
      </div>
      <textarea
        :value="store.draftContent"
        :readonly="!isEditable"
        spellcheck="false"
        class="flex-1 resize-none bg-surface p-3 font-mono text-[12px] leading-relaxed text-ink focus:outline-none"
        :class="!isEditable ? 'opacity-80' : ''"
        @input="store.updateDraft(($event.target as HTMLTextAreaElement).value)"
      />
    </template>
  </section>
</template>
